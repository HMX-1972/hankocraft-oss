// Created by Gemini Neon
use crate::core::converter::KanjiSlot;
use crate::core::geometry::HankoOutput;
use std::fmt::Write as FmtWrite;
use std::io::Write;
use std::path::Path;

/// おみやげ用の印影＋当て字の意味カードをベクターSVG（名刺サイズ 91x55mm 比率）で生成する
pub fn build_souvenir_card_svg(
    output: &HankoOutput,
    size_mm: f64,
    original_name: &str,
    katakana: &str,
    stamp_text: &str,
    slots: &[KanjiSlot],
) -> String {
    let w = 910.0_f64;
    let h = 550.0_f64;
    let mut svg = String::with_capacity(32 * 1024);

    let _ = writeln!(
        svg,
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="91mm" height="55mm" viewBox="0 0 {w} {h}">
  <defs>
    <style>
      .title {{ font-family: "Yu Mincho", "Hiragino Mincho ProN", "Georgia", serif; fill: #8b2626; font-size: 16px; letter-spacing: 3px; font-weight: bold; }}
      .orig {{ font-family: "Segoe UI", "Helvetica Neue", sans-serif; fill: #3a342e; font-size: 30px; font-weight: bold; }}
      .kana {{ font-family: "Yu Gothic", "Meiryo", sans-serif; fill: #7a6f64; font-size: 18px; }}
      .kanji-big {{ font-family: "Yu Mincho", "MS PMincho", serif; fill: #c62828; font-size: 42px; font-weight: bold; }}
      .slot-k {{ font-family: "Yu Mincho", "MS PMincho", serif; fill: #b71c1c; font-size: 24px; font-weight: bold; }}
      .slot-en {{ font-family: "Segoe UI", "Helvetica Neue", sans-serif; fill: #2f2a25; font-size: 15px; font-weight: 600; }}
      .slot-ja {{ font-family: "Yu Gothic", "Meiryo", sans-serif; fill: #6e655b; font-size: 13px; }}
      .footer {{ font-family: "Segoe UI", sans-serif; fill: #9c9184; font-size: 11px; letter-spacing: 1px; }}
    </style>
  </defs>

  <!-- 和紙風背景と外枠 -->
  <rect x="0" y="0" width="{w}" height="{h}" rx="18" fill="#fbf8f1"/>
  <rect x="16" y="16" width="{}" height="{}" rx="12" fill="none" stroke="#d8cbb8" stroke-width="2"/>
  <line x1="395" y1="44" x2="395" y2="506" stroke="#e4dacb" stroke-width="1.5"/>
"##,
        w - 32.0,
        h - 32.0
    );

    // 左側：実印影ベクター (中心: x=205, y=275)
    let stamp_cx = 205.0_f64;
    let stamp_cy = 275.0_f64;
    let scale = 290.0 / size_mm.max(1.0);

    svg.push_str("  <!-- 印影ベクター -->\n");
    svg.push_str(r##"  <g fill="#c62828" fill-rule="evenodd">"##);
    svg.push('\n');
    for shape in &output.preview_shapes {
        let mut d = String::new();
        for contour in shape {
            if contour.len() < 3 {
                continue;
            }
            for (idx, &[x, y]) in contour.iter().enumerate() {
                let sx = stamp_cx + x * scale;
                let sy = stamp_cy - y * scale;
                if idx == 0 {
                    let _ = write!(d, "M{sx:.2},{sy:.2}");
                } else {
                    let _ = write!(d, "L{sx:.2},{sy:.2}");
                }
            }
            d.push('Z');
        }
        if !d.is_empty() {
            let _ = writeln!(svg, r#"    <path d="{d}"/>"#);
        }
    }
    svg.push_str("  </g>\n");

    // 右側：名前・漢字・意味解説
    let rx = 432.0;
    let _ = writeln!(svg, r#"  <text x="{rx}" y="72" class="title">JAPANESE HANKO CARD</text>"#);

    let orig_disp = if original_name.trim().is_empty() {
        stamp_text
    } else {
        original_name.trim()
    };
    let _ = writeln!(
        svg,
        r#"  <text x="{rx}" y="116" class="orig">{}</text>"#,
        escape_xml(orig_disp)
    );
    if !katakana.is_empty() {
        let _ = writeln!(
            svg,
            r#"  <text x="{rx}" y="146" class="kana">{}</text>"#,
            escape_xml(katakana)
        );
    }

    let _ = writeln!(
        svg,
        r#"  <text x="{rx}" y="206" class="kanji-big">{}</text>"#,
        escape_xml(stamp_text)
    );
    let _ = writeln!(
        svg,
        r##"  <line x1="{rx}" y1="224" x2="866" y2="224" stroke="#e4dacb" stroke-width="1.5"/>"##
    );

    if !slots.is_empty() {
        let mut y = 264.0;
        let step = if slots.len() <= 4 { 56.0 } else { 44.0 };
        for slot in slots.iter().take(5) {
            let _ = writeln!(
                svg,
                r#"  <text x="{rx}" y="{y}" class="slot-k">{}</text>"#,
                escape_xml(slot.kanji)
            );
            let _ = writeln!(
                svg,
                r#"  <text x="{}" y="{}" class="slot-en">[{}] {}</text>"#,
                rx + 36.0,
                y - 4.0,
                escape_xml(&slot.reading),
                escape_xml(slot.meaning_en)
            );
            let _ = writeln!(
                svg,
                r#"  <text x="{}" y="{}" class="slot-ja">{}</text>"#,
                rx + 36.0,
                y + 15.0,
                escape_xml(slot.meaning_ja)
            );
            y += step;
        }
    } else {
        let _ = writeln!(
            svg,
            r#"  <text x="{rx}" y="274" class="slot-en">Custom Japanese Name Stamp</text>"#
        );
        let _ = writeln!(
            svg,
            r#"  <text x="{rx}" y="300" class="slot-ja">オリジナル日本語はんこ</text>"#
        );
    }

    let _ = writeln!(
        svg,
        r#"  <text x="{rx}" y="514" class="footer">Crafted with HankoCraft  |  Size: {:.1} mm</text>"#,
        size_mm
    );
    svg.push_str("</svg>\n");
    svg
}

pub fn save_souvenir_card_svg(
    path: &Path,
    output: &HankoOutput,
    size_mm: f64,
    original_name: &str,
    katakana: &str,
    stamp_text: &str,
    slots: &[KanjiSlot],
) -> std::io::Result<()> {
    let svg = build_souvenir_card_svg(output, size_mm, original_name, katakana, stamp_text, slots);
    let mut f = std::fs::File::create(path)?;
    f.write_all(svg.as_bytes())?;
    Ok(())
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
