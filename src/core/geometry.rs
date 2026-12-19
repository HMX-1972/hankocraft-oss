// Created by Gemini Neon
use crate::core::font::layout_text_contours;
use crate::core::params::{HandleStyle, HankoParams, HankoShape, HankoStyle, OutputMode};
use crate::core::stl::{Mesh, MeshQualityReport};
use i_overlay::core::extract::BooleanExtractionBuffer;
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::overlay::FloatOverlay;
use i_overlay::float::single::SingleFloatOverlay;
use i_overlay::mesh::outline::offset::OutlineOffset;
use i_overlay::mesh::style::{LineJoin, OutlineStyle};
use std::collections::HashSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub type Contour = Vec<[f64; 2]>;
pub type Shape = Vec<Contour>;
pub type Shapes = Vec<Shape>;

pub struct HankoOutput {
    /// 2D印影プレビュー用（正像・朱色描画用）
    pub preview_shapes: Shapes,
    /// 印面ベースの輪郭（2Dプレビュー枠用）
    pub base_contour: Contour,
    /// メイン3Dメッシュ（一体型: 単色全体 / 分割型: TPU印面パーツ）
    pub primary_mesh: Mesh,
    pub primary_quality: MeshQualityReport,
    /// 分割型時のPLA持ち手パーツ（一体型時は None）
    pub handle_mesh: Option<Mesh>,
    pub handle_quality: Option<MeshQualityReport>,
    /// 一体型マルチカラー3MF用: 色変更面より下側のパーツ (0 .. color_split_z)
    pub color_lower_mesh: Option<Mesh>,
    pub color_lower_quality: Option<MeshQualityReport>,
    /// 一体型マルチカラー3MF用: 色変更面より上側のパーツ (color_split_z .. H+D)
    pub color_upper_mesh: Option<Mesh>,
    pub color_upper_quality: Option<MeshQualityReport>,
    /// 一体型での実際の色変更面 Z高さ (mm)
    pub color_split_z: f64,
}

fn signed_area(contour: &[[f64; 2]]) -> f64 {
    let n = contour.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        let p0 = contour[i];
        let p1 = contour[(i + 1) % n];
        sum += p0[0] * p1[1] - p1[0] * p0[1];
    }
    sum * 0.5
}

/// 輪郭から重複点・一直線上の共線点を除去する
fn clean_collinear(contour: &mut Contour) {
    let mut changed = true;
    while changed && contour.len() >= 3 {
        changed = false;
        let mut next = Vec::with_capacity(contour.len());
        let n = contour.len();
        for i in 0..n {
            let prev = contour[(i + n - 1) % n];
            let curr = contour[i];
            let next_p = contour[(i + 1) % n];

            let d1x = curr[0] - prev[0];
            let d1y = curr[1] - prev[1];
            let d2x = next_p[0] - curr[0];
            let d2y = next_p[1] - curr[1];

            let len1 = d1x.hypot(d1y);
            let len2 = d2x.hypot(d2y);
            if len1 < 1e-6 || len2 < 1e-6 {
                changed = true;
                continue;
            }
            let cross = (d1x * d2y - d1y * d2x).abs();
            if cross <= 1e-5 * len1 * len2 {
                changed = true;
                continue;
            }
            next.push(curr);
        }
        *contour = next;
    }
}

/// 外周をCCW（面積 > 0）、穴をCW（面積 < 0）に正規化し、共線点・面積ゼロの退化輪郭を除去
fn normalize_winding(shapes: &mut Shapes) {
    shapes.retain_mut(|shape| {
        if shape.is_empty() {
            return false;
        }
        clean_collinear(&mut shape[0]);
        let outer_area = signed_area(&shape[0]);
        if shape[0].len() < 3 || outer_area.abs() < 1e-5 {
            return false;
        }
        if outer_area < 0.0 {
            shape[0].reverse();
        }
        let mut idx = 1;
        while idx < shape.len() {
            clean_collinear(&mut shape[idx]);
            let area = signed_area(&shape[idx]);
            if shape[idx].len() < 3 || area.abs() < 1e-5 {
                shape.remove(idx);
            } else {
                if area > 0.0 {
                    shape[idx].reverse();
                }
                idx += 1;
            }
        }
        true
    });
}

/// 巻き順（外周CCW・穴CW）だけを揃え、共有グラフの頂点列を一切改変しない
fn fix_winding_only(shapes: &mut Shapes) {
    shapes.retain_mut(|shape| {
        if shape.is_empty() || shape[0].len() < 3 {
            return false;
        }
        let outer_area = signed_area(&shape[0]);
        if outer_area.abs() < 1e-6 {
            return false;
        }
        if outer_area < 0.0 {
            shape[0].reverse();
        }
        let mut idx = 1;
        while idx < shape.len() {
            let area = signed_area(&shape[idx]);
            if shape[idx].len() < 3 || area.abs() < 1e-6 {
                shape.remove(idx);
            } else {
                if area > 0.0 {
                    shape[idx].reverse();
                }
                idx += 1;
            }
        }
        true
    });
}

fn make_ellipse(rx: f64, ry: f64, segments: usize) -> Contour {
    let segs = segments.max(24);
    (0..segs)
        .map(|i| {
            let angle = TAU * (i as f64) / (segs as f64);
            [rx * angle.cos(), ry * angle.sin()]
        })
        .collect()
}

