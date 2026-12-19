// Created by Gemini Neon
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HankoShape {
    Circle,
    Square,
    Oval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HankoStyle {
    /// 朱文: 文字と枠が凸（一般的な認印）
    Shubun,
    /// 白文: 文字が凹・背景が凸（落款風）
    Hakubun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleStyle {
    /// 標準直柱（円柱・角柱・楕円柱）
    Standard,
    /// くびれ型スタンプグリップ（持ちやすくサポート不要）
    TaperedGrip,
    /// 印面プレートのみ（既存の持ち手に貼る用）
    PlateOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// 一体型（単色STL または 2色マルチマテリアル3MF）
    SinglePiece,
    /// 分割型（TPU印面パーツ + PLA持ち手パーツ、位置合わせD型ダボ付き）
    SplitTpuPla,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSplitMode {
    /// 印面の付け根（持ち手と印面凸部の境界 Z = H）
    AtReliefBase,
    /// 印面先端からの距離で指定（例: 上部 5mm を別フィラメント）
    FromTopMm,
    /// 底面からの高さ Z で指定
    FromBottomMm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontChoice {
    ShipporiMincho,
    YujiSyuku,
    ZenMaruGothic,
    Custom,
}

impl FontChoice {
    pub const BUILTIN: [FontChoice; 3] = [
        FontChoice::ShipporiMincho,
        FontChoice::YujiSyuku,
        FontChoice::ZenMaruGothic,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            FontChoice::ShipporiMincho => "しっぽり明朝 (Mincho Bold)",
            FontChoice::YujiSyuku => "佑字 粛 (Brush / Koin Style)",
            FontChoice::ZenMaruGothic => "丸ゴシック (Maru Gothic Bold)",
            FontChoice::Custom => "カスタムフォント (.ttf / .otf)",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HankoParams {
    pub text: String,
    pub font: FontChoice,
    /// カスタムフォントが差し替わったときの変更検知ID
    pub custom_font_id: u64,
    pub shape: HankoShape,
    /// 楕円印の横幅比率 (0.55 〜 0.90)
    pub oval_width_ratio: f64,
    /// 角印の角丸比率 (0.0 〜 0.30)
    pub square_corner_ratio: f64,
    pub style: HankoStyle,
    pub direction: TextDirection,
    /// 印面の直径または縦サイズ (mm)
    pub size_mm: f64,
    /// 枠線の太さ (mm) (0.0 で枠なし)
    pub border_width_mm: f64,
    /// 印面の彫り深さ / 凸の高さ (mm)
    pub relief_depth_mm: f64,
    /// 持ち手の形状
    pub handle_style: HandleStyle,
    /// 持ち手の高さ (mm)（PlateOnly時は無視）
    pub handle_height_mm: f64,
    /// 印面プレートの厚さ (mm)（PlateOnly / SplitTpuPla 時に使用）
    pub plate_thickness_mm: f64,
    /// 持ち手12時方向の上下目印（あたり）を付けるか
    pub show_atari: bool,
    /// 一体型 vs TPU/PLA分割型
    pub output_mode: OutputMode,
    /// 分割ダボの嵌合クリアランス (mm)
    pub dowel_clearance_mm: f64,
    /// 最小線幅補正（輪郭の太らせ量 mm、0.4mmノズル対策）
    pub stroke_bold_mm: f64,
    /// 根元テーパー（抜き勾配の広がり量 mm、0.0で垂直）
    pub taper_offset_mm: f64,
    /// 文字サイズ倍率 (0.5 〜 1.2)
    pub text_scale: f64,
    /// 絵文字・和柄アイコンのサイズ倍率 (0.4 〜 1.15)
    pub icon_scale: f64,
    /// 文字間隔の調整 (-0.2 〜 0.5)
    pub letter_spacing: f64,
    /// 3Dプリント用に左右反転（鏡文字）するか
    pub mirror_for_stamp: bool,
    /// 一体型での色・フィラメント切替モード
    pub color_split_mode: ColorSplitMode,
    /// 色・フィラメント切替の高さパラメータ (mm)
    /// FromTopMm のときは先端からの距離、FromBottomMm のときは底面からの高さ
    pub color_split_mm: f64,
    /// 持ち手側（下側）の表示・3MF出力カラー [R, G, B]
    pub body_color_rgb: [u8; 3],
    /// 印面側（上側）の表示・3MF出力カラー [R, G, B]
    pub tip_color_rgb: [u8; 3],
    /// 円・楕円の分割数
    pub circle_segments: usize,
}

impl HankoParams {
    /// 文字・カスタムフォントIDは維持したまま、形状・寸法・色設定をデフォルトに戻す
    pub fn reset_design_to_default(&mut self) {
        let text = self.text.clone();
        let font = self.font;
        let custom_font_id = self.custom_font_id;
        *self = Self::default();
        self.text = text;
        if font == FontChoice::Custom && custom_font_id > 0 {
            self.font = font;
            self.custom_font_id = custom_font_id;
        }
    }

    /// 一体型時のベース高さ H (mm) を返す
    pub fn effective_single_base_height(&self) -> f64 {
        if self.handle_style == HandleStyle::PlateOnly {
            self.plate_thickness_mm.max(1.5)
        } else {
            self.handle_height_mm.max(4.0)
        }
    }

    /// 現在の設定における色・フィラメント切替面の絶対Z高さ (mm) を返す
    pub fn resolved_color_split_z(&self) -> f64 {
        let h = self.effective_single_base_height();
        let d = self.relief_depth_mm.max(0.4);
        let total = h + d;
        match self.color_split_mode {
            ColorSplitMode::AtReliefBase => h,
            ColorSplitMode::FromTopMm => (total - self.color_split_mm).clamp(0.5, total - 0.2),
            ColorSplitMode::FromBottomMm => self.color_split_mm.clamp(0.5, total - 0.2),
        }
    }
}

impl Default for HankoParams {
    fn default() -> Self {
        Self {
            text: "愛美".to_string(),
            font: FontChoice::ShipporiMincho,
            custom_font_id: 0,
            shape: HankoShape::Circle,
            oval_width_ratio: 0.72,
            square_corner_ratio: 0.08,
            style: HankoStyle::Shubun,
            direction: TextDirection::Vertical,
            size_mm: 18.0,
            border_width_mm: 1.2,
            relief_depth_mm: 2.0,
            handle_style: HandleStyle::TaperedGrip,
            handle_height_mm: 36.0,
            plate_thickness_mm: 3.5,
            show_atari: true,
            output_mode: OutputMode::SinglePiece,
            dowel_clearance_mm: 0.2,
            stroke_bold_mm: 0.0,
            taper_offset_mm: 0.12,
            text_scale: 0.92,
            icon_scale: 0.85,
            letter_spacing: 0.05,
            mirror_for_stamp: true,
            color_split_mode: ColorSplitMode::AtReliefBase,
            color_split_mm: 5.0,
            body_color_rgb: [205, 186, 158],
            tip_color_rgb: [225, 72, 68],
            circle_segments: 72,
        }
    }
}
