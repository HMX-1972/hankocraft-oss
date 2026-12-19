// Created by Gemini Neon
use crate::ui::i18n::UiLang;
use egui::{Context, ScrollArea, Window};

pub const SIL_OFL_1_1_TEXT: &str = r#"SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide development of collaborative font projects, to support the font creation efforts of academic and linguistic communities, and to provide a free and open framework in which fonts may be shared and improved in partnership with others.

The OFL allows the licensed fonts to be used, studied, modified and redistributed freely as long as they are not sold by themselves. The fonts, including any derivative works, can be bundled, embedded, redistributed and/or sold with any software provided that any reserved names are not used by derivative works. The fonts and derivatives, however, cannot be released under any other type of license. The requirement for fonts to remain under this license does not apply to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright Holder(s) under this license and clearly marked as such. This may include source files, build scripts and documentation.
"Reserved Font Name" refers to any names specified as such after the copyright statement(s).
"Original Version" refers to the collection of Font Software components as distributed by the Copyright Holder(s).
"Modified Version" refers to any derivative made by adding to, deleting, or substituting -- in part or in whole -- any of the components of the Original Version, by changing formats or by porting the Font Software to a new environment.
"Author" refers to any designer, engineer, programmer, technical writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining a copy of the Font Software, to use, study, copy, merge, embed, modify, redistribute, and sell modified and unmodified copies of the Font Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components, in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled, redistributed and/or sold with any software, provided that each copy contains the above copyright notice and this license. These can be included either as stand-alone text files, human-readable headers or in the appropriate machine-readable metadata fields within text or binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font Name(s) unless explicit written permission is granted by the corresponding Copyright Holder. This restriction only applies to the primary font name as presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font Software shall not be used to promote, endorse or advertise any Modified Version, except to acknowledge the contribution(s) of the Copyright Holder(s) and the Author(s) or with their explicit written permission.

5) The Font Software, modified or unmodified, in part or in whole, must be distributed entirely under this license, and must not be distributed under any other license. The requirement for fonts to remain under this license does not apply to any document created using the fonts or their derivatives.

TERMINATION
This license becomes null and void if any of the above conditions are not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE."#;

pub const MIT_LICENSE_SUMMARY: &str = r#"MIT License
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED."#;