fn make_rounded_square(size: f64, corner_radius: f64, corner_segs: usize) -> Contour {
    let half = size * 0.5;
    let r = corner_radius.clamp(0.0, half * 0.45);
    if r < 1e-4 {
        return vec![
            [-half, -half],
            [half, -half],
            [half, half],
            [-half, half],
        ];
    }

    let mut pts = Vec::with_capacity(corner_segs * 4);
    let centers = [
        (half - r, half - r, 0.0),
        (-half + r, half - r, FRAC_PI_2),
        (-half + r, -half + r, PI),
        (half - r, -half + r, 3.0 * FRAC_PI_2),
    ];

    for (cx, cy, start_angle) in centers {
        for i in 0..=corner_segs {
            let a = start_angle + (FRAC_PI_2 * i as f64) / (corner_segs as f64);
            pts.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    pts
}

/// 印面ベース輪郭を生成（inset_mm で内側に均一縮小）
fn make_base_contour(params: &HankoParams, inset_mm: f64) -> Contour {
    let h = (params.size_mm - inset_mm * 2.0).max(2.0);
    match params.shape {
        HankoShape::Circle => make_ellipse(h * 0.5, h * 0.5, params.circle_segments),
        HankoShape::Oval => {
            let w = (params.size_mm * params.oval_width_ratio.clamp(0.55, 0.95) - inset_mm * 2.0)
                .max(2.0);
            make_ellipse(w * 0.5, h * 0.5, params.circle_segments)
        }
        HankoShape::Square => {
            let corner_r = (params.size_mm * params.square_corner_ratio.clamp(0.0, 0.30)
                - inset_mm)
                .max(0.0);
            make_rounded_square(h, corner_r, 6)
        }
    }
}

/// 上下向きを間違えないD型ダボ輪郭（+Y側がフラット、CCW）
fn make_d_dowel(radius: f64, segments: usize) -> Contour {
    let segs = segments.max(32);
    let y_cut = radius * 0.48;
    let mut pts = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = TAU * (i as f64) / (segs as f64);
        let x = radius * a.cos();
        let y = (radius * a.sin()).min(y_cut);
        pts.push([x, y]);
    }
    // フラット面の重複・共線点を整理
    clean_collinear(&mut pts);
    if signed_area(&pts) < 0.0 {
        pts.reverse();
    }
    pts
}

fn mirror_shapes_x(shapes: &Shapes) -> Shapes {
    let mut mirrored: Shapes = shapes
        .iter()
        .map(|shape| {
            shape
                .iter()
                .map(|contour| contour.iter().map(|&[x, y]| [-x, y]).collect())
                .collect()
        })
        .collect();
    normalize_winding(&mut mirrored);
    mirrored
}

fn offset_shapes(shapes: &Shapes, delta_mm: f64) -> Shapes {
    if shapes.is_empty() || delta_mm.abs() < 1e-4 {
        return shapes.clone();
    }
    let style = OutlineStyle::new(delta_mm).line_join(LineJoin::Round(0.35));
    let mut res = shapes.outline(&style);
    normalize_winding(&mut res);
    res
}

/// 1つのShape（外周＋穴）をearcutrで三角形分割し、指定Z高さの水平面としてメッシュへ追加
fn triangulate_shape_to_mesh(shape: &Shape, z: f64, face_up: bool, mesh: &mut Mesh) {
    if shape.is_empty() || shape[0].len() < 3 {
        return;
    }

    let mut flat_coords: Vec<f64> = Vec::new();
    let mut hole_indices: Vec<usize> = Vec::new();

    for (i, contour) in shape.iter().enumerate() {
        if contour.len() < 3 {
            continue;
        }
        if i > 0 {
            hole_indices.push(flat_coords.len() / 2);
        }
        for &[x, y] in contour {
            flat_coords.push(x);
            flat_coords.push(y);
        }
    }

    let Ok(indices) = earcutr::earcut(&flat_coords, &hole_indices, 2) else {
        return;
    };

    let mut tris: Vec<([f64; 2], [f64; 2], [f64; 2])> = Vec::with_capacity(indices.len() / 3);
    for tri in indices.chunks_exact(3) {
        let i0 = tri[0] * 2;
        let i1 = tri[1] * 2;
        let i2 = tri[2] * 2;
        tris.push((
            [flat_coords[i0], flat_coords[i0 + 1]],
            [flat_coords[i1], flat_coords[i1 + 1]],
            [flat_coords[i2], flat_coords[i2 + 1]],
        ));
    }

    let all_pts: Vec<[f64; 2]> = flat_coords.chunks_exact(2).map(|c| [c[0], c[1]]).collect();
    split_t_junctions(&mut tris, &all_pts);

    for (a, b, c) in tris {
        let p0 = [a[0], a[1], z];
        let p1 = [b[0], b[1], z];
        let p2 = [c[0], c[1], z];
        if face_up {
            mesh.push_tri(p0, p1, p2);
        } else {
            mesh.push_tri(p0, p2, p1);
        }
    }
}

/// 三角形の「境界エッジ（逆向きエッジを持たない辺）」のみに対してT字ジャンクションを解消
fn split_t_junctions(tris: &mut Vec<([f64; 2], [f64; 2], [f64; 2])>, pts: &[[f64; 2]]) {
    let q = |p: [f64; 2]| -> (i64, i64) {
        (
            (p[0] * 100_000.0).round() as i64,
            (p[1] * 100_000.0).round() as i64,
        )
    };

    let mut all_edges: HashSet<((i64, i64), (i64, i64))> = HashSet::with_capacity(tris.len() * 3);
    for &(a, b, c) in tris.iter() {
        let qa = q(a);
        let qb = q(b);
        let qc = q(c);
        all_edges.insert((qa, qb));
        all_edges.insert((qb, qc));
        all_edges.insert((qc, qa));
    }

    let max_tris = tris.len().saturating_mul(2).max(1024);
    let mut i = 0;
    while i < tris.len() && tris.len() < max_tris {
        let (a, b, c) = tris[i];
        let edges = [(a, b, c), (b, c, a), (c, a, b)];
        let mut did_split = false;

        for (u, v, opp) in edges {
            if all_edges.contains(&(q(v), q(u))) {
                continue;
            }
            let dx = v[0] - u[0];
            let dy = v[1] - u[1];
            let len_sq = dx * dx + dy * dy;
            if len_sq < 1e-8 {
                continue;
            }
            let len = len_sq.sqrt();
            let min_x = u[0].min(v[0]) - 1e-5;
            let max_x = u[0].max(v[0]) + 1e-5;
            let min_y = u[1].min(v[1]) - 1e-5;
            let max_y = u[1].max(v[1]) + 1e-5;

            for &p in pts {
                if p[0] < min_x || p[0] > max_x || p[1] < min_y || p[1] > max_y {
                    continue;
                }
                if (p[0] - u[0]).hypot(p[1] - u[1]) < 1e-5
                    || (p[0] - v[0]).hypot(p[1] - v[1]) < 1e-5
                    || (p[0] - opp[0]).hypot(p[1] - opp[1]) < 1e-5
                {
                    continue;
                }
                let px = p[0] - u[0];
                let py = p[1] - u[1];
                let t = (px * dx + py * dy) / len_sq;
                if t <= 1e-5 || t >= 1.0 - 1e-5 {
                    continue;
                }
                let dist = (px * dy - py * dx).abs() / len;
                if dist < 1e-5 {
                    let qu = q(u);
                    let qv = q(v);
                    let qp = q(p);
                    let qopp = q(opp);
                    all_edges.remove(&(qu, qv));
                    all_edges.insert((qu, qp));
                    all_edges.insert((qp, qv));
                    all_edges.insert((qp, qopp));
                    all_edges.insert((qopp, qp));

                    tris[i] = (u, p, opp);
                    tris.push((p, v, opp));
                    did_split = true;
                    break;
                }
            }
            if did_split {
                break;
            }
        }

        if !did_split {
            i += 1;
        }
    }
}

/// 輪郭の垂直壁を z_bottom → z_top へ追加
fn add_vertical_walls(contour: &[[f64; 2]], z_bottom: f64, z_top: f64, mesh: &mut Mesh) {
    let n = contour.len();
    if n < 2 {
        return;
    }
    for i in 0..n {
        let a = contour[i];
        let b = contour[(i + 1) % n];
        if (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-7 {
            continue;
        }
        let a0 = [a[0], a[1], z_bottom];
        let b0 = [b[0], b[1], z_bottom];
        let b1 = [b[0], b[1], z_top];
        let a1 = [a[0], a[1], z_top];
        mesh.push_tri(a0, b0, b1);
        mesh.push_tri(a0, b1, a1);
    }
}

/// くびれグリップのプロファイル倍率 s(t)（t=0:底面, t=1:印面接合部）
fn grip_scale(style: HandleStyle, t: f64) -> f64 {
    match style {
        HandleStyle::Standard | HandleStyle::PlateOnly => 1.0,
        HandleStyle::TaperedGrip => {
            // t=0 で 0.90、t=0.42 で最小 0.72、t=1.0 で 1.00（オーバーハング角45°以内でサポート不要）
            if t < 0.42 {
                let u = t / 0.42;
                let smooth = 0.5 - 0.5 * (PI * u).cos();
                0.90 - 0.18 * smooth
            } else {
                let u = (t - 0.42) / 0.58;
                let smooth = 0.5 - 0.5 * (PI * u).cos();
                0.72 + 0.28 * smooth
            }
        }
    }
}

/// 持ち手12時方向（+Y側）の「あたり（指先目印突起）」の半径方向オフセット (mm)
fn atari_bump(p: [f64; 2], t: f64, enabled: bool, handle_h: f64) -> f64 {
    if !enabled || handle_h < 12.0 {
        return 0.0;
    }
    // 高さ方向: 0.72 〜 0.88 の範囲で滑らかに盛り上がる
    if t <= 0.72 || t >= 0.88 {
        return 0.0;
    }
    let r = p[0].hypot(p[1]);
    if r < 1e-5 {
        return 0.0;
    }
    // 12時方向 (+Y) からの角度 cos(theta) = y / r
    let cos_a = p[1] / r;
    if cos_a <= 0.92 {
        return 0.0;
    }
    let ang_w = ((cos_a - 0.92) / 0.08).clamp(0.0, 1.0);
    let ang_smooth = ang_w * ang_w * (3.0 - 2.0 * ang_w);
    let z_u = (t - 0.72) / 0.16;
    let z_smooth = (PI * z_u).sin().powi(2);
    1.1 * ang_smooth * z_smooth
}

fn map_handle_pt(
    p: [f64; 2],
    handle_style: HandleStyle,
    t: f64,
    show_atari: bool,
    handle_h: f64,
) -> [f64; 2] {
    let sc = grip_scale(handle_style, t);
    let bump = atari_bump(p, t, show_atari, handle_h);
    let r = p[0].hypot(p[1]);
    if bump > 0.0 && r > 1e-5 {
        [p[0] * sc + (p[0] / r) * bump, p[1] * sc + (p[1] / r) * bump]
    } else {
        [p[0] * sc, p[1] * sc]
    }
}

/// 持ち手の任意Z区間 [z_start, z_end] をロフト生成し、必要に応じて底面・上面を蓋する
fn add_handle_body_range(
    base_exact: &Shapes,
    handle_style: HandleStyle,
    handle_h: f64,
    show_atari: bool,
    z_start: f64,
    z_end: f64,
    cap_bottom: bool,
    cap_top: bool,
    mesh: &mut Mesh,
) {
    if z_end <= z_start + 1e-5 || handle_h <= 1e-5 {
        return;
    }
    let use_loft = handle_style == HandleStyle::TaperedGrip || (show_atari && handle_h >= 12.0);
    let span_ratio = ((z_end - z_start) / handle_h).clamp(0.0, 1.0);
    let slices: usize = if use_loft {
        ((24.0 * span_ratio).ceil() as usize).max(2)
    } else {
        1
    };

    let t_start = (z_start / handle_h).clamp(0.0, 1.0);
    let t_end = (z_end / handle_h).clamp(0.0, 1.0);

    // 底面 (Z = z_start, 法線 -Z)
    if cap_bottom {
        for shape in base_exact {
            let mapped_shape: Shape = shape
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|&p| map_handle_pt(p, handle_style, t_start, show_atari, handle_h))
                        .collect()
                })
                .collect();
            triangulate_shape_to_mesh(&mapped_shape, z_start, false, mesh);
        }
    }

    // 上面 (Z = z_end, 法線 +Z)
    if cap_top {
        for shape in base_exact {
            let mapped_shape: Shape = shape
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|&p| map_handle_pt(p, handle_style, t_end, show_atari, handle_h))
                        .collect()
                })
                .collect();
            triangulate_shape_to_mesh(&mapped_shape, z_end, true, mesh);
        }
    }

    // 側面ロフト (z_start -> z_end)
    for shape in base_exact {
        for contour in shape {
            let n = contour.len();
            if n < 2 {
                continue;
            }
            for s in 0..slices {
                let u0 = s as f64 / slices as f64;
                let u1 = (s + 1) as f64 / slices as f64;
                let z0 = z_start + (z_end - z_start) * u0;
                let z1 = z_start + (z_end - z_start) * u1;
                let t0 = (z0 / handle_h).clamp(0.0, 1.0);
                let t1 = (z1 / handle_h).clamp(0.0, 1.0);

                for i in 0..n {
                    let a = contour[i];
                    let b = contour[(i + 1) % n];
                    let a0_2 = map_handle_pt(a, handle_style, t0, show_atari, handle_h);
                    let b0_2 = map_handle_pt(b, handle_style, t0, show_atari, handle_h);
                    let b1_2 = map_handle_pt(b, handle_style, t1, show_atari, handle_h);
                    let a1_2 = map_handle_pt(a, handle_style, t1, show_atari, handle_h);

                    mesh.push_tri(
                        [a0_2[0], a0_2[1], z0],
                        [b0_2[0], b0_2[1], z0],
                        [b1_2[0], b1_2[1], z1],
                    );
                    mesh.push_tri(
                        [a0_2[0], a0_2[1], z0],
                        [b1_2[0], b1_2[1], z1],
                        [a1_2[0], a1_2[1], z1],
                    );
                }
            }
        }
    }
}

