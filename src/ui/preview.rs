// Created by Gemini Neon
use crate::core::geometry::{HankoOutput, Shapes};
use crate::core::Mesh;
use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitViewMode {
    /// 持ち手の上に印面を少し浮かせて表示（D型ダボが見える）
    Exploded,
    /// 印面パーツ (TPU) のみ表示
    FaceOnly,
    /// 持ち手パーツ (PLA) のみ表示
    HandleOnly,
}

/// 2D印影プレビュー（正像・朱色）を描画する
pub fn draw_2d_stamp_preview(ui: &mut Ui, output: &HankoOutput, size_mm: f64) {
    let available = ui.available_size();
    let side = available.x.min(available.y).clamp(160.0, 320.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());

    let painter = ui.painter_at(rect);

    // 和紙風の背景カード
    painter.rect_filled(rect, 8.0, Color32::from_rgb(250, 247, 240));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, Color32::from_rgb(215, 205, 190)),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let scale = (side * 0.80) / size_mm.max(1.0) as f32;
    let to_screen = |p: [f64; 2]| -> Pos2 {
        Pos2::new(
            center.x + p[0] as f32 * scale,
            center.y - p[1] as f32 * scale,
        )
    };

    // ベース外周の薄いガイド線
    if output.base_contour.len() >= 3 {
        let pts: Vec<Pos2> = output.base_contour.iter().map(|&p| to_screen(p)).collect();
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(180, 160, 150, 110)),
        ));
    }

    // 朱肉カラーで印影（穴あきポリゴン対応）を塗りつぶし
    let vermilion = Color32::from_rgb(198, 40, 40);
    draw_filled_shapes(&painter, &output.preview_shapes, &to_screen, vermilion);
}

fn draw_filled_shapes(
    painter: &egui::Painter,
    shapes: &Shapes,
    to_screen: &impl Fn([f64; 2]) -> Pos2,
    color: Color32,
) {
    let mut egui_mesh = egui::Mesh::default();
    for shape in shapes {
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
                flat.push(x);
                flat.push(y);
            }
        }
        let Ok(indices) = earcutr::earcut(&flat, &holes, 2) else {
            continue;
        };
        let base_vertex = egui_mesh.vertices.len() as u32;
        for pair in flat.chunks_exact(2) {
            let pos = to_screen([pair[0], pair[1]]);
            egui_mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color,
            });
        }
        for idx in indices {
            egui_mesh.indices.push(base_vertex + idx as u32);
        }
    }
    painter.add(egui::Shape::mesh(egui_mesh));
}

/// インタラクティブ3Dプレビュー用のカメラ＆Zバッファテクスチャ状態
pub struct Camera3D {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    texture: Option<TextureHandle>,
    last_render_key: u64,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            yaw: -0.45,
            pitch: 0.72,
            zoom: 1.0,
            texture: None,
            last_render_key: 0,
        }
    }
}

impl Camera3D {
    pub fn reset_view(&mut self) {
        self.yaw = -0.45;
        self.pitch = 0.72;
        self.zoom = 1.0;
        self.last_render_key = 0;
    }

    pub fn invalidate(&mut self) {
        self.last_render_key = 0;
    }
}

struct RenderItem<'a> {
    mesh: &'a Mesh,
    z_offset: f32,
    color_threshold_z: Option<f32>,
    top_rgb: [f32; 3],
    body_rgb: [f32; 3],
    /// 彫りの谷底付近のZ（同色フィラメント時でも文字の凹凸を視認しやすくするためのAO基準）
    relief_base_z: Option<f32>,
    relief_top_z: Option<f32>,
}

