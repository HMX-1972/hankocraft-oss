// Created by Gemini Neon
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy)]
pub struct IconDef {
    pub ch: char,
    pub button_label: &'static str,
    pub tooltip: &'static str,
}

/// UIパレットに表示するおみやげハンコ向け絵文字・アイコン一覧
pub const ICON_PALETTE: &[IconDef] = &[
    IconDef { ch: '🌸', button_label: "桜", tooltip: "桜 (Sakura) を追加" },
    IconDef { ch: '🗻', button_label: "富士", tooltip: "富士山 (Mt. Fuji) を追加" },
    IconDef { ch: '⛩', button_label: "鳥居", tooltip: "鳥居 (Torii Gate) を追加" },
    IconDef { ch: '★', button_label: "★", tooltip: "塗りつぶし星 (Star) を追加" },
    IconDef { ch: '☆', button_label: "☆", tooltip: "枠線星 (Outline Star) を追加" },
    IconDef { ch: '♥', button_label: "♥", tooltip: "ハート (Heart) を追加" },
    IconDef { ch: '♡', button_label: "♡", tooltip: "ハート枠 (Outline Heart) を追加" },
    IconDef { ch: '🌙', button_label: "月", tooltip: "三日月 (Crescent Moon) を追加" },
    IconDef { ch: '☀', button_label: "太陽", tooltip: "太陽 (Sun) を追加" },
    IconDef { ch: '🐾', button_label: "肉球", tooltip: "肉球 (Paw) を追加" },
    IconDef { ch: '🍀', button_label: "四葉", tooltip: "四つ葉 (Clover) を追加" },
    IconDef { ch: '♪', button_label: "♪", tooltip: "音符 (Music Note) を追加" },
    IconDef { ch: '☺', button_label: "笑顔", tooltip: "スマイル (Smile) を追加" },
    IconDef { ch: '💎', button_label: "宝石", tooltip: "ダイヤ (Diamond) を追加" },
];

pub fn is_builtin_icon(ch: char) -> bool {
    matches!(
        ch,
        '🌸' | '✿'
            | '🗻'
            | '⛩'
            | '★'
            | '☆'
            | '♥'
            | '❤'
            | '♡'
            | '🌙'
            | '☀'
            | '🐾'
            | '🍀'
            | '♪'
            | '☺'
            | '😊'
            | '💎'
    )
}

/// 内蔵ベクターアイコンの輪郭群を返す（座標範囲は概ね [-100, 100]、外周CCW・穴CW）
/// `i_overlay` の `FillRule::NonZero` で綺麗に統合される
pub fn icon_contours(ch: char) -> Option<Vec<Vec<[f64; 2]>>> {
    let contours = match ch {
        '🌸' | '✿' => make_sakura(),
        '🗻' => make_mt_fuji(),
        '⛩' => make_torii(),
        '★' => vec![make_star(100.0, 42.0)],
        '☆' => vec![make_star(100.0, 42.0), rev(make_star(66.0, 26.0))],
        '♥' | '❤' => vec![make_heart(98.0)],
        '♡' => vec![make_heart(98.0), rev(make_heart(66.0))],
        '🌙' => vec![make_crescent_moon()],
        '☀' => make_sun(),
        '🐾' => make_paw(),
        '🍀' => make_clover(),
        '♪' => make_music_note(),
        '☺' | '😊' => make_smile(),
        '💎' => make_diamond(),
        _ => return None,
    };
    Some(contours)
}

fn rev(mut c: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    c.reverse();
    c
}

