// Created by Gemini Neon
use crate::core::stl::Mesh;
use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::io::Write;
use std::path::Path;

pub struct ThreeMfPart<'a> {
    pub name: &'a str,
    pub mesh: &'a Mesh,
    pub color_rgb: [u8; 3],
}

/// Bambu Studio / OrcaSlicer / PrusaSlicer 準拠のマルチカラー・マルチフィラメント 3MF を生成する
/// - 3MF Materials Extension (`m:colorgroup` + per-triangle `pid`/`p1`) で色を確実に伝達
/// - `Metadata/model_settings.config` で各パーツの extruder (1, 2, ...) を明示
pub fn build_3mf_bytes(parts: &[ThreeMfPart<'_>]) -> Vec<u8> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
  <Default Extension="config" ContentType="application/xml"/>
</Types>
"#;

    let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#;

    let model_xml = build_3dmodel_xml(parts);
    let model_settings = build_model_settings_config(parts);

    let mut zip = StoreZipWriter::new();
    zip.add_file("[Content_Types].xml", content_types.as_bytes());
    zip.add_file("_rels/.rels", rels.as_bytes());
    zip.add_file("3D/3dmodel.model", model_xml.as_bytes());
    zip.add_file("Metadata/model_settings.config", model_settings.as_bytes());
    zip.finish()
}

pub fn save_3mf(path: &Path, parts: &[ThreeMfPart<'_>]) -> std::io::Result<()> {
    let bytes = build_3mf_bytes(parts);
    let mut f = std::fs::File::create(path)?;
    f.write_all(&bytes)?;
    Ok(())
}

fn build_model_settings_config(parts: &[ThreeMfPart<'_>]) -> String {
    let assembly_id = parts.len() + 2;
    let mut xml = String::with_capacity(1024);
    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<config>
"#,
    );
    let _ = writeln!(xml, r#"  <object id="{assembly_id}">"#);
    xml.push_str(r#"    <metadata key="name" value="Hanko_MultiColor"/>"#);
    xml.push('\n');
    xml.push_str(r#"    <metadata key="extruder" value="1"/>"#);
    xml.push('\n');

    for (idx, part) in parts.iter().enumerate() {
        let part_id = idx + 2;
        let extruder = idx + 1;
        let _ = writeln!(xml, r#"    <part id="{part_id}" subtype="normal_part">"#);
        let _ = writeln!(
            xml,
            r#"      <metadata key="name" value="{}"/>"#,
            escape_xml(part.name)
        );
        let _ = writeln!(xml, r#"      <metadata key="extruder" value="{extruder}"/>"#);
        xml.push_str("    </part>\n");
    }

    xml.push_str("  </object>\n");
    xml.push_str("  <plate>\n");
    xml.push_str(r#"    <metadata key="plater_id" value="1"/>"#);
    xml.push('\n');
    xml.push_str("    <model_instance>\n");
    let _ = writeln!(xml, r#"      <metadata key="object_id" value="{assembly_id}"/>"#);
    xml.push_str(r#"      <metadata key="instance_id" value="0"/>"#);
    xml.push('\n');
    xml.push_str("    </model_instance>\n");
    xml.push_str("  </plate>\n");
    xml.push_str("</config>\n");
    xml
}

fn build_3dmodel_xml(parts: &[ThreeMfPart<'_>]) -> String {
    let mut xml = String::with_capacity(64 * 1024);
    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02">
  <metadata name="Application">HankoCraft</metadata>
  <resources>
    <m:colorgroup id="1">
"#,
    );

    for part in parts {
        let [r, g, b] = part.color_rgb;
        let _ = writeln!(
            xml,
            r##"      <m:color color="#{:02X}{:02X}{:02X}FF"/>"##,
            r, g, b
        );
    }
    xml.push_str("    </m:colorgroup>\n");

    // 各パーツを独立オブジェクト (id = 2, 3, ...) として定義
    let mut part_ids = Vec::with_capacity(parts.len());
    for (idx, part) in parts.iter().enumerate() {
        let obj_id = idx + 2;
        part_ids.push(obj_id);

        let _ = writeln!(
            xml,
            r#"    <object id="{obj_id}" name="{}" type="model" pid="1" pindex="{idx}">"#,
            escape_xml(part.name)
        );
        xml.push_str("      <mesh>\n");

        // 頂点重複排除（1e-4 mm 精度）
        let mut vert_map: HashMap<(i64, i64, i64), usize> =
            HashMap::with_capacity(part.mesh.triangles.len());
        let mut vertices: Vec<[f32; 3]> = Vec::with_capacity(part.mesh.triangles.len());
        let mut indices: Vec<[usize; 3]> = Vec::with_capacity(part.mesh.triangles.len());

        let mut get_or_insert = |v: [f32; 3]| -> usize {
            let key = (
                (v[0] as f64 * 10_000.0).round() as i64,
                (v[1] as f64 * 10_000.0).round() as i64,
                (v[2] as f64 * 10_000.0).round() as i64,
            );
            if let Some(&id) = vert_map.get(&key) {
                id
            } else {
                let id = vertices.len();
                vert_map.insert(key, id);
                vertices.push(v);
                id
            }
        };

        for tri in &part.mesh.triangles {
            let i0 = get_or_insert(tri.v0);
            let i1 = get_or_insert(tri.v1);
            let i2 = get_or_insert(tri.v2);
            if i0 != i1 && i1 != i2 && i2 != i0 {
                indices.push([i0, i1, i2]);
            }
        }

        xml.push_str("        <vertices>\n");
        for v in &vertices {
            let _ = writeln!(
                xml,
                r#"          <vertex x="{:.4}" y="{:.4}" z="{:.4}"/>"#,
                v[0], v[1], v[2]
            );
        }
        xml.push_str("        </vertices>\n");

        xml.push_str("        <triangles>\n");
        for [i0, i1, i2] in &indices {
            let _ = writeln!(
                xml,
                r#"          <triangle v1="{i0}" v2="{i1}" v3="{i2}" pid="1" p1="{idx}"/>"#
            );
        }
        xml.push_str("        </triangles>\n");

        xml.push_str("      </mesh>\n");
        xml.push_str("    </object>\n");
    }

    // 全パーツを1つのアセンブリオブジェクトにまとめる（スライサーで位置ズレなく一体読み込み）
    let assembly_id = parts.len() + 2;
    let _ = writeln!(
        xml,
        r#"    <object id="{assembly_id}" name="Hanko_MultiColor" type="model">"#
    );
    xml.push_str("      <components>\n");
    for pid in &part_ids {
        let _ = writeln!(
            xml,
            r#"        <component objectid="{pid}" transform="1 0 0 0 1 0 0 0 1 0 0 0"/>"#
        );
    }
    xml.push_str("      </components>\n");
    xml.push_str("    </object>\n");
    xml.push_str("  </resources>\n");
    let _ = writeln!(
        xml,
        "  <build>\n    <item objectid=\"{assembly_id}\" transform=\"1 0 0 0 1 0 0 0 1 0 0 0\"/>\n  </build>\n</model>"
    );

    xml
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// 追加依存ゼロの標準ZIP (Store方式) ライター
struct ZipEntry {
    name: Vec<u8>,
    crc32: u32,
    size: u32,
    offset: u32,
}

struct StoreZipWriter {
    buf: Vec<u8>,
    entries: Vec<ZipEntry>,
}

impl StoreZipWriter {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            entries: Vec::new(),
        }
    }

    fn add_file(&mut self, name: &str, data: &[u8]) {
        let name_bytes = name.as_bytes();
        let crc = crc32_ieee(data);
        let size = data.len() as u32;
        let offset = self.buf.len() as u32;

        // Local file header
        self.buf.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // flags
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // method = Store (0)
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod date
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes()); // compressed size
        self.buf.extend_from_slice(&size.to_le_bytes()); // uncompressed size
        self.buf
            .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
        self.buf.extend_from_slice(name_bytes);
        self.buf.extend_from_slice(data);

        self.entries.push(ZipEntry {
            name: name_bytes.to_vec(),
            crc32: crc,
            size,
            offset,
        });
    }

    fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.buf.len() as u32;

        for e in &self.entries {
            // Central directory file header
            self.buf.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version made by
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // flags
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // method = Store
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod date
            self.buf.extend_from_slice(&e.crc32.to_le_bytes());
            self.buf.extend_from_slice(&e.size.to_le_bytes());
            self.buf.extend_from_slice(&e.size.to_le_bytes());
            self.buf
                .extend_from_slice(&(e.name.len() as u16).to_le_bytes());
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // comment len
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // disk start
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
            self.buf.extend_from_slice(&0u32.to_le_bytes()); // external attrs
            self.buf.extend_from_slice(&e.offset.to_le_bytes());
            self.buf.extend_from_slice(&e.name);
        }

        let cd_size = self.buf.len() as u32 - cd_offset;
        let count = self.entries.len() as u16;

        // End of central directory record
        self.buf.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // disk num
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // cd start disk
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&cd_size.to_le_bytes());
        self.buf.extend_from_slice(&cd_offset.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // comment len

        self.buf
    }
}

fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}