pub fn show_licenses_window(ctx: &Context, open: &mut bool, lang: UiLang) {
    Window::new(lang.t("ライセンス・権利表記 (Licenses)", "About & Open Source Licenses"))
        .open(open)
        .default_width(640.0)
        .default_height(520.0)
        .resizable(true)
        .show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.heading("HankoCraft");
                ui.small("Created by Gemini Neon");
                ui.small(lang.t(
                    "日本語おみやげハンコ 3D STL / 3MF ジェネレーター",
                    "Japanese Souvenir Hanko 3D STL / 3MF Generator",
                ));
                ui.add_space(6.0);
                ui.separator();

                // 1. 同梱日本語フォント (SIL OFL 1.1)
                ui.strong(lang.t(
                    "1. 同梱日本語フォント (SIL Open Font License 1.1)",
                    "1. Embedded Japanese Fonts (SIL Open Font License 1.1)",
                ));
                ui.label("• Shippori Mincho Bold — Copyright 2021 The Shippori Mincho Project Authors (https://github.com/fontdasu/ShipporiMincho) [SIL OFL 1.1]");
                ui.label("• Yuji Syuku Regular — Copyright 2021 The Yuji Project Authors (https://github.com/Kinutafontfactory/Yuji) [SIL OFL 1.1]");
                ui.label("• Zen Maru Gothic Bold — Copyright 2021 The Zen Maru Gothic Authors (https://github.com/googlefonts/zen-marugothic) [SIL OFL 1.1]");
                ui.small(lang.t(
                    "※ カスタムフォント (.ttf/.otf) を読み込んで商用利用する場合は、各フォント提供元の利用規約をご確認ください。",
                    "* When loading external custom fonts (.ttf/.otf) for commercial use, please check each font's license terms.",
                ));

                ui.add_space(6.0);
                ui.collapsing(
                    lang.t(
                        "SIL Open Font License 1.1 全文を表示",
                        "Show full SIL Open Font License 1.1 text",
                    ),
                    |ui| {
                        ui.monospace(SIL_OFL_1_1_TEXT);
                    },
                );

                ui.add_space(8.0);
                ui.separator();

                // 2. 主要OSSクレート
                ui.strong(lang.t(
                    "2. 使用オープンソースライブラリ (Rust Crates)",
                    "2. Open Source Libraries (Rust Crates)",
                ));
                ui.label("• eframe / egui (v0.31) — Copyright (c) Emil Ernerfeldt (MIT OR Apache-2.0)");
                ui.label("• epaint_default_fonts (v0.31) — MIT OR Apache-2.0 AND OFL-1.1 AND Ubuntu-font-1.0");
                ui.label("    - Hack Font (MIT), Ubuntu-Light (Ubuntu Font License 1.0, Copyright Canonical Ltd.), Noto Emoji (SIL OFL 1.1)");
                ui.label("• ttf-parser (v0.25) — Copyright (c) Yevhenii Reizner (MIT OR Apache-2.0)");
                ui.label("• i_overlay (v4.5) — Copyright (c) Nail Sharipov (MIT)");
                ui.label("• earcutr (v0.5) — Copyright (c) Mapbox / earcutr contributors (ISC)");
                ui.label("• rfd (v0.15) — Copyright (c) PolyMeilex (MIT)");
                ui.small(lang.t(
                    "その他の推移的依存クレート（全188件）はすべて MIT / Apache-2.0 / ISC / BSD / Zlib / Unicode-3.0 / BSL-1.0 / CC0 等のパーミッシブライセンスです（GPL/LGPL/AGPL 0件）。",
                    "All transitive dependencies (188 crates on Windows) are under permissive licenses (MIT, Apache-2.0, ISC, BSD, Zlib, Unicode-3.0, BSL-1.0, CC0; zero GPL/LGPL/AGPL).",
                ));

                ui.add_space(6.0);
                ui.collapsing(
                    lang.t("MIT License 条文を表示", "Show MIT License notice"),
                    |ui| {
                        ui.monospace(MIT_LICENSE_SUMMARY);
                    },
                );

                ui.add_space(8.0);
                ui.separator();

                // 3. オリジナルデータ・規格
                ui.strong(lang.t(
                    "3. 自作アセット・標準規格",
                    "3. Original Assets & Open Standards",
                ));
                ui.label(lang.t(
                    "• 名前変換辞書・当て字辞書・内蔵14種ベクターアイコン: HankoCraft オリジナル実装",
                    "• Offline name/Ateji dictionaries & 14 vector icons: Original HankoCraft assets",
                ));
                ui.label(lang.t(
                    "• 出力形式: Binary STL / 3MF (3MF Consortium Open Spec) / SVG (W3C)",
                    "• Output Formats: Binary STL / 3MF (3MF Consortium Open Spec) / SVG (W3C)",
                ));

                ui.add_space(8.0);
                ui.separator();

                // 4. ご利用上の注意（免責）
                ui.strong(lang.t(
                    "4. ご利用上の注意 (Disclaimer)",
                    "4. Disclaimer & Responsible Use",
                ));
                ui.small(lang.t(
                    "• 本アプリはおみやげ・個人用スタンプ制作を目的としています。公的な印鑑登録（実印）用途には使用できません。",
                    "• Intended for souvenir and personal hobby stamps only. Not for official Japanese seal registration (Jitsuin).",
                ));
                ui.small(lang.t(
                    "• 他人の印鑑の無断複製や不正使用は法律（私印偽造罪等）で禁止されています。",
                    "• Unauthorized duplication or misuse of another person's seal is strictly prohibited by law.",
                ));
            });
        });
}