fn circle_ccw(cx: f64, cy: f64, rx: f64, ry: f64, segs: usize) -> Vec<[f64; 2]> {
    (0..segs)
        .map(|i| {
            let a = TAU * (i as f64) / (segs as f64);
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

fn rect_ccw(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<[f64; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn rotate_pt(p: [f64; 2], angle: f64) -> [f64; 2] {
    let (s, c) = angle.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn make_star(r_outer: f64, r_inner: f64) -> Vec<[f64; 2]> {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { r_outer } else { r_inner };
        let a = std::f64::consts::FRAC_PI_2 + TAU * (i as f64) / 10.0;
        pts.push([r * a.cos(), r * a.sin()]);
    }
    pts
}

fn make_heart(scale: f64) -> Vec<[f64; 2]> {
    let segs = 48;
    let s = scale / 17.5;
    (0..segs)
        .map(|i| {
            let t = TAU * (i as f64) / (segs as f64);
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            [x * s, (y + 2.2) * s]
        })
        .collect()
}

/// 桜（5枚の切れ込み入り花びら＋中央の花芯穴）
fn make_sakura() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    // 1枚の花びら（+Y方向向き、根元は中心でしっかり結合、先端に桜の切り込み）
    let base_petal: Vec<[f64; 2]> = vec![
        [-10.0, 0.0],
        [10.0, 0.0],
        [28.0, 34.0],
        [36.0, 64.0],
        [26.0, 88.0],
        [11.0, 98.0],
        [0.0, 78.0],
        [-11.0, 98.0],
        [-26.0, 88.0],
        [-36.0, 64.0],
        [-28.0, 34.0],
    ];
    for i in 0..5 {
        let ang = TAU * (i as f64) / 5.0;
        let petal: Vec<[f64; 2]> = base_petal.iter().map(|&p| rotate_pt(p, ang)).collect();
        contours.push(petal);
    }
    // 中央のつなぎ円＋花芯の丸穴（花びらと十分な余白を確保）
    contours.push(circle_ccw(0.0, 0.0, 30.0, 30.0, 24));
    contours.push(rev(circle_ccw(0.0, 0.0, 12.0, 12.0, 20)));
    contours
}

/// 富士山（裾野シルエット＋雪冠の切り抜き）
fn make_mt_fuji() -> Vec<Vec<[f64; 2]>> {
    let mountain = vec![
        [-100.0, -72.0],
        [100.0, -72.0],
        [68.0, -34.0],
        [44.0, 14.0],
        [24.0, 68.0],
        [8.0, 62.0],
        [-8.0, 62.0],
        [-24.0, 68.0],
        [-44.0, 14.0],
        [-68.0, -34.0],
    ];
    // 雪のジグザグ切り抜き（CW = 穴）
    let snow_cut = rev(vec![
        [-26.0, 26.0],
        [-14.0, 10.0],
        [0.0, 22.0],
        [14.0, 10.0],
        [26.0, 26.0],
        [17.0, 52.0],
        [6.0, 48.0],
        [-6.0, 48.0],
        [-17.0, 52.0],
    ]);
    vec![mountain, snow_cut]
}

/// 鳥居（笠木・反り＋貫＋2本の柱＋額束）
fn make_torii() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    // 笠木（最上部・両端が少し反り上がる）
    contours.push(vec![
        [-96.0, 72.0],
        [-68.0, 66.0],
        [68.0, 66.0],
        [96.0, 72.0],
        [100.0, 92.0],
        [64.0, 84.0],
        [-64.0, 84.0],
        [-100.0, 92.0],
    ]);
    // 貫（2段目の横木）
    contours.push(rect_ccw(-80.0, 24.0, 80.0, 42.0));
    // 左柱・右柱
    contours.push(rect_ccw(-56.0, -92.0, -36.0, 72.0));
    contours.push(rect_ccw(36.0, -92.0, 56.0, 72.0));
    // 中央の額束（がくづか）
    contours.push(rect_ccw(-10.0, 38.0, 10.0, 70.0));
    contours
}

/// 三日月（2円の正確な交点から外弧・内弧を生成）
fn make_crescent_moon() -> Vec<[f64; 2]> {
    let r_out = 92.0_f64;
    let r_in = 78.0_f64;
    let d = 38.0_f64; // 内円の中心Xオフセット（右寄り）
    // 2円の交点座標 (ix, ±iy)
    let ix = (r_out * r_out - r_in * r_in + d * d) / (2.0 * d);
    let iy = (r_out * r_out - ix * ix).max(0.0).sqrt();

    let a_top = iy.atan2(ix); // 第1象限 (~+56°)
    let a_bot = TAU - a_top; // 第4象限 (~+304°)
    let b_top = iy.atan2(ix - d); // 第1象限 (~+79°)
    let b_bot = TAU - b_top; // 第4象限 (~+281°)

    let segs = 32;
    let mut pts = Vec::with_capacity(segs * 2);
    // 外弧 (CCW: a_top -> 180°(左端) -> a_bot)
    for i in 0..segs {
        let a = a_top + (a_bot - a_top) * (i as f64) / (segs as f64);
        pts.push([r_out * a.cos(), r_out * a.sin()]);
    }
    // 内弧 (b_bot -> 180°(内円左端) -> b_top へ角度を減らして戻る)
    for i in 0..segs {
        let a = b_bot + (b_top - b_bot) * (i as f64) / (segs as f64);
        pts.push([d + r_in * a.cos(), r_in * a.sin()]);
    }
    pts
}

/// 太陽（中央の円＋8本の光線）
fn make_sun() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    contours.push(circle_ccw(0.0, 0.0, 46.0, 46.0, 32));
    let ray = vec![[-11.0, 58.0], [11.0, 58.0], [0.0, 98.0]];
    for i in 0..8 {
        let ang = TAU * (i as f64) / 8.0;
        contours.push(ray.iter().map(|&p| rotate_pt(p, ang)).collect());
    }
    contours
}

/// 猫・犬の肉球
fn make_paw() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    // メインの肉球パッド
    contours.push(vec![
        [-48.0, -48.0],
        [-22.0, -72.0],
        [0.0, -64.0],
        [22.0, -72.0],
        [48.0, -48.0],
        [54.0, -14.0],
        [30.0, 14.0],
        [0.0, 22.0],
        [-30.0, 14.0],
        [-54.0, -14.0],
    ]);
    // 4つの指パッド
    let toes = [
        (-64.0, 22.0, 19.0, 24.0, 0.30),
        (-24.0, 58.0, 19.0, 25.0, 0.12),
        (24.0, 58.0, 19.0, 25.0, -0.12),
        (64.0, 22.0, 19.0, 24.0, -0.30),
    ];
    for (cx, cy, rx, ry, rot) in toes {
        let pad: Vec<[f64; 2]> = circle_ccw(0.0, 0.0, rx, ry, 20)
            .into_iter()
            .map(|p| {
                let r = rotate_pt(p, rot);
                [r[0] + cx, r[1] + cy]
            })
            .collect();
        contours.push(pad);
    }
    contours
}

/// 四つ葉のクローバー
fn make_clover() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    let leaf = vec![
        [-10.0, 0.0],
        [10.0, 0.0],
        [30.0, 28.0],
        [38.0, 58.0],
        [26.0, 86.0],
        [9.0, 92.0],
        [0.0, 74.0],
        [-9.0, 92.0],
        [-26.0, 86.0],
        [-38.0, 58.0],
        [-30.0, 28.0],
    ];
    for i in 0..4 {
        let ang = std::f64::consts::FRAC_PI_4 + TAU * (i as f64) / 4.0;
        contours.push(leaf.iter().map(|&p| rotate_pt(p, ang)).collect());
    }
    contours.push(circle_ccw(0.0, 0.0, 18.0, 18.0, 20));
    // 茎 (CCW)
    contours.push(vec![
        [-2.0, -96.0],
        [14.0, -96.0],
        [7.0, 0.0],
        [-7.0, 0.0],
    ]);
    contours
}

