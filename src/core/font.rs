// Created by Gemini Neon
use crate::core::icons::{icon_contours, is_builtin_icon};
use crate::core::params::{FontChoice, HankoParams, HankoShape, TextDirection};
use ttf_parser::{Face, OutlineBuilder};

pub const FONT_SHIPPORI_MINCHO: &[u8] =
    include_bytes!("../../assets/fonts/ShipporiMincho-Bold.ttf");
pub const FONT_YUJI_SYUKU: &[u8] = include_bytes!("../../assets/fonts/YujiSyuku-Regular.ttf");
pub const FONT_ZEN_MARU_GOTHIC: &[u8] =
    include_bytes!("../../assets/fonts/ZenMaruGothic-Bold.ttf");

pub fn font_bytes<'a>(choice: FontChoice, custom_font: Option<&'a [u8]>) -> &'a [u8] {
    match choice {
        FontChoice::ShipporiMincho => FONT_SHIPPORI_MINCHO,
        FontChoice::YujiSyuku => FONT_YUJI_SYUKU,
        FontChoice::ZenMaruGothic => FONT_ZEN_MARU_GOTHIC,
        FontChoice::Custom => custom_font.unwrap_or(FONT_SHIPPORI_MINCHO),
    }
}

struct ContourBuilder {
    contours: Vec<Vec<[f64; 2]>>,
    current: Vec<[f64; 2]>,
    last: [f64; 2],
    curve_steps: usize,
}

impl ContourBuilder {
    fn new(curve_steps: usize) -> Self {
        Self {
            contours: Vec::new(),
            current: Vec::new(),
            last: [0.0, 0.0],
            curve_steps,
        }
    }

    fn push_point(&mut self, p: [f64; 2]) {
        if let Some(&prev) = self.current.last() {
            let dx = p[0] - prev[0];
            let dy = p[1] - prev[1];
            if dx * dx + dy * dy < 1e-9 {
                return;
            }
        }
        self.current.push(p);
        self.last = p;
    }

    fn finish_current(&mut self) {
        if self.current.len() >= 3 {
            // 始点と終点が重複していれば除去
            if let (Some(&first), Some(&last)) = (self.current.first(), self.current.last()) {
                let dx = first[0] - last[0];
                let dy = first[1] - last[1];
                if dx * dx + dy * dy < 1e-9 {
                    self.current.pop();
                }
            }
            if self.current.len() >= 3 {
                self.contours.push(std::mem::take(&mut self.current));
            } else {
                self.current.clear();
            }
        } else {
            self.current.clear();
        }
    }
}

impl OutlineBuilder for ContourBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish_current();
        self.push_point([x as f64, y as f64]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push_point([x as f64, y as f64]);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = self.last;
        let p1 = [x1 as f64, y1 as f64];
        let p2 = [x as f64, y as f64];
        for i in 1..=self.curve_steps {
            let t = i as f64 / self.curve_steps as f64;
            let mt = 1.0 - t;
            let px = mt * mt * p0[0] + 2.0 * mt * t * p1[0] + t * t * p2[0];
            let py = mt * mt * p0[1] + 2.0 * mt * t * p1[1] + t * t * p2[1];
            self.push_point([px, py]);
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = self.last;
        let p1 = [x1 as f64, y1 as f64];
        let p2 = [x2 as f64, y2 as f64];
        let p3 = [x as f64, y as f64];
        for i in 1..=self.curve_steps {
            let t = i as f64 / self.curve_steps as f64;
            let mt = 1.0 - t;
            let mt2 = mt * mt;
            let t2 = t * t;
            let px = mt2 * mt * p0[0]
                + 3.0 * mt2 * t * p1[0]
                + 3.0 * mt * t2 * p2[0]
                + t2 * t * p3[0];
            let py = mt2 * mt * p0[1]
                + 3.0 * mt2 * t * p1[1]
                + 3.0 * mt * t2 * p2[1]
                + t2 * t * p3[1];
            self.push_point([px, py]);
        }
    }

    fn close(&mut self) {
        self.finish_current();
    }
}

