// Created by Gemini Neon
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use crate::core::font::FONT_ZEN_MARU_GOTHIC;
use crate::core::{
    generate_hanko, is_builtin_icon, save_3mf, save_souvenir_card_svg, suggest_names, AtejiTheme,
    ColorSplitMode, FontChoice, HandleStyle, HankoOutput, HankoParams, HankoShape, HankoStyle,
    KanjiSlot, NameSuggestions, OutputMode, TextDirection, ThreeMfPart, ICON_PALETTE,
};
use crate::ui::app_icon::build_hanko_app_icon;
use crate::ui::i18n::UiLang;
use crate::ui::licenses::show_licenses_window;
use crate::ui::preview::{
    draw_2d_stamp_preview, draw_3d_hanko_preview, Camera3D, SplitViewMode,
};
use eframe::egui;
use std::path::Path;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HankoCraft — Japanese Souvenir Hanko 3D Generator")
            .with_icon(std::sync::Arc::new(build_hanko_app_icon()))
            .with_inner_size([1260.0, 840.0])
            .with_min_inner_size([920.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "HankoCraft",
        options,
        Box::new(|cc| {
            setup_japanese_fonts(&cc.egui_ctx);
            Ok(Box::new(HankoApp::new()))
        }),
    )
}

fn setup_japanese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "zen_maru_jp".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(FONT_ZEN_MARU_GOTHIC)),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "zen_maru_jp".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("zen_maru_jp".to_owned());
    ctx.set_fonts(fonts);
}

struct HankoApp {
    ui_lang: UiLang,
    params: HankoParams,
    last_params: Option<HankoParams>,
    custom_font_bytes: Option<Vec<u8>>,
    custom_font_name: Option<String>,
    output: Option<HankoOutput>,
    last_error: Option<String>,
    status_message: Option<String>,
    camera: Camera3D,
    split_view_mode: SplitViewMode,
    // Phase 3: アルファベット入力＆オフライン当て字提案
    name_input: String,
    last_name_query: String,
    ateji_theme: AtejiTheme,
    last_ateji_theme: AtejiTheme,
    suggestions: Option<NameSuggestions>,
    active_kanji_slots: Vec<KanjiSlot>,
    // ライセンス表示
    show_licenses: bool,
}

impl HankoApp {
    fn new() -> Self {
        let mut app = Self {
            ui_lang: UiLang::Ja,
            params: HankoParams::default(),
            last_params: None,
            custom_font_bytes: None,
            custom_font_name: None,
            output: None,
            last_error: None,
            status_message: None,
            camera: Camera3D::default(),
            split_view_mode: SplitViewMode::Exploded,
            name_input: "Emily".to_string(),
            last_name_query: String::new(),
            ateji_theme: AtejiTheme::Popular,
            last_ateji_theme: AtejiTheme::Popular,
            suggestions: None,
            active_kanji_slots: Vec::new(),
            show_licenses: false,
        };
        app.refresh_suggestions_if_needed(true);
        app.regenerate_if_needed();
        app
    }

    fn refresh_suggestions_if_needed(&mut self, apply_first: bool) {
        if self.name_input == self.last_name_query && self.ateji_theme == self.last_ateji_theme {
            return;
        }
        self.last_name_query = self.name_input.clone();
        self.last_ateji_theme = self.ateji_theme;
        self.suggestions = suggest_names(&self.name_input, self.ateji_theme);
        if apply_first {
            if let Some(ref sug) = self.suggestions {
                if let Some(first) = sug.kanji_candidates.first() {
                    self.active_kanji_slots = first.slots.clone();
                    self.apply_active_slots_to_text();
                }
            }
        }
    }

