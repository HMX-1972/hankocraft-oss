// Created by Gemini Neon
use crate::core::font::FONT_SHIPPORI_MINCHO;
use crate::core::geometry::generate_hanko;
use crate::core::params::{FontChoice, HankoParams, HankoShape, HankoStyle, TextDirection};
use egui::IconData;

/// 64x64 の朱色「印」丸はんこアイコン（RGBA8）を生成する（2xスーパーサンプリングで滑らかに描画）
pub fn build_hanko_icon_rgba(size: u32) -> Vec<u8> {
    let ss = 2u32;
    let w = (size * ss) as usize;
    let h = w;

    // 2x 解像度で背景（角丸和紙タイル）を描画
    let mut buf = vec![[0u8; 4]; w * h];
    let half = w as f32 * 0.5;
    let corner_r = w as f32 * 0.22;
    let margin = w as f32 * 0.04;

    for y in 0..h {
        for x in 0..w {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = (px - half).abs() - (half - margin - corner_r);
            let dy = (py - half).abs() - (half - margin - corner_r);
            let dist = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner_r;
            if dist <= 0.0 {
                // 和紙クリーム背景
                buf[y * w + x] = [251, 246, 236, 255];
            } else if dist <= 1.8 {
                // 薄い縁取り
                buf[y * w + x] = [216, 200, 180, 220];
            }
        }
    }

    // はんこコアを使って「印」の丸印ベクターを生成
    let params = HankoParams {
        text: "印".to_string(),
        font: FontChoice::ShipporiMincho,
        shape: HankoShape::Circle,
        style: HankoStyle::Shubun,
        direction: TextDirection::Vertical,
        size_mm: 20.0,
        border_width_mm: 1.9,
        relief_depth_mm: 1.0,
        handle_height_mm: 4.0,
        stroke_bold_mm: 0.14,
        taper_offset_mm: 0.0,
        text_scale: 0.98,
        letter_spacing: 0.0,
        mirror_for_stamp: false,
        circle_segments: 64,
        ..Default::default()
    };

    if let Ok(out) = generate_hanko(&params, Some(FONT_SHIPPORI_MINCHO)) {
        let scale = (w as f64 * 0.80) / params.size_mm;
        let cx = w as f64 * 0.5;
        let cy = h as f64 * 0.5;
        let vermilion = [202u8, 38, 38, 255];

        for shape in &out.preview_shapes {
            if shape.is_empty() || shape[0].len() < 3 {
                continue;
            }
            let mut flat: Vec<f64> = Vec::new();
            let mut holes: Vec<usize> = Vec::new();
            for (i, contour) in shape.iter().enumerate() {
                if contour.len() < 3 {
                    continue;
                }
                if i > 0 {
                    holes.push(flat.len() / 2);
                }
                for &[x, y] in contour {
                    flat.push(cx + x * scale);
                    flat.push(cy - y * scale);
                }
            }
            let Ok(indices) = earcutr::earcut(&flat, &holes, 2) else {
                continue;
            };
            for tri in indices.chunks_exact(3) {
                let x0 = flat[tri[0] * 2];
                let y0 = flat[tri[0] * 2 + 1];
                let x1 = flat[tri[1] * 2];
                let y1 = flat[tri[1] * 2 + 1];
                let x2 = flat[tri[2] * 2];
                let y2 = flat[tri[2] * 2 + 1];
                rasterize_tri_2d(&mut buf, w, h, x0, y0, x1, y1, x2, y2, vermilion);
            }
        }
    }

    // 2x2 ボックスフィルタでアンチエイリアス縮小
    let out_w = size as usize;
    let mut rgba = Vec::with_capacity(out_w * out_w * 4);
    for y in 0..out_w {
        for x in 0..out_w {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            let mut a = 0u32;
            for sy in 0..2 {
                for sx in 0..2 {
                    let p = buf[(y * 2 + sy) * w + (x * 2 + sx)];
                    r += p[0] as u32;
                    g += p[1] as u32;
                    b += p[2] as u32;
                    a += p[3] as u32;
                }
            }
            rgba.push((r / 4) as u8);
            rgba.push((g / 4) as u8);
            rgba.push((b / 4) as u8);
            rgba.push((a / 4) as u8);
        }
    }
    rgba
}

