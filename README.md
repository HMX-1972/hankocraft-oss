> **Created by Gemini Neon** — 本アプリケーションおよびドキュメントは Gemini Neon により作成されました。

# HankoCraft — Japanese Souvenir Hanko 3D STL / 3MF Generator

**HankoCraft** is a standalone, 100% offline desktop application written in Rust that turns alphabet/romaji names into **Japanese Kanji (Ateji with meanings), Katakana, or Hiragana** and generates **watertight 3D-printable Hanko (Japanese name stamp) files (STL / Multi-Color 3MF)** plus printable souvenir meaning cards (SVG).

日本語のおみやげハンコ（印鑑・スタンプ）の 3Dプリント用データ（STL / マルチカラー 3MF）と、当て字の意味を添えたおみやげカード（SVG）を**完全オフライン・単一実行ファイル**で作成できるデスクトップアプリです。

![HankoCraft Main Screen — Circle Hanko with Kanji Suggestions and 3D Preview](docs/images/hero_circle_ja.jpg)

---

## Screenshots / 画面イメージ

| Square Hanko + Icon (`絵美莉★`) / 角印＋絵文字アイコン | Bilingual English UI (`Alex` → `明烈駆駿`) / 英語UIモード |
| :---: | :---: |
| ![Square Hanko with Icon](docs/images/square_icon_ja.jpg) | ![English UI Mode](docs/images/english_ui_alex.jpg) |

| 3D Print Optimization & Multi-Color 3MF Split Settings / 3Dプリント最適化＆色分け3MF設定 |
| :---: |
| ![3D Print Optimization and Multi-Color Settings](docs/images/settings_multicolor.jpg) |

---

## Features / 主な機能

- **Offline Name-to-Japanese Suggester / 完全オフライン名前変換・当て字提案**
  - Enter an English/Romaji name (e.g., `Emily`, `Alex`, `Michael`, `Sophia`, `Sato`) to get **Katakana**, **Hiragana**, and multiple **positive Kanji (Ateji) suggestions** with English & Japanese meanings.
  - 4 themes: *Popular*, *Nature & Beauty*, *Strength & Spirit*, and *Fortune & Peace*.
  - Customize each Kanji character individually from matching reading alternatives.
- **14 Built-in Vector Icons / 14種類の3Dプリント向け絵文字・和柄アイコン**
  - Add Sakura (`🌸`), Mt. Fuji (`🗻`), Torii (`⛩`), Star (`★/☆`), Heart (`♥/♡`), Crescent Moon (`🌙`), Sun (`☀`), Paw (`🐾`), Clover (`🍀`), Music Note (`♪`), Smile (`☺`), or Diamond (`💎`) with adjustable icon scale.
