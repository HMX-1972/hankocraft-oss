// Created by Gemini Neon
use std::collections::HashMap;
use std::io::Write;

#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub v0: [f32; 3],
    pub v1: [f32; 3],
    pub v2: [f32; 3],
}

impl Triangle {
    pub fn normal(&self) -> [f32; 3] {
        let ux = self.v1[0] - self.v0[0];
        let uy = self.v1[1] - self.v0[1];
        let uz = self.v1[2] - self.v0[2];
        let vx = self.v2[0] - self.v0[0];
        let vy = self.v2[1] - self.v0[1];
        let vz = self.v2[2] - self.v0[2];
        let nx = uy * vz - uz * vy;
        let ny = uz * vx - ux * vz;
        let nz = ux * vy - uy * vx;
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        if len > 1e-12 {
            [nx / len, ny / len, nz / len]
        } else {
            [0.0, 0.0, 1.0]
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub triangles: Vec<Triangle>,
}

#[derive(Debug, Clone)]
pub struct MeshQualityReport {
    pub triangle_count: usize,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub signed_volume_mm3: f64,
    pub is_watertight: bool,
}

impl Mesh {
    pub fn push_tri(&mut self, v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) {
        let p0 = [v0[0] as f32, v0[1] as f32, v0[2] as f32];
        let p1 = [v1[0] as f32, v1[1] as f32, v1[2] as f32];
        let p2 = [v2[0] as f32, v2[1] as f32, v2[2] as f32];
        if p0 == p1 || p1 == p2 || p2 == p0 {
            return;
        }
        self.triangles.push(Triangle { v0: p0, v1: p1, v2: p2 });
    }

    pub fn to_binary_stl(&self) -> Vec<u8> {
        let count = self.triangles.len() as u32;
        let mut buf = Vec::with_capacity(84 + self.triangles.len() * 50);

        let mut header = [0u8; 80];
        let tag = b"HankoCraft Binary STL";
        header[..tag.len()].copy_from_slice(tag);
        buf.extend_from_slice(&header);
        buf.extend_from_slice(&count.to_le_bytes());

        for tri in &self.triangles {
            let n = tri.normal();
            for c in n {
                buf.extend_from_slice(&c.to_le_bytes());
            }
            for v in [tri.v0, tri.v1, tri.v2] {
                for c in v {
                    buf.extend_from_slice(&c.to_le_bytes());
                }
            }
            buf.extend_from_slice(&0u16.to_le_bytes());
        }
        buf
    }

    pub fn save_binary_stl(&self, path: &std::path::Path) -> std::io::Result<()> {
        let data = self.to_binary_stl();
        let mut f = std::fs::File::create(path)?;
        f.write_all(&data)?;
        Ok(())
    }

    /// 生成されたメッシュがスライサーでエラーの出ない完全多様体(Watertight)かを検証する
    pub fn verify_watertight(&self) -> MeshQualityReport {
        // 頂点を 1e-4 mm 精度で量子化してエッジの一致を検査
        let quant = |v: [f32; 3]| -> (i64, i64, i64) {
            (
                (v[0] as f64 * 10_000.0).round() as i64,
                (v[1] as f64 * 10_000.0).round() as i64,
                (v[2] as f64 * 10_000.0).round() as i64,
            )
        };

        let mut directed_edges: HashMap<((i64, i64, i64), (i64, i64, i64)), usize> =
            HashMap::new();
        let mut volume6 = 0.0f64;

        for tri in &self.triangles {
            let a = quant(tri.v0);
            let b = quant(tri.v1);
            let c = quant(tri.v2);
            if a == b || b == c || c == a {
                continue;
            }
            *directed_edges.entry((a, b)).or_insert(0) += 1;
            *directed_edges.entry((b, c)).or_insert(0) += 1;
            *directed_edges.entry((c, a)).or_insert(0) += 1;

            let v0 = [tri.v0[0] as f64, tri.v0[1] as f64, tri.v0[2] as f64];
            let v1 = [tri.v1[0] as f64, tri.v1[1] as f64, tri.v1[2] as f64];
            let v2 = [tri.v2[0] as f64, tri.v2[1] as f64, tri.v2[2] as f64];
            let cross_x = v1[1] * v2[2] - v1[2] * v2[1];
            let cross_y = v1[2] * v2[0] - v1[0] * v2[2];
            let cross_z = v1[0] * v2[1] - v1[1] * v2[0];
            volume6 += v0[0] * cross_x + v0[1] * cross_y + v0[2] * cross_z;
        }

        let mut boundary_edges = 0usize;
        let mut non_manifold_edges = 0usize;

        for (&(u, v), &cnt) in &directed_edges {
            if cnt > 1 {
                non_manifold_edges += cnt - 1;
            }
            let rev = directed_edges.get(&(v, u)).copied().unwrap_or(0);
            if rev == 0 {
                boundary_edges += 1;
            }
        }

        let signed_volume_mm3 = volume6 / 6.0;
        let is_watertight = !self.triangles.is_empty()
            && boundary_edges == 0
            && non_manifold_edges == 0
            && signed_volume_mm3 > 0.0;

        MeshQualityReport {
            triangle_count: self.triangles.len(),
            boundary_edges,
            non_manifold_edges,
            signed_volume_mm3,
            is_watertight,
        }
    }
}
