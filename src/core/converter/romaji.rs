// Created by Gemini Neon
/// アルファベット（ローマ字・英語フォニックス）をカタカナへ変換するフォールバックエンジン
pub fn latin_to_katakana(input: &str) -> String {
    let mut s: String = input
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    if s.is_empty() {
        return String::new();
    }

    // 英語綴りの前処理（日本語ローマ字にないパターンを音価へ寄せる）
    s = s
        .replace("ph", "f")
        .replace("ck", "k")
        .replace("qu", "ku")
        .replace("gh", "")
        .replace("wh", "w")
        .replace("th", "s")
        .replace("x", "ks");

    // 語末の無音 'e'（例: kate, luke, rose — ただし2文字以下や "ie/ee/oe" は除く）
    if s.len() >= 4
        && s.ends_with('e')
        && !s.ends_with("ee")
        && !s.ends_with("ie")
        && !s.ends_with("oe")
        && !s.ends_with("ae")
    {
        // 直前が子音で、ローマ字っぽい語末（ke/me/ne/re/se/te 等は英語名でも無音が多いが、
        // 日本語名 "take", "kame" と英語名 "mike", "kate" のバランスとして子音+eは英語寄りに処理）
        let bytes = s.as_bytes();
        let prev = bytes[bytes.len() - 2] as char;
        if !matches!(prev, 'a' | 'i' | 'u' | 'e' | 'o' | 'y') {
            s.pop();
        }
    }

    // 語末の y -> i（例: emily, lily, henry）
    if s.len() >= 3 && s.ends_with('y') {
        let bytes = s.as_bytes();
        let prev = bytes[bytes.len() - 2] as char;
        if !matches!(prev, 'a' | 'i' | 'u' | 'e' | 'o') {
            s.pop();
            s.push('i');
        }
    }

    // c の音価推定: ce/ci/cy -> s, その他 -> k
    let chars: Vec<char> = s.chars().collect();
    let mut norm = String::with_capacity(chars.len());
    for i in 0..chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        match ch {
            'c' => {
                if next == Some('h') {
                    norm.push('c'); // ch を維持
                } else if matches!(next, Some('e' | 'i' | 'y')) {
                    norm.push('s');
                } else {
                    norm.push('k');
                }
            }
            'l' => norm.push('r'),
            'v' => norm.push('b'),
            _ => norm.push(ch),
        }
    }

    // 3文字・2文字・1文字の最長一致テーブルでカタカナへ変換
    let mut out = String::new();
    let bytes = norm.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let rem = &norm[i..];

        // 同じ子音の連続（nn/mm/rr以外）は促音「ッ」または単子音化
        if rem.len() >= 2 {
            let b0 = bytes[i];
            let b1 = bytes[i + 1];
            if b0 == b1 && matches!(b0, b'k' | b's' | b't' | b'p' | b'b' | b'd' | b'g' | b'z') {
                out.push('ッ');
                i += 1;
                continue;
            }
            if b0 == b1 && matches!(b0, b'r' | b'm' | b'f') {
                i += 1;
                continue;
            }
        }

        // 3文字一致
        if let Some((kana, step)) = match_3(rem) {
            out.push_str(kana);
            i += step;
            continue;
        }
        // 2文字一致
        if let Some((kana, step)) = match_2(rem) {
            out.push_str(kana);
            i += step;
            continue;
        }
        // 1文字一致（母音・n・単独子音の補完）
        let ch = bytes[i] as char;
        let next = bytes.get(i + 1).map(|&b| b as char);
        match ch {
            'a' => out.push('ア'),
            'i' => out.push('イ'),
            'u' => out.push('ウ'),
            'e' => out.push('エ'),
            'o' => out.push('オ'),
            'n' => {
                if next == Some('n') {
                    out.push('ン');
                    i += 2;
                    continue;
                } else {
                    out.push('ン');
                }
            }
            // 単独子音（母音が続かない場合）
            'k' => out.push('ク'),
            'g' => out.push('グ'),
            's' => out.push('ス'),
            'z' => out.push('ズ'),
            't' => out.push('ト'),
            'd' => out.push('ド'),
            'h' => {} // 無音h（例: sarah, noah）
            'f' => out.push('フ'),
            'b' => out.push('ブ'),
            'p' => out.push('プ'),
            'm' => out.push('ム'),
            'r' => out.push('ル'),
            'w' => out.push('ウ'),
            'j' => out.push('ジ'),
            'y' => out.push('イ'),
            _ => {}
        }
        i += 1;
    }

    out
}