/// 持ち手の外側面をロフト生成し、底面(Z=0)も完全に閉じる
fn add_handle_body(
    base_exact: &Shapes,
    handle_style: HandleStyle,
    handle_h: f64,
    show_atari: bool,
    mesh: &mut Mesh,
) {
    add_handle_body_range(
        base_exact,
        handle_style,
        handle_h,
        show_atari,
        0.0,
        handle_h,
        true,
        false,
        mesh,
    );
}

/// 印面凸部レイヤー群だけを独立した閉じたソリッド (z_bottom .. layers.last().0) として生成する
fn build_standalone_relief_stack(z_bottom: f64, layers: &[(f64, Shapes)], mesh: &mut Mesh) {
    if layers.is_empty() {
        return;
    }
    let mut buf = BooleanExtractionBuffer::default();
    let mut current_layer = layers[0].1.clone();
    fix_winding_only(&mut current_layer);

    // 底面 (Z = z_bottom, 法線 -Z)
    for s in &current_layer {
        triangulate_shape_to_mesh(s, z_bottom, false, mesh);
    }

    let mut curr_z = z_bottom;
    for idx in 0..layers.len() {
        let next_z = layers[idx].0;
        if idx + 1 < layers.len() {
            let next_raw = &layers[idx + 1].1;
            let mut ov = FloatOverlay::with_subj_and_clip(&current_layer, next_raw);
            if let Some(graph) = ov.build_graph_view(FillRule::NonZero) {
                let mut lower_exact = graph.extract_shapes(OverlayRule::Subject, &mut buf);
                let mut step_ring = graph.extract_shapes(OverlayRule::Difference, &mut buf);
                let mut upper_exact = graph.extract_shapes(OverlayRule::Clip, &mut buf);
                fix_winding_only(&mut lower_exact);
                fix_winding_only(&mut step_ring);
                fix_winding_only(&mut upper_exact);

                for s in &lower_exact {
                    for c in s {
                        add_vertical_walls(c, curr_z, next_z, mesh);
                    }
                }
                for s in &step_ring {
                    triangulate_shape_to_mesh(s, next_z, true, mesh);
                }

                current_layer = upper_exact;
                curr_z = next_z;
            }
        } else {
            for s in &current_layer {
                triangulate_shape_to_mesh(s, next_z, true, mesh);
                for c in s {
                    add_vertical_walls(c, curr_z, next_z, mesh);
                }
            }
        }
    }
}