pub fn build_hanko_app_icon() -> IconData {
    let size = 64u32;
    IconData {
        rgba: build_hanko_icon_rgba(size),
        width: size,
        height: size,
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_tri_2d(
    buf: &mut [[u8; 4]],
    w: usize,
    h: usize,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    color: [u8; 4],
) {
    let min_x = x0.min(x1).min(x2).floor().max(0.0) as usize;
    let max_x = x0.max(x1).max(x2).ceil().min((w - 1) as f64) as usize;
    let min_y = y0.min(y1).min(y2).floor().max(0.0) as usize;
    let max_y = y0.max(y1).max(y2).ceil().min((h - 1) as f64) as usize;

    let area = (x2 - x0) * (y1 - y0) - (y2 - y0) * (x1 - x0);
    if area.abs() < 1e-6 {
        return;
    }
    let inv = 1.0 / area;

    for py in min_y..=max_y {
        let fy = py as f64 + 0.5;
        for px in min_x..=max_x {
            let fx = px as f64 + 0.5;
            let w0 = ((fx - x1) * (y2 - y1) - (fy - y1) * (x2 - x1)) * inv;
            if w0 < -1e-5 {
                continue;
            }
            let w1 = ((fx - x2) * (y0 - y2) - (fy - y2) * (x0 - x2)) * inv;
            if w1 < -1e-5 {
                continue;
            }
            let w2 = 1.0 - w0 - w1;
            if w2 < -1e-5 {
                continue;
            }
            buf[py * w + px] = color;
        }
    }
}

/// 標準 Windows .ico ファイル（32x32 + 64x64 32bit BGRA DIB）を生成する
#[cfg(test)]
fn build_ico_bytes(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<(u32, Vec<u8>)> = Vec::new();
    for &sz in sizes {
        let rgba = build_hanko_icon_rgba(sz);
        let w = sz as usize;
        let h = sz as usize;
        // BITMAPINFOHEADER (40 bytes) + bottom-up BGRA pixels + AND mask
        let mut dib = Vec::new();
        dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
        dib.extend_from_slice(&(sz as i32).to_le_bytes()); // biWidth
        dib.extend_from_slice(&((sz * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
        dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
        dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
        dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
        dib.extend_from_slice(&((w * h * 4) as u32).to_le_bytes()); // biSizeImage
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());

        // Bottom-up BGRA
        for y in (0..h).rev() {
            for x in 0..w {
                let i = (y * w + x) * 4;
                dib.push(rgba[i + 2]); // B
                dib.push(rgba[i + 1]); // G
                dib.push(rgba[i]); // R
                dib.push(rgba[i + 3]); // A
            }
        }
        // AND mask (row padded to 4 bytes)
        let mask_row_bytes = ((w + 31) / 32) * 4;
        dib.resize(dib.len() + mask_row_bytes * h, 0u8);
        images.push((sz, dib));
    }

    let count = images.len() as u16;
    let mut ico = Vec::new();
    // ICONDIR (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICO)
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + 16u32 * count as u32;
    for (sz, dib) in &images {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        ico.push(dim); // width
        ico.push(dim); // height
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bit count
        ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }
    for (_, dib) in images {
        ico.extend_from_slice(&dib);
    }
    ico
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_hanko_ico() {
        let ico = build_ico_bytes(&[32, 64, 128]);
        assert!(ico.len() > 1000);
        // assets/hanko.ico を生成・更新
        let out_path = std::path::Path::new("assets/hanko.ico");
        std::fs::write(out_path, &ico).expect("write assets/hanko.ico");
    }
}
