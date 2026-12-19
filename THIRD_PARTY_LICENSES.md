> **Created by Gemini Neon** — 本ドキュメントは Gemini Neon により作成されました。

# Third-Party Licenses

HankoCraft embeds the following open-source fonts and libraries.

---

## 1. Embedded Japanese Fonts (SIL Open Font License 1.1)

- **Shippori Mincho Bold** (`assets/fonts/ShipporiMincho-Bold.ttf`)
  - Copyright 2021 The Shippori Mincho Project Authors (https://github.com/fontdasu/ShipporiMincho)
  - License: SIL Open Font License 1.1
- **Yuji Syuku Regular** (`assets/fonts/YujiSyuku-Regular.ttf`)
  - Copyright 2021 The Yuji Project Authors (https://github.com/Kinutafontfactory/Yuji)
  - License: SIL Open Font License 1.1
- **Zen Maru Gothic Bold** (`assets/fonts/ZenMaruGothic-Bold.ttf`)
  - Copyright 2021 The Zen Maru Gothic Authors (https://github.com/googlefonts/zen-marugothic)
  - License: SIL Open Font License 1.1

### SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007

```text
PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical writer
or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the fonts or their derivatives.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

---

## 2. Rust Crate Dependencies

| Crate | Version | License | Copyright / Author |
| :--- | :--- | :--- | :--- |
| `eframe` / `egui` | 0.31.1 | `MIT OR Apache-2.0` | Copyright (c) Emil Ernerfeldt |
| `epaint_default_fonts` | 0.31.1 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | Emil Ernerfeldt / Hack (MIT) / Ubuntu-Light (Ubuntu Font License 1.0) / Noto Emoji (OFL-1.1) |
| `ttf-parser` | 0.25.1 | `MIT OR Apache-2.0` | Copyright (c) Yevhenii Reizner |
| `i_overlay` | 4.5.2 | `MIT` | Copyright (c) Nail Sharipov |
| `earcutr` | 0.5.0 | `ISC` | Copyright (c) Mapbox / earcutr contributors |
| `rfd` | 0.15.4 | `MIT` | Copyright (c) PolyMeilex |

All 188 transitive dependencies for `x86_64-pc-windows-msvc` have permissive license expressions in `cargo metadata` (`MIT`, `Apache-2.0`, `ISC`, `BSD-2-Clause`, `BSD-3-Clause`, `Zlib`, `Unicode-3.0`, `BSL-1.0`, `0BSD`, `CC0-1.0`, `Unlicense`). See `Cargo.lock` and [docs/license_and_patent_report.md](docs/license_and_patent_report.md) for the audit summary.

### Ubuntu Font License 1.0 (via `epaint_default_fonts`)

The default UI font bundle in `epaint_default_fonts` includes `Ubuntu-Light`, licensed under the **Ubuntu Font License Version 1.0** (Copyright 2010, 2011 Canonical Ltd.). Full license text: https://ubuntu.com/legal/font-licence