    fn apply_active_slots_to_text(&mut self) {
        let mut combined: String = self.active_kanji_slots.iter().map(|s| s.kanji).collect();
        let trailing_icons: String = self
            .params
            .text
            .chars()
            .rev()
            .take_while(|&c| is_builtin_icon(c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if !combined.is_empty() {
            combined.push_str(&trailing_icons);
            self.params.text = combined;
        }
    }

    fn load_custom_font_from_path(&mut self, path: &Path) {
        match std::fs::read(path) {
            Ok(bytes) => {
                if ttf_parser::Face::parse(&bytes, 0).is_ok() {
                    let name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("custom.ttf")
                        .to_string();
                    self.custom_font_bytes = Some(bytes);
                    self.custom_font_name = Some(name.clone());
                    self.params.font = FontChoice::Custom;
                    self.params.custom_font_id = self.params.custom_font_id.wrapping_add(1);
                    self.status_message = Some(format!(
                        "{}: {name}",
                        self.ui_lang.t("カスタムフォント読込", "Loaded custom font")
                    ));
                } else {
                    self.status_message = Some(
                        self.ui_lang
                            .t(
                                "フォント解析エラー: 有効な .ttf / .otf ではありません",
                                "Invalid font file (.ttf / .otf required)",
                            )
                            .to_string(),
                    );
                }
            }
            Err(e) => {
                self.status_message = Some(format!("Font Error: {e}"));
            }
        }
    }

    fn regenerate_if_needed(&mut self) {
        if self.last_params.as_ref() == Some(&self.params) {
            return;
        }
        match generate_hanko(&self.params, self.custom_font_bytes.as_deref()) {
            Ok(out) => {
                self.output = Some(out);
                self.last_error = None;
                self.camera.invalidate();
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
        self.last_params = Some(self.params.clone());
    }

    fn safe_base_filename(&self) -> String {
        let safe: String = self
            .params
            .text
            .chars()
            .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
            .collect();
        if safe.is_empty() {
            "hanko".to_string()
        } else {
            safe
        }
    }

    fn export_souvenir_card(&mut self) {
        let Some(ref out) = self.output else {
            return;
        };
        let base = self.safe_base_filename();
        let default_file = format!("{base}_card.svg");
        let kata = self
            .suggestions
            .as_ref()
            .map(|s| s.katakana.as_str())
            .unwrap_or("");

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_file)
            .add_filter("Souvenir Card Vector (SVG)", &["svg"])
            .save_file()
        {
            match save_souvenir_card_svg(
                &path,
                out,
                self.params.size_mm,
                &self.name_input,
                kata,
                &self.params.text,
                &self.active_kanji_slots,
            ) {
                Ok(()) => {
                    self.status_message = Some(format!(
                        "{}: {}",
                        self.ui_lang.t("おみやげカードを保存しました", "Saved souvenir card"),
                        path.display()
                    ));
                }
                Err(e) => {
                    self.status_message = Some(format!("SVG Error: {e}"));
                }
            }
        }
    }

    fn export_3mf(&mut self) {
        let Some(ref out) = self.output else {
            return;
        };
        let base = self.safe_base_filename();
        let default_file = format!("{base}_multicolor.3mf");

        let parts: Vec<ThreeMfPart<'_>> = match self.params.output_mode {
            OutputMode::SinglePiece => {
                let (Some(lower), Some(upper)) = (&out.color_lower_mesh, &out.color_upper_mesh)
                else {
                    return;
                };
                vec![
                    ThreeMfPart {
                        name: "Handle_Body",
                        mesh: lower,
                        color_rgb: self.params.body_color_rgb,
                    },
                    ThreeMfPart {
                        name: "Stamp_Tip",
                        mesh: upper,
                        color_rgb: self.params.tip_color_rgb,
                    },
                ]
            }
            OutputMode::SplitTpuPla => {
                let mut v = vec![ThreeMfPart {
                    name: "Stamp_Face_TPU",
                    mesh: &out.primary_mesh,
                    color_rgb: self.params.tip_color_rgb,
                }];
                if let Some(ref handle) = out.handle_mesh {
                    v.push(ThreeMfPart {
                        name: "Handle_PLA",
                        mesh: handle,
                        color_rgb: self.params.body_color_rgb,
                    });
                }
                v
            }
        };

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_file)
            .add_filter("3MF Multi-Color / Multi-Material", &["3mf"])
            .save_file()
        {
            match save_3mf(&path, &parts) {
                Ok(()) => {
                    self.status_message = Some(format!(
                        "{}: {}",
                        self.ui_lang.t("3MFを保存しました", "Saved 3MF"),
                        path.display()
                    ));
                }
                Err(e) => {
                    self.status_message = Some(format!("3MF Error: {e}"));
                }
            }
        }
    }

    fn export_stl(&mut self) {
        let Some(ref out) = self.output else {
            return;
        };
        let base = self.safe_base_filename();

        match self.params.output_mode {
            OutputMode::SinglePiece => {
                let default_file = format!("{base}_hanko.stl");
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&default_file)
                    .add_filter("STL 3D Model", &["stl"])
                    .save_file()
                {
                    match out.primary_mesh.save_binary_stl(&path) {
                        Ok(()) => {
                            self.status_message = Some(format!(
                                "{}: {}",
                                self.ui_lang.t("STLを保存しました", "Saved STL"),
                                path.display()
                            ));
                        }
                        Err(e) => {
                            self.status_message = Some(format!("STL Error: {e}"));
                        }
                    }
                }
            }
            OutputMode::SplitTpuPla => {
                if let Some(dir) = rfd::FileDialog::new()
                    .set_title(self.ui_lang.t(
                        "分割STLの保存先フォルダを選択",
                        "Select folder for split STL files",
                    ))
                    .pick_folder()
                {
                    let face_path = dir.join(format!("{base}_face_TPU.stl"));
                    let handle_path = dir.join(format!("{base}_handle_PLA.stl"));
                    let res1 = out.primary_mesh.save_binary_stl(&face_path);
                    let res2 = out
                        .handle_mesh
                        .as_ref()
                        .map(|m| m.save_binary_stl(&handle_path))
                        .unwrap_or(Ok(()));
                    match (res1, res2) {
                        (Ok(()), Ok(())) => {
                            self.status_message = Some(format!(
                                "{}:\n• {}\n• {}",
                                self.ui_lang.t("2ファイル保存完了", "Saved 2 STL files"),
                                face_path.file_name().unwrap_or_default().to_string_lossy(),
                                handle_path.file_name().unwrap_or_default().to_string_lossy()
                            ));
                        }
                        (Err(e), _) | (_, Err(e)) => {
                            self.status_message = Some(format!("STL Error: {e}"));
                        }
                    }
                }
            }
        }
    }
}