/// 凸部レイヤー列を指定 Z = split_z で (下側レイヤー列, 上側レイヤー列) に分割する
fn split_layers_at_z(
    z_base: f64,
    layers: &[(f64, Shapes)],
    split_z: f64,
) -> (Vec<(f64, Shapes)>, Vec<(f64, Shapes)>) {
    let mut lower = Vec::new();
    let mut upper = Vec::new();
    let mut prev_z = z_base;

    for (top_z, shapes) in layers {
        if *top_z <= split_z + 1e-4 {
            lower.push((*top_z, shapes.clone()));
        } else if prev_z >= split_z - 1e-4 {
            upper.push((*top_z, shapes.clone()));
        } else {
            // split_z がこの段の途中を通過する場合
            lower.push((split_z, shapes.clone()));
            upper.push((*top_z, shapes.clone()));
        }
        prev_z = *top_z;
    }

    (lower, upper)
}

/// ベース上面 (Z = z_start) の上に、複数段の凸部レイヤーを共有グラフで100% Watertightに積層する
/// 戻り値: 共有グラフで確定した最下段の base_exact（持ち手側と共有するため）
fn build_stacked_relief(
    base_contour: &Contour,
    z_start: f64,
    layers: &[(f64, Shapes)], // (この段の上面Z高さ, この段の2D形状) 下段→上段の順
    mesh: &mut Mesh,
) -> Shapes {
    let mut buf = BooleanExtractionBuffer::default();

    if layers.is_empty() {
        let mut base_exact = vec![vec![base_contour.clone()]];
        normalize_winding(&mut base_exact);
        for s in &base_exact {
            triangulate_shape_to_mesh(s, z_start, true, mesh);
        }
        return base_exact;
    }

    // 最下段: Base と layers[0] の共有グラフ
    let mut ov0 = FloatOverlay::with_subj_and_clip(base_contour, &layers[0].1);
    let (mut base_exact, mut base_top, mut current_layer) =
        if let Some(graph) = ov0.build_graph_view(FillRule::NonZero) {
            (
                graph.extract_shapes(OverlayRule::Subject, &mut buf),
                graph.extract_shapes(OverlayRule::Difference, &mut buf),
                graph.extract_shapes(OverlayRule::Clip, &mut buf),
            )
        } else {
            let mut b = vec![vec![base_contour.clone()]];
            normalize_winding(&mut b);
            for s in &b {
                triangulate_shape_to_mesh(s, z_start, true, mesh);
            }
            return b;
        };

    fix_winding_only(&mut base_exact);
    fix_winding_only(&mut base_top);
    fix_winding_only(&mut current_layer);

    // Base 上面 (Z = z_start)
    for s in &base_top {
        triangulate_shape_to_mesh(s, z_start, true, mesh);
    }

    let mut curr_z = z_start;

    for idx in 0..layers.len() {
        let next_z = layers[idx].0;

        if idx + 1 < layers.len() {
            // 次の段がある: current_layer (下段) と layers[idx+1] (上段) を共有グラフで結合
            let next_raw = &layers[idx + 1].1;
            let mut ov = FloatOverlay::with_subj_and_clip(&current_layer, next_raw);
            if let Some(graph) = ov.build_graph_view(FillRule::NonZero) {
                let mut lower_exact = graph.extract_shapes(OverlayRule::Subject, &mut buf);
                let mut step_ring = graph.extract_shapes(OverlayRule::Difference, &mut buf);
                let mut upper_exact = graph.extract_shapes(OverlayRule::Clip, &mut buf);
                fix_winding_only(&mut lower_exact);
                fix_winding_only(&mut step_ring);
                fix_winding_only(&mut upper_exact);

                // 現段の側面 (curr_z -> next_z)
                for s in &lower_exact {
                    for c in s {
                        add_vertical_walls(c, curr_z, next_z, mesh);
                    }
                }
                // 段差の水平面 (Z = next_z, 法線 +Z)
                for s in &step_ring {
                    triangulate_shape_to_mesh(s, next_z, true, mesh);
                }

                current_layer = upper_exact;
                curr_z = next_z;
            }
        } else {
            // 最上段: 側面 (curr_z -> next_z) と 上面 (Z = next_z)
            for s in &current_layer {
                triangulate_shape_to_mesh(s, next_z, true, mesh);
                for c in s {
                    add_vertical_walls(c, curr_z, next_z, mesh);
                }
            }
        }
    }

    base_exact
}

