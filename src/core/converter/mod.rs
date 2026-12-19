// Created by Gemini Neon
pub mod ateji_dict;
pub mod names_dict;
pub mod romaji;

pub use ateji_dict::{lookup_bigram_kanji, lookup_mora_kanji, AtejiTheme, KanjiOption};
use names_dict::lookup_name;
use romaji::{katakana_to_hiragana, latin_to_katakana, split_katakana_to_morae};

#[derive(Debug, Clone)]
pub struct KanjiSlot {
    /// この文字が対応する読みモーラ（例: "ア" または "ケン"）
    pub reading: String,
    pub kanji: &'static str,
    pub meaning_en: &'static str,
    pub meaning_ja: &'static str,
    /// 1文字差し替え用の代替候補リスト
    pub alternatives: &'static [KanjiOption],
}

#[derive(Debug, Clone)]
pub struct KanjiCandidate {
    pub label: &'static str,
    pub slots: Vec<KanjiSlot>,
}

impl KanjiCandidate {
    pub fn text(&self) -> String {
        self.slots.iter().map(|s| s.kanji).collect()
    }

    pub fn meaning_summary_en(&self) -> String {
        self.slots
            .iter()
            .map(|s| format!("{}({})", s.kanji, s.meaning_en))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    #[allow(dead_code)]
    pub fn meaning_summary_ja(&self) -> String {
        self.slots
            .iter()
            .map(|s| format!("{}({})", s.kanji, s.meaning_ja))
            .collect::<Vec<_>>()
            .join("・")
    }
}

#[derive(Debug, Clone)]
pub struct NameSuggestions {
    #[allow(dead_code)]
    pub normalized_input: String,
    pub katakana: String,
    pub hiragana: String,
    pub kanji_candidates: Vec<KanjiCandidate>,
}

/// アルファベット（またはかな）入力から、カタカナ・ひらがな・複数パターンの意味付き当て字漢字を提案する
pub fn suggest_names(raw_input: &str, theme: AtejiTheme) -> Option<NameSuggestions> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let lower_alpha: String = trimmed
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    let (katakana, morae): (String, Vec<String>) = if !lower_alpha.is_empty() {
        if let Some(entry) = lookup_name(&lower_alpha) {
            (
                entry.katakana.to_string(),
                entry.morae.iter().map(|s| (*s).to_string()).collect(),
            )
        } else {
            let kata = latin_to_katakana(&lower_alpha);
            let m = split_katakana_to_morae(&kata);
            (kata, m)
        }
    } else {
        // すでにカタカナ・ひらがなが入力された場合もモーラ分解して当て字提案可能
        let kata: String = trimmed
            .chars()
            .map(|c| {
                let code = c as u32;
                if (0x3041..=0x3096).contains(&code) {
                    char::from_u32(code + 0x60).unwrap_or(c)
                } else {
                    c
                }
            })
            .collect();
        let m = split_katakana_to_morae(&kata);
        (kata, m)
    };

    if katakana.is_empty() || morae.is_empty() {
        return None;
    }

    let hiragana = katakana_to_hiragana(&katakana);

    // モーラ列を熟読（2モーラ1漢字）で凝縮したスロット列を構築
    let condensed_tokens = condense_morae(&morae);

    // テーマに応じた3バリエーション（第1案・第2案・第3案）を生成
    let mut candidates = Vec::new();
    let themes_order = match theme {
        AtejiTheme::Popular => [
            ("おすすめ案", AtejiTheme::Popular, 0usize),
            ("自然・美イメージ", AtejiTheme::Nature, 0),
            ("幸運・縁起イメージ", AtejiTheme::Fortune, 0),
            ("強さ・勇気イメージ", AtejiTheme::Strength, 0),
        ],
        AtejiTheme::Nature => [
            ("自然・美 第1案", AtejiTheme::Nature, 0),
            ("自然・美 第2案", AtejiTheme::Nature, 1),
            ("幸運ミックス", AtejiTheme::Fortune, 0),
            ("おまかせ別案", AtejiTheme::Popular, 1),
        ],
        AtejiTheme::Strength => [
            ("強さ・勇気 第1案", AtejiTheme::Strength, 0),
            ("強さ・勇気 第2案", AtejiTheme::Strength, 1),
            ("幸運ミックス", AtejiTheme::Fortune, 0),
            ("おまかせ別案", AtejiTheme::Popular, 1),
        ],
        AtejiTheme::Fortune => [
            ("幸運・縁起 第1案", AtejiTheme::Fortune, 0),
            ("幸運・縁起 第2案", AtejiTheme::Fortune, 1),
            ("自然・美ミックス", AtejiTheme::Nature, 0),
            ("おまかせ別案", AtejiTheme::Popular, 1),
        ],
    };