/// ピクセル単位Zバッファ付きソフトウェアラスタライザで3Dメッシュを正確に描画する
#[allow(clippy::too_many_arguments)]
pub fn draw_3d_hanko_preview(
    ui: &mut Ui,
    output: &HankoOutput,
    size_mm: f64,
    handle_height_mm: f64,
    plate_thickness_mm: f64,
    relief_depth_mm: f64,
    body_color_rgb: [u8; 3],
    tip_color_rgb: [u8; 3],
    split_mode: SplitViewMode,
    camera: &mut Camera3D,
) {
    let available = ui.available_size();
    let desired = Vec2::new(available.x.max(260.0), available.y.max(260.0));
    let (rect, response) = ui.allocate_exact_size(desired, Sense::drag());

    if response.dragged() {
        let delta = response.drag_delta();
        camera.yaw += delta.x * 0.012;
        camera.pitch = (camera.pitch + delta.y * 0.012).clamp(-1.55, 1.55);
    }

    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.1 {
            camera.zoom = (camera.zoom * (1.0 + scroll * 0.002)).clamp(0.4, 3.0);
        }
    }

    // レンダリング解像度（最大 540px に抑えて高速かつシャープに描画）
    let aspect = (rect.width() / rect.height().max(1.0)).clamp(0.4, 2.5);
    let (img_w, img_h) = if aspect >= 1.0 {
        let w = (rect.width().min(540.0) as usize).max(160);
        let h = ((w as f32 / aspect) as usize).max(160);
        (w, h)
    } else {
        let h = (rect.height().min(540.0) as usize).max(160);
        let w = ((h as f32 * aspect) as usize).max(160);
        (w, h)
    };

    // キャッシュキー計算（変更がなければ前フレームのテクスチャをそのまま再利用）
    let render_key = compute_render_key(
        camera.yaw,
        camera.pitch,
        camera.zoom,
        img_w,
        img_h,
        body_color_rgb,
        tip_color_rgb,
        split_mode,
        output,
    );

    if camera.texture.is_none() || camera.last_render_key != render_key {
        let image = rasterize_scene(
            img_w,
            img_h,
            output,
            size_mm,
            handle_height_mm,
            plate_thickness_mm,
            relief_depth_mm,
            body_color_rgb,
            tip_color_rgb,
            split_mode,
            camera.yaw,
            camera.pitch,
            camera.zoom,
        );
        match camera.texture.as_mut() {
            Some(tex) => tex.set(image, TextureOptions::LINEAR),
            None => {
                camera.texture = Some(ui.ctx().load_texture(
                    "hanko_3d_zbuf_preview",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        camera.last_render_key = render_key;
    }

    let painter = ui.painter_at(rect);
    if let Some(ref tex) = camera.texture {
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, Color32::from_rgb(55, 62, 76)),
        egui::StrokeKind::Inside,
    );
    draw_overlay_hint(&painter, rect, "ドラッグ: 回転 / ホイール: ズーム");
}

#[allow(clippy::too_many_arguments)]
fn compute_render_key(
    yaw: f32,
    pitch: f32,
    zoom: f32,
    w: usize,
    h: usize,
    body_rgb: [u8; 3],
    tip_rgb: [u8; 3],
    split_mode: SplitViewMode,
    output: &HankoOutput,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    yaw.to_bits().hash(&mut hasher);
    pitch.to_bits().hash(&mut hasher);
    zoom.to_bits().hash(&mut hasher);
    w.hash(&mut hasher);
    h.hash(&mut hasher);
    body_rgb.hash(&mut hasher);
    tip_rgb.hash(&mut hasher);
    (split_mode as u8).hash(&mut hasher);
    output.primary_mesh.triangles.len().hash(&mut hasher);
    output
        .color_lower_mesh
        .as_ref()
        .map(|m| m.triangles.len())
        .hash(&mut hasher);
    output
        .color_upper_mesh
        .as_ref()
        .map(|m| m.triangles.len())
        .hash(&mut hasher);
    output
        .handle_mesh
        .as_ref()
        .map(|m| m.triangles.len())
        .hash(&mut hasher);
    output.color_split_z.to_bits().hash(&mut hasher);
    hasher.finish()
}

#[allow(clippy::too_many_arguments)]
fn rasterize_scene(
    w: usize,
    h: usize,
    output: &HankoOutput,
    size_mm: f64,
    handle_height_mm: f64,
    plate_thickness_mm: f64,
    relief_depth_mm: f64,
    body_color_rgb: [u8; 3],
    tip_color_rgb: [u8; 3],
    split_mode: SplitViewMode,
    yaw: f32,
    pitch: f32,
    zoom: f32,
) -> ColorImage {
    let body_f = [
        body_color_rgb[0] as f32,
        body_color_rgb[1] as f32,
        body_color_rgb[2] as f32,
    ];
    let tip_f = [
        tip_color_rgb[0] as f32,
        tip_color_rgb[1] as f32,
        tip_color_rgb[2] as f32,
    ];

    let mut items: Vec<RenderItem<'_>> = Vec::new();
    let total_h: f32;

    if let Some(ref handle_mesh) = output.handle_mesh {
        let h_h = handle_height_mm.max(10.0) as f32;
        let p_h = plate_thickness_mm.max(3.45) as f32;
        let r_d = relief_depth_mm as f32;
        let tip_plate_f = [
            (tip_f[0] * 0.86).min(255.0),
            (tip_f[1] * 0.86 + 18.0).min(255.0),
            (tip_f[2] * 0.86 + 18.0).min(255.0),
        ];
        match split_mode {
            SplitViewMode::Exploded => {
                let gap = 7.0_f32;
                items.push(RenderItem {
                    mesh: handle_mesh,
                    z_offset: 0.0,
                    color_threshold_z: Some(h_h + 0.05),
                    top_rgb: [155.0, 178.0, 210.0],
                    body_rgb: body_f,
                    relief_base_z: None,
                    relief_top_z: None,
                });
                items.push(RenderItem {
                    mesh: &output.primary_mesh,
                    z_offset: h_h + gap,
                    color_threshold_z: Some(p_h + 0.05),
                    top_rgb: tip_f,
                    body_rgb: tip_plate_f,
                    relief_base_z: Some(p_h),
                    relief_top_z: Some(p_h + r_d),
                });
                total_h = h_h + gap + p_h + r_d;
            }
            SplitViewMode::FaceOnly => {
                items.push(RenderItem {
                    mesh: &output.primary_mesh,
                    z_offset: 0.0,
                    color_threshold_z: Some(p_h + 0.05),
                    top_rgb: tip_f,
                    body_rgb: tip_plate_f,
                    relief_base_z: Some(p_h),
                    relief_top_z: Some(p_h + r_d),
                });
                total_h = p_h + r_d;
            }
            SplitViewMode::HandleOnly => {
                items.push(RenderItem {
                    mesh: handle_mesh,
                    z_offset: 0.0,
                    color_threshold_z: Some(h_h + 0.05),
                    top_rgb: [155.0, 178.0, 210.0],
                    body_rgb: body_f,
                    relief_base_z: None,
                    relief_top_z: None,
                });
                total_h = h_h + 2.4;
            }
        }
    } else if let (Some(lower), Some(upper)) = (&output.color_lower_mesh, &output.color_upper_mesh)
    {
        let base_h = handle_height_mm as f32;
        let r_d = relief_depth_mm as f32;
        items.push(RenderItem {
            mesh: lower,
            z_offset: 0.0,
            color_threshold_z: None,
            top_rgb: body_f,
            body_rgb: body_f,
            relief_base_z: Some(base_h),
            relief_top_z: Some(base_h + r_d),
        });
        items.push(RenderItem {
            mesh: upper,
            z_offset: 0.0,
            color_threshold_z: None,
            top_rgb: tip_f,
            body_rgb: tip_f,
            relief_base_z: Some(base_h),
            relief_top_z: Some(base_h + r_d),
        });
        total_h = base_h + r_d;
    } else {
        let base_h = handle_height_mm as f32;
        let r_d = relief_depth_mm as f32;
        items.push(RenderItem {
            mesh: &output.primary_mesh,
            z_offset: 0.0,
            color_threshold_z: Some(base_h + 0.05),
            top_rgb: tip_f,
            body_rgb: body_f,
            relief_base_z: Some(base_h),
            relief_top_z: Some(base_h + r_d),
        });
        total_h = base_h + r_d;
    }

    let bg = Color32::from_rgb(28, 32, 40);
    let mut pixels = vec![bg; w * h];
    let mut z_buf = vec![f32::NEG_INFINITY; w * h];

    let center_z = total_h * 0.5;
    let max_dim = (size_mm as f32).max(total_h).max(10.0);
    let scale = (w.min(h) as f32 * 0.62 / max_dim) * zoom;
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;

    let (sy, cyaw) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();

    let transform = |v: [f32; 3], z_off: f32| -> [f32; 3] {
        let x = v[0];
        let y = v[1];
        let z = v[2] + z_off - center_z;

        let x1 = x * cyaw - y * sy;
        let y1 = x * sy + y * cyaw;
        let z1 = z;

        let x2 = x1;
        let y2 = y1 * cp - z1 * sp;
        let z2 = y1 * sp + z1 * cp;
        [x2, y2, z2]
    };

    // 2灯ライティング（主光源＋補助光）で凹凸の立体感を強調
    let light1 = normalize3([0.38, 0.55, 0.74]);
    let light2 = normalize3([-0.50, -0.25, 0.45]);

    for item in &items {
        for tri in &item.mesh.triangles {
            let p0 = transform(tri.v0, item.z_offset);
            let p1 = transform(tri.v1, item.z_offset);
            let p2 = transform(tri.v2, item.z_offset);

            let ux = p1[0] - p0[0];
            let uy = p1[1] - p0[1];
            let uz = p1[2] - p0[2];
            let vx = p2[0] - p0[0];
            let vy = p2[1] - p0[1];
            let vz = p2[2] - p0[2];
            let nx = uy * vz - uz * vy;
            let ny = uz * vx - ux * vz;
            let nz = ux * vy - uy * vx;

            // 背面カリング
            if nz <= 0.0 {
                continue;
            }

            let sx0 = cx + p0[0] * scale;
            let sy0 = cy - p0[1] * scale;
            let sx1 = cx + p1[0] * scale;
            let sy1 = cy - p1[1] * scale;
            let sx2 = cx + p2[0] * scale;
            let sy2 = cy - p2[1] * scale;

            let min_x = sx0.min(sx1).min(sx2).floor().max(0.0) as i32;
            let max_x = sx0.max(sx1).max(sx2).ceil().min((w - 1) as f32) as i32;
            let min_y = sy0.min(sy1).min(sy2).floor().max(0.0) as i32;
            let max_y = sy0.max(sy1).max(sy2).ceil().min((h - 1) as f32) as i32;

            if min_x > max_x || min_y > max_y {
                continue;
            }

            // スクリーン空間での符号付き面積（Y下向き座標なので CCW は負になる）
            let area = edge_fn(sx0, sy0, sx1, sy1, sx2, sy2);
            if area.abs() < 1e-5 {
                continue;
            }
            let inv_area = 1.0 / area;

            let n = normalize3([nx, ny, nz]);
            let d1 = (n[0] * light1[0] + n[1] * light1[1] + n[2] * light1[2]).max(0.0);
            let d2 = (n[0] * light2[0] + n[1] * light2[1] + n[2] * light2[2]).max(0.0);
            let mut intensity = 0.24 + 0.64 * d1 + 0.16 * d2;

            let avg_local_z = (tri.v0[2] + tri.v1[2] + tri.v2[2]) / 3.0;
            let base_rgb = match item.color_threshold_z {
                Some(th) if avg_local_z >= th => item.top_rgb,
                _ => item.body_rgb,
            };

            // 同色フィラメント時でも文字の彫りがクッキリ見えるよう、谷底(ベース上面)をわずかに暗く、
            // 印面先端をわずかに明るくする疑似AO補正
            if let (Some(rz_base), Some(rz_top)) = (item.relief_base_z, item.relief_top_z) {
                if (avg_local_z - rz_base).abs() < 0.08 {
                    intensity *= 0.80;
                } else if avg_local_z >= rz_top - 0.08 {
                    intensity *= 1.06;
                }
            }

            let color = Color32::from_rgb(
                (base_rgb[0] * intensity).clamp(0.0, 255.0) as u8,
                (base_rgb[1] * intensity).clamp(0.0, 255.0) as u8,
                (base_rgb[2] * intensity).clamp(0.0, 255.0) as u8,
            );

            // ピクセル単位Zバッファ・ラスタライズ
            for py in min_y..=max_y {
                let fy = py as f32 + 0.5;
                let row_off = py as usize * w;
                for px in min_x..=max_x {
                    let fx = px as f32 + 0.5;
                    let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
                    if w0 < -1e-4 {
                        continue;
                    }
                    let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
                    if w1 < -1e-4 {
                        continue;
                    }
                    let w2 = 1.0 - w0 - w1;
                    if w2 < -1e-4 {
                        continue;
                    }

                    let z = w0 * p0[2] + w1 * p1[2] + w2 * p2[2];
                    let idx = row_off + px as usize;
                    if z > z_buf[idx] {
                        z_buf[idx] = z;
                        pixels[idx] = color;
                    }
                }
            }
        }
    }

    ColorImage {
        size: [w, h],
        pixels,
    }
}

#[inline]
fn edge_fn(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

fn draw_overlay_hint(painter: &egui::Painter, rect: Rect, text: &str) {
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0),
        egui::Align2::LEFT_BOTTOM,
        text,
        egui::FontId::proportional(12.0),
        Color32::from_rgba_unmultiplied(210, 215, 225, 180),
    );
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-12 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}