/// 印面パーツの底面 (Z = 0) にD型凹ダボ穴を開け、プレート外側面 (Z = 0 -> plate_h) を張る
/// base_exact_top の頂点を一切再量子化せずそのまま使用することで Z=plate_h との100%一致を保証する
fn add_plate_with_dowel_socket(
    base_exact_top: &Shapes,
    plate_h: f64,
    hole_contour: &Contour,
    hole_depth: f64,
    mesh: &mut Mesh,
) {
    let mut hole_ccw = hole_contour.clone();
    clean_collinear(&mut hole_ccw);
    if signed_area(&hole_ccw) < 0.0 {
        hole_ccw.reverse();
    }
    let mut hole_cw = hole_ccw.clone();
    hole_cw.reverse();

    // プレート外側面 (Z = 0 -> plate_h) と 底面リング (Z = 0, 法線 -Z)
    for (idx, s) in base_exact_top.iter().enumerate() {
        for c in s {
            add_vertical_walls(c, 0.0, plate_h, mesh);
        }
        if idx == 0 && !s.is_empty() && hole_cw.len() >= 3 {
            let mut ring_shape = s.clone();
            ring_shape.push(hole_cw.clone());
            triangulate_shape_to_mesh(&ring_shape, 0.0, false, mesh);
        } else {
            triangulate_shape_to_mesh(s, 0.0, false, mesh);
        }
    }

    // 凹ダボ穴の天井 (Z = hole_depth, 法線 -Z) と 内壁 (Z = 0 -> hole_depth, 内側法線=CW)
    if hole_ccw.len() >= 3 {
        let hole_shape = vec![hole_ccw];
        triangulate_shape_to_mesh(&hole_shape, hole_depth, false, mesh);
        add_vertical_walls(&hole_cw, 0.0, hole_depth, mesh);
    }
}