struct GlyphData {
    contours: Vec<Vec<[f64; 2]>>,
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    is_space: bool,
}

fn extract_glyph(face: &Face, ch: char, vertical: bool) -> Option<GlyphData> {
    if ch.is_whitespace() {
        return Some(GlyphData {
            contours: Vec::new(),
            min_x: 0.0,
            max_x: 0.0,
            min_y: 0.0,
            max_y: 0.0,
            is_space: true,
        });
    }

    // 内蔵ベクター絵文字・和柄アイコンに該当する場合は優先して使用
    if let Some(contours) = icon_contours(ch) {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for c in &contours {
            for &[x, y] in c {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
        return Some(GlyphData {
            contours,
            min_x,
            max_x,
            min_y,
            max_y,
            is_space: false,
        });
    }

    let glyph_id = face.glyph_index(ch)?;
    let mut builder = ContourBuilder::new(8);
    face.outline_glyph(glyph_id, &mut builder)?;
    builder.finish_current();

    if builder.contours.is_empty() {
        return None;
    }

    // 縦書き時の長音記号「ー」やハイフンは90度回転して縦棒にする
    if vertical && matches!(ch, 'ー' | '－' | '-' | '─' | '―' | '〜' | '~') {
        for contour in &mut builder.contours {
            for p in contour {
                let x = p[0];
                let y = p[1];
                *p = [-y, x];
            }
        }
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for c in &builder.contours {
        for &[x, y] in c {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }

    Some(GlyphData {
        contours: builder.contours,
        min_x,
        max_x,
        min_y,
        max_y,
        is_space: false,
    })
}

/// パラメータに従ってテキストをレイアウトし、印面中心(0,0)基準のmm座標の輪郭群を返す
pub fn layout_text_contours(
    params: &HankoParams,
    custom_font: Option<&[u8]>,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let bytes = font_bytes(params.font, custom_font);
    let face = Face::parse(bytes, 0).map_err(|e| format!("フォント解析エラー: {e}"))?;
    let units_per_em = face.units_per_em() as f64;

    let chars: Vec<char> = params
        .text
        .chars()
        .filter(|c| !c.is_control())
        .collect();

    if chars.is_empty() {
        return Ok(Vec::new());
    }

    let is_vertical = params.direction == TextDirection::Vertical;

    // 縦書きで4文字以上の場合は日本式の2列配置（右列→左列）にする
    let columns: Vec<Vec<char>> = if is_vertical && chars.len() >= 4 {
        let mid = (chars.len() + 1) / 2;
        vec![chars[..mid].to_vec(), chars[mid..].to_vec()]
    } else {
        vec![chars]
    };

    // 内接可能エリアの縦横サイズ（mm）
    let border = params.border_width_mm.max(0.0);
    let height_mm = params.size_mm;
    let width_mm = match params.shape {
        HankoShape::Oval => params.size_mm * params.oval_width_ratio.clamp(0.55, 0.95),
        _ => params.size_mm,
    };

    let inner_h = (height_mm - border * 2.0 - 1.2).max(2.0);
    let inner_w = (width_mm - border * 2.0 - 1.2).max(2.0);

    let (usable_w, usable_h) = match params.shape {
        HankoShape::Circle => (inner_w * 0.86, inner_h * 0.86),
        HankoShape::Oval => (inner_w * 0.84, inner_h * 0.86),
        HankoShape::Square => (inner_w * 0.90, inner_h * 0.90),
    };

    let num_cols = columns.len();
    let max_in_col = columns.iter().map(|c| c.len()).max().unwrap_or(1);

    let spacing_ratio = params.letter_spacing.clamp(-0.2, 0.5);

    // 1文字あたりのセルサイズ（mm）を決定
    let cell_mm = if is_vertical {
        let by_height =
            usable_h / (max_in_col as f64 + (max_in_col.saturating_sub(1) as f64) * spacing_ratio);
        let by_width = if num_cols == 1 {
            usable_w * 0.86
        } else {
            usable_w / (num_cols as f64 * 1.06)
        };
        by_height.min(by_width) * params.text_scale.clamp(0.4, 1.3)
    } else {
        let by_width =
            usable_w / (max_in_col as f64 + (max_in_col.saturating_sub(1) as f64) * spacing_ratio);
        let by_height = usable_h * 0.80;
        by_width.min(by_height) * params.text_scale.clamp(0.4, 1.3)
    };

    let mut all_contours: Vec<Vec<[f64; 2]>> = Vec::new();
    let base_scale = cell_mm / units_per_em;

    if is_vertical {
        let col_pitch = cell_mm * 1.08;
        let row_pitch = cell_mm * (1.0 + spacing_ratio);

        for (col_idx, col_chars) in columns.iter().enumerate() {
            // 右列が先（col_idx = 0 が右、col_idx = 1 が左）
            let col_x = if num_cols == 1 {
                0.0
            } else {
                let offset = (num_cols as f64 - 1.0) * 0.5 - col_idx as f64;
                offset * col_pitch
            };

            let n = col_chars.len();
            let total_h = (n as f64 - 1.0) * row_pitch;

            for (row_idx, &ch) in col_chars.iter().enumerate() {
                let row_y = total_h * 0.5 - row_idx as f64 * row_pitch;
                if let Some(glyph) = extract_glyph(&face, ch, true) {
                    if glyph.is_space {
                        continue;
                    }
                    // グリフ自身のバウンディングボックス中心をセル中心に合わせる
                    let gw = (glyph.max_x - glyph.min_x).max(1.0);
                    let gh = (glyph.max_y - glyph.min_y).max(1.0);
                    let cx = (glyph.min_x + glyph.max_x) * 0.5;
                    let cy = (glyph.min_y + glyph.max_y) * 0.5;

                    // セルからはみ出さないようにフィット（アイコンは icon_scale を適用）
                    let fit_scale = if is_builtin_icon(ch) {
                        (cell_mm * 0.90 * params.icon_scale.clamp(0.35, 1.2)) / gw.max(gh)
                    } else {
                        base_scale.min((cell_mm * 0.96) / gw.max(gh))
                    };

                    for contour in glyph.contours {
                        let mapped: Vec<[f64; 2]> = contour
                            .into_iter()
                            .map(|[x, y]| [col_x + (x - cx) * fit_scale, row_y + (y - cy) * fit_scale])
                            .collect();
                        all_contours.push(mapped);
                    }
                }
            }
        }
    } else {
        // 横書き（左→右）
        let row_chars = &columns[0];
        let n = row_chars.len();
        let col_pitch = cell_mm * (1.0 + spacing_ratio);
        let total_w = (n as f64 - 1.0) * col_pitch;

        for (idx, &ch) in row_chars.iter().enumerate() {
            let cell_x = -total_w * 0.5 + idx as f64 * col_pitch;
            if let Some(glyph) = extract_glyph(&face, ch, false) {
                if glyph.is_space {
                    continue;
                }
                let gw = (glyph.max_x - glyph.min_x).max(1.0);
                let gh = (glyph.max_y - glyph.min_y).max(1.0);
                let cx = (glyph.min_x + glyph.max_x) * 0.5;
                let cy = (glyph.min_y + glyph.max_y) * 0.5;
                let fit_scale = if is_builtin_icon(ch) {
                    (cell_mm * 0.90 * params.icon_scale.clamp(0.35, 1.2)) / gw.max(gh)
                } else {
                    base_scale.min((cell_mm * 0.96) / gw.max(gh))
                };

                for contour in glyph.contours {
                    let mapped: Vec<[f64; 2]> = contour
                        .into_iter()
                        .map(|[x, y]| [cell_x + (x - cx) * fit_scale, (y - cy) * fit_scale])
                        .collect();
                    all_contours.push(mapped);
                }
            }
        }
    }

    Ok(all_contours)
}