- **Hanko-Specific 3D Print Optimization / はんこ特化の3Dプリント最適化**
  - **Shapes**: Circle (丸印), Oval (楕円印), Square with adjustable corner radius (角印).
  - **Styles**: Raised text / Shubun (朱文) & Carved / Hakubun (白文), Vertical (auto 2-column for 4+ chars) & Horizontal.
  - **Auto-Mirroring**: Automatically mirrors the 3D stamp face so stamped ink reads properly.
  - **Handles**: Ergonomic Tapered Grip (support-free), Straight Cylinder/Pillar, or Plate-Only; optional **Atari** (top 12-o'clock tactile orientation mark).
  - **Printability**: Boldness offset (0.4 mm nozzle compensation) & 3-step root taper for durability.
  - **Built-in Mesh Quality Verifier**: Checks boundary and non-manifold edges in real time before exporting (complex Kanji with multi-step taper may occasionally contain minor pinch vertices with 0 boundary edges, which standard slicers handle cleanly).
- **Multi-Color / Multi-Material Output / マルチカラー・異素材出力**
  - **Single Piece 3MF (`.3mf`)**: Exports a 2-part assembly split at any custom Z height (`Relief Base`, `From Top`, or `From Bottom`) so slicers (Bambu Studio / PrusaSlicer / OrcaSlicer) can assign different colors or filaments (e.g., PLA handle + TPU tip).
  - **Split TPU + PLA Mode**: Exports two separate watertight STLs (`*_face_TPU.stl` & `*_handle_PLA.stl`) with an orientation-locking D-shaped dowel and adjustable clearance.
- **Souvenir Meaning Card (`.svg`) / おみやげ印影カード出力**
  - Exports a business-card-sized (`91 × 55 mm`) vector SVG featuring the vermilion stamp impression and the English/Japanese meanings of each chosen Kanji.
- **Bilingual UI (`日本語 / EN`) & Single Portable Executable**
  - All 3 SIL OFL Japanese fonts and offline dictionaries are embedded directly into a single `.exe` (~25 MB) with zero external dependencies.

---

## Quick Start / 使い方

### Supported Platforms / 対応環境
- **Tested**: Windows 10 / 11 (x64)
- **macOS / Linux**: Source build is currently untested / experimental.

### Run Prebuilt Binary (Windows)
1. Download `hankocraft-oss.exe` from the [GitHub Releases](../../releases) page.
2. Double-click `hankocraft-oss.exe` — no installation or internet connection required.

> **Windows Security Notice (Unsigned Binary) / 未署名バイナリに関する注意**
> Because release binaries are currently unsigned, **Windows Defender SmartScreen** may show a warning, or **Windows 11 Smart App Control** may block execution of downloaded `.exe` files. If blocked, please verify the source code and build locally from source using the commands below.

### Build from Source / ソースからビルド
Requirements: **Rust (1.85+ / Edition 2024)** and **Visual Studio Build Tools (MSVC)** on Windows.

```bash
# Run tests (including watertight STL/3MF verification)
cargo test

# Build standalone portable executable (target/release/hankocraft-oss.exe)
cargo build --release
```

---

## Printing Tips / 3Dプリントのコツ

- **Layer Height**: `0.08 mm – 0.12 mm` (enable **Top Surface Ironing** for sharper ink transfer).
- **Filament**: Flexible **TPU** for the stamp face (or Split TPU + PLA mode) produces the cleanest ink impressions; standard **PLA** also works well if lightly sanded with fine sandpaper (`#600–#1000`).
- **Bambu Studio / OrcaSlicer Multi-Color 3MF**:
  - Drag and drop the exported `*_multicolor.3mf` onto the build plate.
  - If a notice *"load geometry data only"* appears (normal for non-Bambu-project 3MFs), click **OK** — both `Handle_Body` and `Stamp_Tip` parts will load aligned under the **Objects** tab ready for filament assignment.

---

## Project Structure / フォルダ構成

```text
├── src/
│   ├── main.rs                 # Desktop GUI (eframe / egui)
│   ├── core/
│   │   ├── converter/          # Offline name dictionary, romaji/phonics, Ateji engine
│   │   ├── font.rs             # Embedded TTF parsing & vertical/horizontal layout
│   │   ├── icons.rs            # 14 procedural vector icons
│   │   ├── geometry.rs         # 2D boolean/offset (i_overlay) & watertight 3D mesh
│   │   ├── stl.rs              # Binary STL writer & manifold checker
│   │   ├── threemf.rs          # Pure Rust multi-color 3MF exporter
│   │   └── card.rs             # Souvenir meaning card SVG exporter
│   └── ui/
│       ├── preview.rs          # 2D stamp preview & pixel Z-buffer 3D renderer
│       ├── i18n.rs             # Japanese / English UI strings
│       └── licenses.rs         # In-app license & SIL OFL 1.1 viewer
├── assets/fonts/               # Embedded SIL OFL 1.1 Japanese fonts
└── docs/                       # Specification, development plan, license/patent report
```

---

## Disclaimer & Responsible Use / 免責事項・ご利用上の注意

- **Souvenir & Personal Hobby Use Only / おみやげ・個人利用目的**: HankoCraft is designed for souvenir stamps, crafts, and workshops.
- **Not for Official Seal Registration (Jitsuin) / 公的な印鑑登録（実印）不可**: Under Japanese municipal regulations, stamps made of deformable materials (such as TPU), designs containing icons/symbols, carved white-text styles without outer frames, or Ateji characters differing from official resident records generally **cannot** be registered as an official legal seal (*Jitsuin*).
- **Do Not Duplicate Others' Seals / 他人の印鑑の複製禁止**: Unauthorized duplication or misuse of another person's seal is a criminal offense (e.g., Article 167 of the Penal Code of Japan). Use only for your own name or authorized personal designs.
- **Commercial Production / 商用量産時の注意**: Before mass-producing or commercially selling physical stamps (especially split-dowel assemblies) or using external custom fonts, verify third-party font licenses, trademarks, designs, and relevant patents in your jurisdiction.

---

## License / ライセンス

- Application source code: **MIT License** — see [LICENSE](LICENSE).
- Embedded Japanese fonts (`Shippori Mincho`, `Yuji Syuku`, `Zen Maru Gothic`): **SIL Open Font License 1.1** — see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
- Third-party Rust crates: All permissive licenses (MIT / Apache-2.0 / ISC / BSD / Zlib / Unicode-3.0 / BSL-1.0 / CC0; zero GPL/LGPL/AGPL) — see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and [docs/license_and_patent_report.md](docs/license_and_patent_report.md).