/// はんこ2D印影とWatertight 3Dメッシュ（一体型またはTPU/PLA分割型）を生成する
pub fn generate_hanko(
    params: &HankoParams,
    custom_font: Option<&[u8]>,
) -> Result<HankoOutput, String> {
    let base_contour = make_base_contour(params, 0.0);
    let relief_clip_contour = make_base_contour(params, 0.05);

    // 1. 文字の輪郭を抽出して NonZero ルールでクリーン化
    let raw_text_contours = layout_text_contours(params, custom_font)?;
    let mut clean_text: Shapes = if raw_text_contours.is_empty() {
        Vec::new()
    } else {
        FloatOverlay::with_subj(&raw_text_contours)
            .overlay(OverlayRule::Subject, FillRule::NonZero)
    };
    normalize_winding(&mut clean_text);

    // 2. 最小線幅補正（太らせオフセット）を適用
    if params.stroke_bold_mm > 0.005 && !clean_text.is_empty() {
        clean_text = offset_shapes(&clean_text, params.stroke_bold_mm);
    }

    // 3. スタイル（朱文 / 白文）と枠線の合成
    let mut preview_shapes: Shapes = match params.style {
        HankoStyle::Shubun => {
            let mut combined = clean_text;
            if params.border_width_mm > 0.05 {
                let inner_hole =
                    make_base_contour(params, 0.05 + params.border_width_mm.max(0.0));
                let border_ring = relief_clip_contour.overlay(
                    &inner_hole,
                    OverlayRule::Difference,
                    FillRule::EvenOdd,
                );
                combined = if combined.is_empty() {
                    border_ring
                } else {
                    combined.overlay(&border_ring, OverlayRule::Union, FillRule::NonZero)
                };
            }
            if combined.is_empty() {
                Vec::new()
            } else {
                combined.overlay(
                    &relief_clip_contour,
                    OverlayRule::Intersect,
                    FillRule::NonZero,
                )
            }
        }
        HankoStyle::Hakubun => {
            if clean_text.is_empty() {
                vec![vec![relief_clip_contour.clone()]]
            } else {
                relief_clip_contour.overlay(&clean_text, OverlayRule::Difference, FillRule::NonZero)
            }
        }
    };
    normalize_winding(&mut preview_shapes);

    // 4. 3D造形用の凸部形状（ミラー反転）
    let relief_top = if params.mirror_for_stamp {
        mirror_shapes_x(&preview_shapes)
    } else {
        preview_shapes.clone()
    };

    // 5. 抜き勾配（多段テーパー）レイヤーを構築
    //    各段が厳密な包含関係 (Base ⊃ bot ⊃ mid ⊃ top) を持つよう 0.03mm ずつクリップ半径をずらし、
    //    段同士の境界エッジ重複による頂点ズレを完全に防ぐ
    let d = params.relief_depth_mm.max(0.4);
    let clip_bot = make_base_contour(params, 0.03);
    let clip_mid = make_base_contour(params, 0.06);
    let clip_top = make_base_contour(params, 0.09);

    let build_layers = |z_base: f64| -> Vec<(f64, Shapes)> {
        if relief_top.is_empty() {
            return Vec::new();
        }
        let taper = params.taper_offset_mm.clamp(0.0, 0.35);
        if taper > 0.02 {
            let mut top_c =
                relief_top.overlay(&clip_top, OverlayRule::Intersect, FillRule::NonZero);
            let mut mid_c = offset_shapes(&top_c, taper * 0.5)
                .overlay(&top_c, OverlayRule::Union, FillRule::NonZero)
                .overlay(&clip_mid, OverlayRule::Intersect, FillRule::NonZero);
            let mut bot_c = offset_shapes(&top_c, taper)
                .overlay(&mid_c, OverlayRule::Union, FillRule::NonZero)
                .overlay(&clip_bot, OverlayRule::Intersect, FillRule::NonZero);
            normalize_winding(&mut top_c);
            normalize_winding(&mut mid_c);
            normalize_winding(&mut bot_c);
            vec![
                (z_base + d * 0.35, bot_c),
                (z_base + d * 0.70, mid_c),
                (z_base + d, top_c),
            ]
        } else {
            vec![(z_base + d, relief_top.clone())]
        }
    };

    // 6. 出力モード（一体型 / 分割型）に応じてメッシュを生成
    match params.output_mode {
        OutputMode::SinglePiece => {
            let h = params.effective_single_base_height();
            let show_atari = params.show_atari && params.handle_style != HandleStyle::PlateOnly;
            let layers = build_layers(h);

            // (1) 単色STL用の完全一体型メッシュ
            let mut mesh = Mesh::default();
            let base_exact = build_stacked_relief(&base_contour, h, &layers, &mut mesh);
            add_handle_body(&base_exact, params.handle_style, h, show_atari, &mut mesh);
            let quality = mesh.verify_watertight();

            // (2) マルチカラー3MF用: 色変更面 split_z で上下2パーツに完全Watertight分割
            let split_z = params.resolved_color_split_z();
            let mut lower_mesh = Mesh::default();
            let mut upper_mesh = Mesh::default();

            if split_z <= h - 0.05 {
                // ケースA: 持ち手（またはプレート）の途中で色変更
                add_handle_body_range(
                    &base_exact,
                    params.handle_style,
                    h,
                    show_atari,
                    0.0,
                    split_z,
                    true,
                    true,
                    &mut lower_mesh,
                );
                let upper_base_exact =
                    build_stacked_relief(&base_contour, h, &layers, &mut upper_mesh);
                add_handle_body_range(
                    &upper_base_exact,
                    params.handle_style,
                    h,
                    show_atari,
                    split_z,
                    h,
                    true,
                    false,
                    &mut upper_mesh,
                );
            } else if split_z >= h + 0.05 && !layers.is_empty() {
                // ケースC: 印面凸部の途中で色変更
                let (lower_layers, upper_layers) = split_layers_at_z(h, &layers, split_z);
                let lower_base_exact =
                    build_stacked_relief(&base_contour, h, &lower_layers, &mut lower_mesh);
                add_handle_body(
                    &lower_base_exact,
                    params.handle_style,
                    h,
                    show_atari,
                    &mut lower_mesh,
                );
                build_standalone_relief_stack(split_z, &upper_layers, &mut upper_mesh);
            } else {
                // ケースB: 印面の付け根 (Z = H) で色変更（デフォルト）
                add_handle_body_range(
                    &base_exact,
                    params.handle_style,
                    h,
                    show_atari,
                    0.0,
                    h,
                    true,
                    true,
                    &mut lower_mesh,
                );
                build_standalone_relief_stack(h, &layers, &mut upper_mesh);
            }

            let lower_q = lower_mesh.verify_watertight();
            let upper_q = upper_mesh.verify_watertight();

            Ok(HankoOutput {
                preview_shapes,
                base_contour,
                primary_mesh: mesh,
                primary_quality: quality,
                handle_mesh: None,
                handle_quality: None,
                color_lower_mesh: Some(lower_mesh),
                color_lower_quality: Some(lower_q),
                color_upper_mesh: Some(upper_mesh),
                color_upper_quality: Some(upper_q),
                color_split_z: split_z,
            })
        }
        OutputMode::SplitTpuPla => {
            // ダボ寸法計算（印面の最小幅に収まるように自動決定）
            let min_span = match params.shape {
                HankoShape::Oval => params.size_mm * params.oval_width_ratio.clamp(0.55, 0.95),
                _ => params.size_mm,
            };
            let dowel_r = (min_span * 0.24).clamp(2.0, 4.5);
            let clearance = params.dowel_clearance_mm.clamp(0.05, 0.5);
            let dowel_h = 2.4;
            let hole_depth = dowel_h + 0.25;
            let plate_h = params.plate_thickness_mm.max(hole_depth + 0.8);

            // (A) 印面パーツ (TPU向け): 底面に凹ダボ穴 + 上面に印面凸部
            let face_layers = build_layers(plate_h);
            let mut face_mesh = Mesh::default();
            let face_base_exact =
                build_stacked_relief(&base_contour, plate_h, &face_layers, &mut face_mesh);
            let socket_contour = make_d_dowel(dowel_r + clearance, 36);
            add_plate_with_dowel_socket(
                &face_base_exact,
                plate_h,
                &socket_contour,
                hole_depth,
                &mut face_mesh,
            );
            let face_quality = face_mesh.verify_watertight();

            // (B) 持ち手パーツ (PLA向け): 持ち手本体 + 上面にD型凸ダボ
            let handle_h = params.handle_height_mm.max(10.0);
            let handle_style = if params.handle_style == HandleStyle::PlateOnly {
                HandleStyle::TaperedGrip
            } else {
                params.handle_style
            };
            let pin_contour = make_d_dowel(dowel_r, 36);
            let mut pin_shapes = vec![vec![pin_contour]];
            normalize_winding(&mut pin_shapes);

            let mut handle_mesh = Mesh::default();
            let handle_base_exact = build_stacked_relief(
                &base_contour,
                handle_h,
                &[(handle_h + dowel_h, pin_shapes)],
                &mut handle_mesh,
            );
            add_handle_body(
                &handle_base_exact,
                handle_style,
                handle_h,
                params.show_atari,
                &mut handle_mesh,
            );
            let handle_quality = handle_mesh.verify_watertight();

            Ok(HankoOutput {
                preview_shapes,
                base_contour,
                primary_mesh: face_mesh,
                primary_quality: face_quality,
                handle_mesh: Some(handle_mesh),
                handle_quality: Some(handle_quality),
                color_lower_mesh: None,
                color_lower_quality: None,
                color_upper_mesh: None,
                color_upper_quality: None,
                color_split_z: handle_h,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::params::FontChoice;

    #[test]
    fn test_watertight_phase2_variants() {
        // 1. 一体型（楕円印・くびれグリップ・あたり・太らせ・3段テーパー）
        let p_oval = HankoParams {
            text: "愛美".to_string(),
            shape: HankoShape::Oval,
            style: HankoStyle::Shubun,
            font: FontChoice::ShipporiMincho,
            handle_style: HandleStyle::TaperedGrip,
            show_atari: true,
            stroke_bold_mm: 0.10,
            taper_offset_mm: 0.14,
            output_mode: OutputMode::SinglePiece,
            ..Default::default()
        };
        let out_oval = generate_hanko(&p_oval, None).expect("oval failed");
        println!(
            "  [Oval+Grip+Bold+Taper] tris={}, vol={:.1}, wt={}",
            out_oval.primary_quality.triangle_count,
            out_oval.primary_quality.signed_volume_mm3,
            out_oval.primary_quality.is_watertight
        );
        assert!(out_oval.primary_quality.is_watertight);

        // 2. TPU/PLA分割型（丸印・佑字粛・複雑漢字「齋藤」・D型ダボ）
        let p_split = HankoParams {
            text: "齋藤".to_string(),
            shape: HankoShape::Circle,
            style: HankoStyle::Shubun,
            font: FontChoice::YujiSyuku,
            handle_style: HandleStyle::TaperedGrip,
            show_atari: true,
            stroke_bold_mm: 0.08,
            taper_offset_mm: 0.12,
            output_mode: OutputMode::SplitTpuPla,
            ..Default::default()
        };
        let out_split = generate_hanko(&p_split, None).expect("split failed");
        let hq = out_split.handle_quality.as_ref().expect("missing handle");
        println!(
            "  [Split Face TPU] {:?}",
            out_split.primary_quality
        );
        println!(
            "  [Split Handle PLA] tris={}, vol={:.1}, wt={}",
            hq.triangle_count, hq.signed_volume_mm3, hq.is_watertight
        );
        assert!(out_split.primary_quality.is_watertight);
        assert!(hq.is_watertight);

        // 3. 角印・白文・プレートのみ
        let p_plate = HankoParams {
            text: "龍翔".to_string(),
            shape: HankoShape::Square,
            style: HankoStyle::Hakubun,
            font: FontChoice::ShipporiMincho,
            handle_style: HandleStyle::PlateOnly,
            taper_offset_mm: 0.0,
            output_mode: OutputMode::SinglePiece,
            ..Default::default()
        };
        let out_plate = generate_hanko(&p_plate, None).expect("plate failed");
        println!(
            "  [Square Hakubun Plate] tris={}, vol={:.1}, wt={}",
            out_plate.primary_quality.triangle_count,
            out_plate.primary_quality.signed_volume_mm3,
            out_plate.primary_quality.is_watertight
        );
        assert!(out_plate.primary_quality.is_watertight);

        // 4. 一体型マルチカラー色変更面（付け根 / 持ち手途中 / 凸部途中）＋ 3MF生成テスト
        for (label, mode, mm) in [
            ("AtReliefBase", crate::core::params::ColorSplitMode::AtReliefBase, 0.0),
            ("FromTop_5mm_InHandle", crate::core::params::ColorSplitMode::FromTopMm, 5.0),
            ("FromTop_1mm_InRelief", crate::core::params::ColorSplitMode::FromTopMm, 1.0),
        ] {
            let p_mc = HankoParams {
                text: "愛美".to_string(),
                color_split_mode: mode,
                color_split_mm: mm,
                ..Default::default()
            };
            let out_mc = generate_hanko(&p_mc, None).expect("multicolor failed");
            let lq = out_mc.color_lower_quality.as_ref().expect("lower missing");
            let uq = out_mc.color_upper_quality.as_ref().expect("upper missing");
            println!(
                "  [MultiColor {label} z={:.2}] lower_wt={} ({}), upper_wt={} ({})",
                out_mc.color_split_z, lq.is_watertight, lq.triangle_count, uq.is_watertight, uq.triangle_count
            );
            assert!(lq.is_watertight, "lower not watertight for {label}: {lq:?}");
            assert!(uq.is_watertight, "upper not watertight for {label}: {uq:?}");

            let bytes = crate::core::threemf::build_3mf_bytes(&[
                crate::core::ThreeMfPart {
                    name: "Handle",
                    mesh: out_mc.color_lower_mesh.as_ref().unwrap(),
                    color_rgb: p_mc.body_color_rgb,
                },
                crate::core::ThreeMfPart {
                    name: "StampTip",
                    mesh: out_mc.color_upper_mesh.as_ref().unwrap(),
                    color_rgb: p_mc.tip_color_rgb,
                },
            ]);
            // ZIPマジックバイト (PK\x03\x04) 確認
            assert_eq!(&bytes[..4], b"PK\x03\x04");
        }

        // 5. 全14種の絵文字・和柄アイコン単体＋漢字組み合わせの Watertight テスト
        for icon in ["🌸", "🗻", "⛩", "★", "☆", "♥", "♡", "🌙", "☀", "🐾", "🍀", "♪", "☺", "💎"] {
            let p_icon = HankoParams {
                text: icon.to_string(),
                shape: HankoShape::Square,
                ..Default::default()
            };
            let out_icon = generate_hanko(&p_icon, None).expect("icon hanko failed");
            assert!(
                out_icon.primary_quality.is_watertight,
                "Builtin icon {icon} not watertight: {:?}",
                out_icon.primary_quality
            );
        }
        for sample in ["美蝶蘭🌸", "愛美🗻", "龍翔⛩", "エミリ🐾", "彩花🍀", "星月🌙", "陽向☀"] {
            let p_icon = HankoParams {
                text: sample.to_string(),
                shape: HankoShape::Square,
                ..Default::default()
            };
            let out_icon = generate_hanko(&p_icon, None).expect("icon combo failed");
            assert_eq!(out_icon.primary_quality.boundary_edges, 0);
            assert!(out_icon.primary_quality.signed_volume_mm3 > 0.0);
        }
    }
}