    // はんこに綺麗に収まるよう、5文字を超える場合は先頭4文字の短縮案も追加
    let target_tokens: Vec<(String, &'static [KanjiOption])> = if condensed_tokens.len() > 4 {
        condensed_tokens[..4].to_vec()
    } else {
        condensed_tokens.clone()
    };

    let mut seen_texts = Vec::new();
    for (label, th, rank) in themes_order {
        let slots = pick_slots(&target_tokens, th, rank);
        let cand = KanjiCandidate { label, slots };
        let txt = cand.text();
        if !txt.is_empty() && !seen_texts.contains(&txt) {
            seen_texts.push(txt);
            candidates.push(cand);
        }
    }

    // 5文字以上の名前にはフル表記案も1つ追加しておく
    if condensed_tokens.len() > 4 {
        let slots = pick_slots(&condensed_tokens, theme, 0);
        let cand = KanjiCandidate {
            label: "フル表記案",
            slots,
        };
        let txt = cand.text();
        if !txt.is_empty() && !seen_texts.contains(&txt) {
            candidates.push(cand);
        }
    }

    Some(NameSuggestions {
        normalized_input: trimmed.to_string(),
        katakana,
        hiragana,
        kanji_candidates: candidates,
    })
}

fn condense_morae(morae: &[String]) -> Vec<(String, &'static [KanjiOption])> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < morae.len() {
        if i + 1 < morae.len() {
            if let Some(opts) = lookup_bigram_kanji(&morae[i], &morae[i + 1]) {
                out.push((format!("{}{}", morae[i], morae[i + 1]), opts));
                i += 2;
                continue;
            }
        }
        let opts = lookup_mora_kanji(&morae[i]);
        out.push((morae[i].clone(), opts));
        i += 1;
    }
    out
}

fn pick_slots(
    tokens: &[(String, &'static [KanjiOption])],
    theme: AtejiTheme,
    rank: usize,
) -> Vec<KanjiSlot> {
    tokens
        .iter()
        .enumerate()
        .map(|(idx, (reading, opts))| {
            // テーマ一致を最優先しつつ、rank に応じてバリエーションをずらす
            let mut ranked: Vec<&KanjiOption> = opts.iter().collect();
            ranked.sort_by_key(|o| {
                if o.theme == theme {
                    0
                } else if o.theme == AtejiTheme::Popular {
                    1
                } else {
                    2
                }
            });
            let pick_idx = (rank + if rank > 0 { idx % 2 } else { 0 }) % ranked.len();
            let chosen = ranked[pick_idx];
            KanjiSlot {
                reading: reading.clone(),
                kanji: chosen.kanji,
                meaning_en: chosen.meaning_en,
                meaning_ja: chosen.meaning_ja,
                alternatives: opts,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_souvenir_name_suggestions() {
        for name in [
            "Alex",
            "Emily",
            "Michael",
            "Sophia",
            "Liam",
            "Sean",
            "Alexander",
            "Sato",
            "Zephyr",
        ] {
            let res = suggest_names(name, AtejiTheme::Popular).expect("should suggest");
            assert!(!res.katakana.is_empty());
            assert!(!res.hiragana.is_empty());
            assert!(!res.kanji_candidates.is_empty());
            println!(
                "  {name:10} -> {} / {} | 1st: {} ({})",
                res.katakana,
                res.hiragana,
                res.kanji_candidates[0].text(),
                res.kanji_candidates[0].meaning_summary_en()
            );
        }
    }
}