/// 音符（♪）
fn make_music_note() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    // 音符の玉（楕円）
    let head: Vec<[f64; 2]> = circle_ccw(0.0, 0.0, 34.0, 24.0, 24)
        .into_iter()
        .map(|p| {
            let r = rotate_pt(p, 0.35);
            [r[0] - 24.0, r[1] - 58.0]
        })
        .collect();
    contours.push(head);
    // 縦棒
    contours.push(rect_ccw(-4.0, -54.0, 14.0, 92.0));
    // 旗 (CCW)
    contours.push(vec![
        [10.0, 68.0],
        [48.0, 48.0],
        [52.0, 18.0],
        [74.0, 6.0],
        [68.0, 54.0],
        [10.0, 92.0],
    ]);
    contours
}

/// スマイル（丸枠＋目＋笑顔の口）
fn make_smile() -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    // 外枠リング
    contours.push(circle_ccw(0.0, 0.0, 94.0, 94.0, 40));
    contours.push(rev(circle_ccw(0.0, 0.0, 76.0, 76.0, 36)));
    // 左目・右目
    contours.push(circle_ccw(-30.0, 22.0, 11.0, 13.0, 18));
    contours.push(circle_ccw(30.0, 22.0, 11.0, 13.0, 18));
    // 笑顔の口（太い円弧）
    let mut mouth = Vec::new();
    let segs = 16;
    let a0 = -0.82 * PI;
    let a1 = -0.18 * PI;
    for i in 0..=segs {
        let a = a0 + (a1 - a0) * (i as f64) / (segs as f64);
        mouth.push([50.0 * a.cos(), 4.0 + 50.0 * a.sin()]);
    }
    for i in (0..=segs).rev() {
        let a = a0 + (a1 - a0) * (i as f64) / (segs as f64);
        mouth.push([36.0 * a.cos(), 4.0 + 36.0 * a.sin()]);
    }
    contours.push(mouth);
    contours
}

/// 宝石（ダイヤモンド）
fn make_diamond() -> Vec<Vec<[f64; 2]>> {
    let outer = vec![
        [0.0, -88.0],
        [94.0, 22.0],
        [56.0, 76.0],
        [-56.0, 76.0],
        [-94.0, 22.0],
    ];
    // 内側ファセット風の切り抜き（中央の逆三角）
    let inner = rev(vec![[0.0, -48.0], [42.0, 18.0], [-42.0, 18.0]]);
    vec![outer, inner]
}