impl eframe::App for HankoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // .ttf / .otf のドラッグ＆ドロップ読込
        let dropped: Vec<_> = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
                        self.load_custom_font_from_path(&path);
                    }
                }
            }
        }

        self.refresh_suggestions_if_needed(false);
        self.regenerate_if_needed();

        let lang = self.ui_lang;

        egui::SidePanel::left("controls_panel")
            .resizable(true)
            .default_width(400.0)
            .min_width(340.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // ヘッダー：言語切替＋デフォルト復元
                    ui.horizontal(|ui| {
                        ui.heading("HankoCraft");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(lang.t("↺ リセット", "↺ Reset"))
                                .on_hover_text(lang.t(
                                    "文字以外のすべての形状・寸法・色設定を初期値に戻します",
                                    "Reset all design, size, and color settings to default",
                                ))
                                .clicked()
                            {
                                self.params.reset_design_to_default();
                                self.camera.reset_view();
                                self.status_message = Some(
                                    lang.t(
                                        "各設定値をデフォルトに戻しました",
                                        "Reset settings to default",
                                    )
                                    .to_string(),
                                );
                            }
                            if ui
                                .small_button(lang.t("ⓘ ライセンス", "ⓘ Licenses"))
                                .on_hover_text(lang.t(
                                    "同梱フォント(SIL OFL 1.1)およびOSSライセンス表記を表示",
                                    "Show embedded font (SIL OFL 1.1) & OSS licenses",
                                ))
                                .clicked()
                            {
                                self.show_licenses = true;
                            }
                            ui.selectable_value(&mut self.ui_lang, UiLang::En, "EN");
                            ui.selectable_value(&mut self.ui_lang, UiLang::Ja, "日本語");
                        });
                    });
                    ui.small(lang.t(
                        "日本語おみやげハンコ 3D STL / 3MFジェネレーター",
                        "Japanese Souvenir Hanko 3D STL / 3MF Generator",
                    ));
                    ui.separator();

                    // 1. 名前入力（アルファベット / ローマ字）
                    ui.strong(lang.t(
                        "1. 名前を入力 (アルファベット / ローマ字)",
                        "1. Enter Name (Alphabet / Romaji)",
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.name_input)
                            .hint_text("Alex, Emily, Michael, Sophia, Sato...")
                            .desired_width(f32::INFINITY),
                    );

                    ui.horizontal(|ui| {
                        ui.small(lang.t("お試し:", "Try:"));
                        for sample in ["Emily", "Alex", "Michael", "Sophia", "Liam", "Sean"] {
                            if ui.small_button(sample).clicked() {
                                self.name_input = sample.to_string();
                                self.refresh_suggestions_if_needed(true);
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.small(lang.t("当て字テーマ:", "Kanji Theme:"));
                        egui::ComboBox::from_id_salt("ateji_theme_combo")
                            .selected_text(self.ateji_theme.label())
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                for th in AtejiTheme::ALL {
                                    ui.selectable_value(&mut self.ateji_theme, th, th.label());
                                }
                            });
                    });

                    if let Some(sug) = self.suggestions.clone() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.small(lang.t("かな:", "Kana:"));
                            if ui
                                .button(format!(
                                    "{}: {}",
                                    lang.t("カタカナ", "Katakana"),
                                    sug.katakana
                                ))
                                .clicked()
                            {
                                self.params.text = sug.katakana.clone();
                                self.active_kanji_slots.clear();
                            }
                            if ui
                                .button(format!(
                                    "{}: {}",
                                    lang.t("ひらがな", "Hiragana"),
                                    sug.hiragana
                                ))
                                .clicked()
                            {
                                self.params.text = sug.hiragana.clone();
                                self.active_kanji_slots.clear();
                            }
                        });

                        ui.add_space(4.0);
                        ui.small(lang.t(
                            "漢字（当て字）候補 — クリックではんこに反映:",
                            "Kanji Suggestions — Click to apply:",
                        ));
                        for (idx, cand) in sug.kanji_candidates.iter().enumerate() {
                            let cand_text = cand.text();
                            let base_no_icons: String = self
                                .params
                                .text
                                .chars()
                                .filter(|&c| !is_builtin_icon(c))
                                .collect();
                            let is_selected = base_no_icons == cand_text;
                            let frame = egui::Frame::group(ui.style()).fill(if is_selected {
                                egui::Color32::from_rgb(245, 232, 232)
                            } else {
                                ui.visuals().faint_bg_color
                            });
                            frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(&cand_text)
                                                    .size(18.0)
                                                    .strong(),
                                            )
                                            .selected(is_selected),
                                        )
                                        .clicked()
                                    {
                                        self.active_kanji_slots = cand.slots.clone();
                                        self.apply_active_slots_to_text();
                                    }
                                    ui.vertical(|ui| {
                                        ui.small(format!("#{} {}", idx + 1, cand.label));
                                        ui.small(cand.meaning_summary_en());
                                    });
                                });
                            });
                        }

                        // 1文字差し替えバー
                        if !self.active_kanji_slots.is_empty() {
                            ui.add_space(4.0);
                            ui.small(lang.t(
                                "1文字ずつ別の漢字へ変更:",
                                "Customize each Kanji:",
                            ));
                            let mut changed_slot = false;
                            ui.horizontal_wrapped(|ui| {
                                for (s_idx, slot) in
                                    self.active_kanji_slots.iter_mut().enumerate()
                                {
                                    egui::ComboBox::from_id_salt(("kanji_slot", s_idx))
                                        .selected_text(format!("{} ({})", slot.kanji, slot.reading))
                                        .width(92.0)
                                        .show_ui(ui, |ui| {
                                            for opt in slot.alternatives {
                                                let lbl = format!(
                                                    "{} — {} ({})",
                                                    opt.kanji, opt.meaning_en, opt.meaning_ja
                                                );
                                                if ui
                                                    .selectable_label(slot.kanji == opt.kanji, lbl)
                                                    .clicked()
                                                {
                                                    slot.kanji = opt.kanji;
                                                    slot.meaning_en = opt.meaning_en;
                                                    slot.meaning_ja = opt.meaning_ja;
                                                    changed_slot = true;
                                                }
                                            }
                                        });
                                }
                            });
                            if changed_slot {
                                self.apply_active_slots_to_text();
                            }
                        }
                    }

                    ui.add_space(6.0);
                    ui.separator();

                    // 直接編集欄 ＋ 絵文字・和柄アイコン追加パレット
                    ui.label(lang.t(
                        "刻む文字（直接編集も可）:",
                        "Stamp Text (Editable):",
                    ));
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.params.text)
                                .font(egui::TextStyle::Heading)
                                .desired_width(f32::INFINITY),
                        )
                        .changed()
                    {
                        let base_no_icons: String = self
                            .params
                            .text
                            .chars()
                            .filter(|&c| !is_builtin_icon(c))
                            .collect();
                        let slot_text: String =
                            self.active_kanji_slots.iter().map(|s| s.kanji).collect();
                        if base_no_icons != slot_text {
                            self.active_kanji_slots.clear();
                        }
                    }

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.small(lang.t(
                            "絵文字・和柄アイコンを追加:",
                            "Add Icon / Symbol:",
                        ));
                        if self.params.text.chars().any(is_builtin_icon) {
                            if ui
                                .small_button(lang.t("× アイコンを外す", "× Remove Icons"))
                                .clicked()
                            {
                                self.params.text = self
                                    .params
                                    .text
                                    .chars()
                                    .filter(|&c| !is_builtin_icon(c))
                                    .collect();
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for icon in ICON_PALETTE {
                            if ui
                                .small_button(icon.button_label)
                                .on_hover_text(icon.tooltip)
                                .clicked()
                            {
                                self.params.text.push(icon.ch);
                            }
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut self.params.icon_scale, 0.40..=1.15)
                            .text(lang.t("絵文字サイズ倍率", "Icon Scale"))
                            .step_by(0.05),
                    );

                    ui.add_space(6.0);
                    ui.separator();

                    // 2. 書体選択＋カスタムフォント
                    ui.label(lang.t("書体:", "Font:"));
                    let selected_font_label = if self.params.font == FontChoice::Custom {
                        self.custom_font_name
                            .as_deref()
                            .unwrap_or("Custom Font")
                            .to_string()
                    } else {
                        self.params.font.label().to_string()
                    };
                    egui::ComboBox::from_id_salt("font_combo")
                        .selected_text(selected_font_label)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for choice in FontChoice::BUILTIN {
                                ui.selectable_value(&mut self.params.font, choice, choice.label());
                            }
                            if let Some(ref name) = self.custom_font_name {
                                ui.selectable_value(
                                    &mut self.params.font,
                                    FontChoice::Custom,
                                    format!("Custom: {name}"),
                                );
                            }
                        });
                    ui.horizontal(|ui| {
                        if ui
                            .small_button(lang.t(
                                "カスタムフォント読込 (.ttf / .otf)",
                                "Load Custom Font (.ttf / .otf)",
                            ))
                            .clicked()
                        {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Font File", &["ttf", "otf"])
                                .pick_file()
                            {
                                self.load_custom_font_from_path(&path);
                            }
                        }
                        ui.small(lang.t(
                            "※D&Dも可・商用時は各フォント規約を確認",
                            "(D&D OK; check font license for commercial use)",
                        ));
                    });

                    ui.add_space(6.0);
                    ui.separator();

                    // 3. 形状・彫り・方向
                    ui.horizontal(|ui| {
                        ui.label(lang.t("形状:", "Shape:"));
                        ui.selectable_value(
                            &mut self.params.shape,
                            HankoShape::Circle,
                            lang.t("丸印", "Circle"),
                        );
                        ui.selectable_value(
                            &mut self.params.shape,
                            HankoShape::Oval,
                            lang.t("楕円印", "Oval"),
                        );
                        ui.selectable_value(
                            &mut self.params.shape,
                            HankoShape::Square,
                            lang.t("角印", "Square"),
                        );
                    });

                    if self.params.shape == HankoShape::Oval {
                        ui.add(
                            egui::Slider::new(&mut self.params.oval_width_ratio, 0.55..=0.90)
                                .text(lang.t("楕円の横幅比", "Oval Width Ratio"))
                                .step_by(0.02),
                        );
                    } else if self.params.shape == HankoShape::Square {
                        ui.add(
                            egui::Slider::new(&mut self.params.square_corner_ratio, 0.0..=0.30)
                                .text(lang.t("角丸の大きさ", "Corner Radius"))
                                .step_by(0.02),
                        );
                    }

                    ui.horizontal(|ui| {
                        ui.label(lang.t("彫り:", "Style:"));
                        ui.selectable_value(
                            &mut self.params.style,
                            HankoStyle::Shubun,
                            lang.t("朱文 (文字凸)", "Raised Text"),
                        );
                        ui.selectable_value(
                            &mut self.params.style,
                            HankoStyle::Hakubun,
                            lang.t("白文 (文字凹)", "Carved (Rakkan)"),
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label(lang.t("方向:", "Direction:"));
                        ui.selectable_value(
                            &mut self.params.direction,
                            TextDirection::Vertical,
                            lang.t("縦書き", "Vertical"),
                        );
                        ui.selectable_value(
                            &mut self.params.direction,
                            TextDirection::Horizontal,
                            lang.t("横書き", "Horizontal"),
                        );
                    });

                    ui.add_space(6.0);
                    ui.separator();

                    // 4. 印面寸法・レイアウト
                    ui.label(lang.t("印面サイズ・レイアウト:", "Size & Layout:"));
                    ui.horizontal(|ui| {
                        ui.small(lang.t("プリセット:", "Presets:"));
                        for (lbl, sz) in [("12mm", 12.0), ("15mm", 15.0), ("18mm", 18.0), ("24mm", 24.0)] {
                            if ui.small_button(lbl).clicked() {
                                self.params.size_mm = sz;
                            }
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut self.params.size_mm, 10.5..=40.0)
                            .text(lang.t("印面サイズ (mm)", "Face Size (mm)"))
                            .step_by(0.5),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.params.border_width_mm, 0.0..=3.0)
                            .text(lang.t("枠の太さ (mm)", "Border Width (mm)"))
                            .step_by(0.1),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.params.relief_depth_mm, 1.0..=3.5)
                            .text(lang.t("彫り深さ (mm)", "Relief Depth (mm)"))
                            .step_by(0.1),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.params.text_scale, 0.5..=1.2)
                            .text(lang.t("文字サイズ倍率", "Text Scale"))
                            .step_by(0.02),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.params.letter_spacing, -0.15..=0.4)
                            .text(lang.t("文字間隔", "Letter Spacing"))
                            .step_by(0.02),
                    );

                    ui.add_space(6.0);
                    ui.separator();

                    // 5. 持ち手・構造・分割出力
                    ui.label(lang.t("持ち手・構造:", "Handle & Structure:"));
                    ui.horizontal(|ui| {
                        ui.label(lang.t("出力:", "Mode:"));
                        ui.selectable_value(
                            &mut self.params.output_mode,
                            OutputMode::SinglePiece,
                            lang.t("一体型", "Single Piece"),
                        );
                        ui.selectable_value(
                            &mut self.params.output_mode,
                            OutputMode::SplitTpuPla,
                            lang.t("TPU/PLA分割 (ダボ付)", "Split TPU+PLA"),
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label(lang.t("持ち手:", "Handle:"));
                        ui.selectable_value(
                            &mut self.params.handle_style,
                            HandleStyle::TaperedGrip,
                            lang.t("くびれ型", "Grip"),
                        );
                        ui.selectable_value(
                            &mut self.params.handle_style,
                            HandleStyle::Standard,
                            lang.t("直柱", "Straight"),
                        );
                        if self.params.output_mode == OutputMode::SinglePiece {
                            ui.selectable_value(
                                &mut self.params.handle_style,
                                HandleStyle::PlateOnly,
                                lang.t("プレートのみ", "Plate Only"),
                            );
                        }
                    });

                    if self.params.handle_style != HandleStyle::PlateOnly
                        || self.params.output_mode == OutputMode::SplitTpuPla
                    {
                        ui.add(
                            egui::Slider::new(&mut self.params.handle_height_mm, 12.0..=60.0)
                                .text(lang.t("持ち手高さ (mm)", "Handle Height (mm)"))
                                .step_by(1.0),
                        );
                        ui.checkbox(
                            &mut self.params.show_atari,
                            lang.t(
                                "上下の目印「あたり」(12時方向突起) を付ける",
                                "Add Top Orientation Mark (Atari)",
                            ),
                        );
                    }

                    if self.params.handle_style == HandleStyle::PlateOnly
                        || self.params.output_mode == OutputMode::SplitTpuPla
                    {
                        ui.add(
                            egui::Slider::new(&mut self.params.plate_thickness_mm, 3.0..=8.0)
                                .text(lang.t("印面プレート厚 (mm)", "Plate Thickness (mm)"))
                                .step_by(0.5),
                        );
                    }

                    if self.params.output_mode == OutputMode::SplitTpuPla {
                        ui.add(
                            egui::Slider::new(&mut self.params.dowel_clearance_mm, 0.05..=0.45)
                                .text(lang.t("ダボ嵌合クリアランス (mm)", "Dowel Clearance (mm)"))
                                .step_by(0.05),
                        );
                    }

                    ui.add_space(6.0);
                    ui.separator();

                    // 6. 3Dプリント最適化
                    ui.label(lang.t("3Dプリント最適化:", "3D Print Optimization:"));
                    ui.add(
                        egui::Slider::new(&mut self.params.stroke_bold_mm, 0.0..=0.25)
                            .text(lang.t("細線太らせ補正 (mm)", "Boldness Offset (mm)"))
                            .step_by(0.02),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.params.taper_offset_mm, 0.0..=0.30)
                            .text(lang.t("根元テーパー補強 (mm)", "Root Taper (mm)"))
                            .step_by(0.02),
                    );
                    ui.checkbox(
                        &mut self.params.mirror_for_stamp,
                        lang.t(
                            "3D造形を左右反転（鏡文字）にする",
                            "Auto-Mirror 3D Model for Stamping",
                        ),
                    );

                    // 6.5 色・フィラメント設定
                    ui.add_space(6.0);
                    ui.separator();
                    ui.label(lang.t(
                        "色・フィラメント設定 (3D表示 & 3MF出力連動):",
                        "Color & Filament Split (3D & 3MF):",
                    ));
                    ui.horizontal(|ui| {
                        ui.label(lang.t("下側:", "Body:"));
                        ui.color_edit_button_srgb(&mut self.params.body_color_rgb);
                        ui.add_space(8.0);
                        ui.label(lang.t("上側:", "Tip:"));
                        ui.color_edit_button_srgb(&mut self.params.tip_color_rgb);
                    });
                    ui.horizontal(|ui| {
                        ui.small(lang.t("配色例:", "Themes:"));
                        for (lbl, body, tip) in [
                            ("木目+朱", [205, 186, 158], [225, 72, 68]),
                            ("黒+朱", [48, 52, 60], [225, 72, 68]),
                            ("白+赤", [236, 236, 240], [210, 48, 52]),
                            ("紺+金", [40, 58, 92], [218, 178, 76]),
                        ] {
                            if ui.small_button(lbl).clicked() {
                                self.params.body_color_rgb = body;
                                self.params.tip_color_rgb = tip;
                            }
                        }
                    });

                    if self.params.output_mode == OutputMode::SinglePiece {
                        let total_h = self.params.effective_single_base_height()
                            + self.params.relief_depth_mm;
                        ui.horizontal(|ui| {
                            ui.label(lang.t("色変更面:", "Split Plane:"));
                            ui.selectable_value(
                                &mut self.params.color_split_mode,
                                ColorSplitMode::AtReliefBase,
                                lang.t("印面の付け根", "Relief Base"),
                            );
                            ui.selectable_value(
                                &mut self.params.color_split_mode,
                                ColorSplitMode::FromTopMm,
                                lang.t("先端から", "From Top"),
                            );
                            ui.selectable_value(
                                &mut self.params.color_split_mode,
                                ColorSplitMode::FromBottomMm,
                                lang.t("底面から", "From Bottom"),
                            );
                        });
                        match self.params.color_split_mode {
                            ColorSplitMode::AtReliefBase => {
                                ui.small(format!(
                                    "Z = {:.1} mm",
                                    self.params.resolved_color_split_z()
                                ));
                            }
                            ColorSplitMode::FromTopMm => {
                                let max_mm = (total_h - 0.5).max(1.0);
                                ui.add(
                                    egui::Slider::new(&mut self.params.color_split_mm, 0.5..=max_mm)
                                        .text(lang.t("先端からの距離 (mm)", "Distance from Top (mm)"))
                                        .step_by(0.5),
                                );
                                ui.small(format!(
                                    "Z = {:.1} mm / {:.1} mm",
                                    self.params.resolved_color_split_z(),
                                    total_h
                                ));
                            }
                            ColorSplitMode::FromBottomMm => {
                                let max_mm = (total_h - 0.2).max(1.0);
                                ui.add(
                                    egui::Slider::new(&mut self.params.color_split_mm, 0.5..=max_mm)
                                        .text(lang.t("底面からの高さ Z (mm)", "Height Z (mm)"))
                                        .step_by(0.5),
                                );
                                ui.small(format!(
                                    "Z = {:.1} mm / {:.1} mm",
                                    self.params.resolved_color_split_z(),
                                    total_h
                                ));
                            }
                        }
                    }

                    ui.add_space(10.0);
                    ui.separator();

                    // 7. 書き出しボタン (3MF / STL / おみやげカードSVG)
                    match self.params.output_mode {
                        OutputMode::SinglePiece => {
                            if ui
                                .add_sized(
                                    [ui.available_width(), 40.0],
                                    egui::Button::new(lang.t(
                                        "色分け 3MF を書き出す (.3mf / 2フィラメント)",
                                        "Export Multi-Color 3MF (.3mf)",
                                    )),
                                )
                                .clicked()
                            {
                                self.export_3mf();
                            }
                            ui.add_space(4.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 32.0],
                                    egui::Button::new(lang.t(
                                        "単色 STL を書き出す (.stl)",
                                        "Export Single STL (.stl)",
                                    )),
                                )
                                .clicked()
                            {
                                self.export_stl();
                            }
                        }
                        OutputMode::SplitTpuPla => {
                            if ui
                                .add_sized(
                                    [ui.available_width(), 40.0],
                                    egui::Button::new(lang.t(
                                        "分割STLを2ファイル書き出す (TPU + PLA)",
                                        "Export Split STLs (TPU + PLA)",
                                    )),
                                )
                                .clicked()
                            {
                                self.export_stl();
                            }
                            ui.add_space(4.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 32.0],
                                    egui::Button::new(lang.t(
                                        "分割パーツを 3MF で書き出す (.3mf)",
                                        "Export Split 3MF (.3mf)",
                                    )),
                                )
                                .clicked()
                            {
                                self.export_3mf();
                            }
                        }
                    }

                    ui.add_space(4.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 32.0],
                            egui::Button::new(lang.t(
                                "おみやげ印影カードを保存 (.svg)",
                                "Save Souvenir Meaning Card (.svg)",
                            )),
                        )
                        .clicked()
                    {
                        self.export_souvenir_card();
                    }

                    if let Some(ref msg) = self.status_message {
                        ui.add_space(4.0);
                        ui.label(msg);
                    }
                    if let Some(ref err) = self.last_error {
                        ui.add_space(4.0);
                        ui.colored_label(egui::Color32::RED, err);
                    }

                    // 8. メッシュ品質診断
                    if let Some(ref out) = self.output {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.label(lang.t("3Dメッシュ品質診断:", "Mesh Quality Check:"));
                        let all_ok = out.primary_quality.is_watertight
                            && out
                                .handle_quality
                                .as_ref()
                                .map(|q| q.is_watertight)
                                .unwrap_or(true)
                            && out
                                .color_lower_quality
                                .as_ref()
                                .map(|q| q.is_watertight)
                                .unwrap_or(true)
                            && out
                                .color_upper_quality
                                .as_ref()
                                .map(|q| q.is_watertight)
                                .unwrap_or(true);
                        let all_closed = out.primary_quality.boundary_edges == 0
                            && out
                                .handle_quality
                                .as_ref()
                                .map(|q| q.boundary_edges == 0)
                                .unwrap_or(true)
                            && out
                                .color_lower_quality
                                .as_ref()
                                .map(|q| q.boundary_edges == 0)
                                .unwrap_or(true)
                            && out
                                .color_upper_quality
                                .as_ref()
                                .map(|q| q.boundary_edges == 0)
                                .unwrap_or(true);
                        if all_ok {
                            ui.colored_label(
                                egui::Color32::from_rgb(46, 170, 90),
                                lang.t(
                                    "✓ Watertight OK (スライサーエラーなし)",
                                    "✓ Watertight OK (Ready for Slicer)",
                                ),
                            );
                        } else if all_closed {
                            ui.colored_label(
                                egui::Color32::from_rgb(200, 140, 30),
                                lang.t(
                                    "△ 閉曲面 OK (微小な接触点あり / 通常印刷可)",
                                    "△ Closed mesh (minor pinch vertices; printable)",
                                ),
                            );
                        } else {
                            ui.colored_label(
                                egui::Color32::from_rgb(220, 80, 60),
                                format!(
                                    "⚠ (boundary: {}, non-manifold: {})",
                                    out.primary_quality.boundary_edges,
                                    out.primary_quality.non_manifold_edges
                                ),
                            );
                        }
                        ui.small(format!(
                            "Triangles: {} / Volume: {:.1} mm³",
                            out.primary_quality.triangle_count,
                            out.primary_quality.signed_volume_mm3
                        ));
                    }
                });
            });

        // 右メインエリア：2D印影 + おみやげカードプレビュー + 3Dプレビュー
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(ref out) = self.output {
                ui.columns(2, |cols| {
                    cols[0].vertical_centered(|ui| {
                        ui.heading(lang.t("2D 印影プレビュー (正像)", "2D Stamp Preview"));
                        ui.small(lang.t(
                            "紙に押したときの見た目（太らせ補正も反映）",
                            "Ink impression as stamped on paper",
                        ));
                        ui.add_space(8.0);
                        draw_2d_stamp_preview(ui, out, self.params.size_mm);

                        if !self.active_kanji_slots.is_empty() {
                            ui.add_space(12.0);
                            egui::Frame::group(ui.style())
                                .fill(egui::Color32::from_rgb(252, 249, 243))
                                .show(ui, |ui| {
                                    ui.set_max_width(310.0);
                                    ui.strong(format!(
                                        "{} — {} ({})",
                                        lang.t("当て字の意味", "Kanji Meaning"),
                                        self.params.text,
                                        self.name_input.trim()
                                    ));
                                    ui.separator();
                                    for slot in &self.active_kanji_slots {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new(slot.kanji)
                                                    .size(20.0)
                                                    .strong()
                                                    .color(egui::Color32::from_rgb(190, 42, 42)),
                                            );
                                            ui.vertical(|ui| {
                                                ui.label(format!(
                                                    "[{}] {}",
                                                    slot.reading, slot.meaning_en
                                                ));
                                                ui.small(slot.meaning_ja);
                                            });
                                        });
                                    }
                                });
                        }
                    });

                    cols[1].vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.heading(lang.t("3D 造形プレビュー", "3D Model Preview"));
                            if ui
                                .small_button(lang.t("視点リセット", "Reset View"))
                                .clicked()
                            {
                                self.camera.reset_view();
                            }
                        });

                        if out.handle_mesh.is_some() {
                            ui.horizontal(|ui| {
                                ui.small(lang.t("表示:", "View:"));
                                ui.selectable_value(
                                    &mut self.split_view_mode,
                                    SplitViewMode::Exploded,
                                    lang.t("分解表示", "Exploded"),
                                );
                                ui.selectable_value(
                                    &mut self.split_view_mode,
                                    SplitViewMode::FaceOnly,
                                    lang.t("印面(TPU)", "Face (TPU)"),
                                );
                                ui.selectable_value(
                                    &mut self.split_view_mode,
                                    SplitViewMode::HandleOnly,
                                    lang.t("持ち手(PLA)", "Handle (PLA)"),
                                );
                            });
                        } else {
                            ui.small(if self.params.mirror_for_stamp {
                                lang.t(
                                    "印面は自動的に左右反転（鏡文字）されています",
                                    "Stamp face is auto-mirrored for 3D printing",
                                )
                            } else {
                                lang.t("反転OFF（確認用）", "Mirror OFF (Preview)")
                            });
                        }

                        ui.add_space(6.0);
                        let effective_h = self.params.effective_single_base_height();
                        draw_3d_hanko_preview(
                            ui,
                            out,
                            self.params.size_mm,
                            effective_h,
                            self.params.plate_thickness_mm,
                            self.params.relief_depth_mm,
                            self.params.body_color_rgb,
                            self.params.tip_color_rgb,
                            self.split_view_mode,
                            &mut self.camera,
                        );
                    });
                });
            }
        });
        // ライセンス表記モーダルウィンドウ
        if self.show_licenses {
            show_licenses_window(ctx, &mut self.show_licenses, lang);
        }
    }
}