fn match_3(s: &str) -> Option<(&'static str, usize)> {
    if s.len() < 3 {
        return None;
    }
    let k = match &s[..3] {
        "sha" => "シャ",
        "shu" => "シュ",
        "sho" => "ショ",
        "she" => "シェ",
        "shi" => "シ",
        "cha" => "チャ",
        "chu" => "チュ",
        "cho" => "チョ",
        "che" => "チェ",
        "chi" => "チ",
        "tsu" => "ツ",
        "kya" => "キャ",
        "kyu" => "キュ",
        "kyo" => "キョ",
        "gya" => "ギャ",
        "gyu" => "ギュ",
        "gyo" => "ギョ",
        "nya" => "ニャ",
        "nyu" => "ニュ",
        "nyo" => "ニョ",
        "hya" => "ヒャ",
        "hyu" => "ヒュ",
        "hyo" => "ヒョ",
        "bya" => "ビャ",
        "byu" => "ビュ",
        "byo" => "ビョ",
        "pya" => "ピャ",
        "pyu" => "ピュ",
        "pyo" => "ピョ",
        "mya" => "ミャ",
        "myu" => "ミュ",
        "myo" => "ミョ",
        "rya" => "リャ",
        "ryu" => "リュ",
        "ryo" => "リョ",
        "jya" => "ジャ",
        "jyu" => "ジュ",
        "jyo" => "ジョ",
        _ => return None,
    };
    Some((k, 3))
}

fn match_2(s: &str) -> Option<(&'static str, usize)> {
    if s.len() < 2 {
        return None;
    }
    let k = match &s[..2] {
        "ka" => "カ",
        "ki" => "キ",
        "ku" => "ク",
        "ke" => "ケ",
        "ko" => "コ",
        "ga" => "ガ",
        "gi" => "ギ",
        "gu" => "グ",
        "ge" => "ゲ",
        "go" => "ゴ",
        "sa" => "サ",
        "si" => "シ",
        "su" => "ス",
        "se" => "セ",
        "so" => "ソ",
        "za" => "ザ",
        "zi" => "ジ",
        "zu" => "ズ",
        "ze" => "ゼ",
        "zo" => "ゾ",
        "ta" => "タ",
        "ti" => "ティ",
        "tu" => "ツ",
        "te" => "テ",
        "to" => "ト",
        "da" => "ダ",
        "di" => "ディ",
        "du" => "ズ",
        "de" => "デ",
        "do" => "ド",
        "na" => "ナ",
        "ni" => "ニ",
        "nu" => "ヌ",
        "ne" => "ネ",
        "no" => "ノ",
        "ha" => "ハ",
        "hi" => "ヒ",
        "hu" => "フ",
        "he" => "ヘ",
        "ho" => "ホ",
        "fa" => "ファ",
        "fi" => "フィ",
        "fu" => "フ",
        "fe" => "フェ",
        "fo" => "フォ",
        "ba" => "バ",
        "bi" => "ビ",
        "bu" => "ブ",
        "be" => "ベ",
        "bo" => "ボ",
        "pa" => "パ",
        "pi" => "ピ",
        "pu" => "プ",
        "pe" => "ペ",
        "po" => "ポ",
        "ma" => "マ",
        "mi" => "ミ",
        "mu" => "ム",
        "me" => "メ",
        "mo" => "モ",
        "ya" => "ヤ",
        "yu" => "ユ",
        "yo" => "ヨ",
        "ra" => "ラ",
        "ri" => "リ",
        "ru" => "ル",
        "re" => "レ",
        "ro" => "ロ",
        "wa" => "ワ",
        "wi" => "ウィ",
        "we" => "ウェ",
        "wo" => "ヲ",
        "ja" => "ジャ",
        "ji" => "ジ",
        "ju" => "ジュ",
        "je" => "ジェ",
        "jo" => "ジョ",
        "ch" => "チ",
        "sh" => "シュ",
        _ => return None,
    };
    Some((k, 2))
}

/// カタカナ文字列をひらがなへ変換する
pub fn katakana_to_hiragana(katakana: &str) -> String {
    katakana
        .chars()
        .map(|c| {
            let code = c as u32;
            if (0x30A1..=0x30F6).contains(&code) {
                char::from_u32(code - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// カタカナを当て字用のモーラ（音節）配列に分解する（拗音結合・促音/長音スキップ）
pub fn split_katakana_to_morae(katakana: &str) -> Vec<String> {
    let chars: Vec<char> = katakana.chars().collect();
    let mut morae = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        // 長音・促音は当て字では前の音に吸収させる
        if matches!(ch, 'ー' | 'ッ' | '・' | ' ') {
            i += 1;
            continue;
        }
        if i + 1 < chars.len()
            && matches!(chars[i + 1], 'ャ' | 'ュ' | 'ョ' | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ')
        {
            let mut m = String::new();
            m.push(ch);
            m.push(chars[i + 1]);
            morae.push(m);
            i += 2;
        } else {
            morae.push(ch.to_string());
            i += 1;
        }
    }

    morae
}
