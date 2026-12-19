// Created by Gemini Neon
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtejiTheme {
    Popular,
    Nature,
    Strength,
    Fortune,
}

impl AtejiTheme {
    pub const ALL: [AtejiTheme; 4] = [
        AtejiTheme::Popular,
        AtejiTheme::Nature,
        AtejiTheme::Strength,
        AtejiTheme::Fortune,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            AtejiTheme::Popular => "おまかせ (Popular)",
            AtejiTheme::Nature => "自然・美 (Nature)",
            AtejiTheme::Strength => "強さ・勇気 (Strength)",
            AtejiTheme::Fortune => "幸運・縁起 (Fortune)",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KanjiOption {
    pub kanji: &'static str,
    pub meaning_en: &'static str,
    pub meaning_ja: &'static str,
    pub theme: AtejiTheme,
}

macro_rules! k {
    ($kanji:expr, $en:expr, $ja:expr, $theme:expr) => {
        KanjiOption {
            kanji: $kanji,
            meaning_en: $en,
            meaning_ja: $ja,
            theme: $theme,
        }
    };
}

/// 2モーラを1文字のカッコいい漢字に凝縮する熟読当て字辞書
pub fn lookup_bigram_kanji(m1: &str, m2: &str) -> Option<&'static [KanjiOption]> {
    use AtejiTheme::*;
    let pair = (m1, m2);
    let list: &'static [KanjiOption] = match pair {
        ("ア", "ン") => &[
            k!("杏", "Apricot", "あんず・愛らしさ", Nature),
            k!("安", "Peace / Safe", "やすらぎ・安心", Fortune),
            k!("愛", "Love", "愛・いつくしみ", Popular),
        ],
        ("イ", "ン") => &[
            k!("韻", "Harmony / Echo", "美しい響き", Nature),
            k!("印", "Seal / Mark", "しるし・証", Popular),
        ],
        ("エ", "ン") => &[
            k!("縁", "Destiny / Bond", "ご縁・結びつき", Fortune),
            k!("円", "Circle / Harmony", "円満・調和", Popular),
            k!("苑", "Garden", "美しい庭園", Nature),
        ],
        ("オ", "ン") => &[
            k!("音", "Sound / Melody", "音色・響き", Nature),
            k!("温", "Warmth", "あたたかさ", Fortune),
        ],
        ("カ", "イ") => &[
            k!("海", "Ocean", "海・広大さ", Nature),
            k!("快", "Cheerful", "快活・さわやか", Strength),
            k!("開", "Open / Bloom", "開運・切り拓く", Fortune),
        ],
        ("カ", "ン") => &[
            k!("寛", "Generous", "おおらか・寛大", Fortune),
            k!("歓", "Joy", "よろこび", Popular),
            k!("冠", "Crown", "栄冠・頂点", Strength),
        ],
        ("ケ", "イ") => &[
            k!("慶", "Celebration", "慶び・祝福", Fortune),
            k!("恵", "Blessing", "めぐみ・慈しみ", Popular),
            k!("景", "Scenery / Light", "美しい景色", Nature),
            k!("敬", "Respect", "敬意・誠実", Strength),
        ],
        ("ケ", "ン") => &[
            k!("健", "Healthy / Strong", "すこやか・健勝", Strength),
            k!("賢", "Wise", "かしこい・知恵", Popular),
            k!("謙", "Humble", "謙虚・奥ゆかしさ", Fortune),
        ],
        ("コ", "ウ") => &[
            k!("光", "Light", "光・希望", Nature),
            k!("幸", "Happiness", "しあわせ・幸運", Fortune),
            k!("翔", "Soar", "大空へ羽ばたく", Strength),
            k!("煌", "Brilliance", "きらめき", Popular),
        ],
        ("サ", "ン") => &[
            k!("燦", "Brilliant", "きらびやか・輝き", Nature),
            k!("山", "Mountain", "山・揺るぎない心", Strength),
        ],
        ("シ", "ン") => &[
            k!("真", "Truth", "まこと・純粋", Popular),
            k!("心", "Heart / Spirit", "こころ・優しさ", Fortune),
            k!("信", "Trust", "信頼・誠実", Strength),
            k!("森", "Forest", "深い森・自然", Nature),
        ],
        ("ジ", "ン") => &[
            k!("仁", "Benevolence", "思いやり・仁愛", Fortune),
            k!("迅", "Swift", "はやて・俊敏", Strength),
        ],
        ("ショ", "ン") | ("ショ", "ウ") => &[
            k!("翔", "Soar", "大空へ翔ける", Strength),
            k!("祥", "Auspicious", "めでたい・吉祥", Fortune),
            k!("星", "Star", "星・輝き", Nature),
        ],
        ("セ", "イ") => &[
            k!("星", "Star", "星・輝き", Nature),
            k!("誠", "Sincerity", "まこと・誠実", Strength),
            k!("聖", "Noble / Pure", "気高さ・清らかさ", Fortune),
        ],
        ("セ", "ン") => &[
            k!("千", "Thousand", "豊かな実り", Fortune),
            k!("泉", "Spring / Fountain", "清らかな泉", Nature),
        ],
        ("ソ", "ン") => &[
            k!("尊", "Noble / Precious", "尊さ・敬愛", Fortune),
            k!("存", "Exist / Keep", "確かな存在", Popular),
        ],
        ("ダ", "ン") => &[
            k!("暖", "Warmth", "あたたかさ", Fortune),
            k!("弾", "Lively / Bounce", "はずむ心", Strength),
        ],
        ("テ", "ン") => &[
            k!("天", "Heaven / Sky", "大空・天の恵み", Nature),
            k!("典", "Grace / Classic", "気品・正しさ", Popular),
        ],
        ("ナ", "ン") => &[
            k!("南", "South / Warm", "南風・あたたかさ", Nature),
            k!("楠", "Camphor Tree", "大樹・力強さ", Strength),
        ],
        ("ハ", "ン") => &[
            k!("帆", "Sail", "順風満帆", Fortune),
            k!("繁", "Prosperity", "繁栄・豊かさ", Popular),
        ],
        ("バ", "ン") => &[
            k!("万", "Ten Thousand", "万福・無限", Fortune),
            k!("絆", "Bond", "きずな・結びつき", Popular),
        ],
        ("ビ", "ン") => &[
            k!("敏", "Sharp / Agile", "聡明・機敏", Strength),
            k!("彬", "Refined", "品格・美しさ", Popular),
        ],
        ("ベ", "ン") => &[
            k!("勉", "Diligence", "努力・向上心", Strength),
            k!("紅", "Crimson", "くれない・華やか", Nature),
        ],
        ("マ", "イ") => &[
            k!("舞", "Dance", "優雅な舞", Nature),
            k!("真", "Truth", "まこと・純粋", Popular),
        ],
        ("マ", "ン") => &[
            k!("満", "Fulfillment", "満ち足りる・円満", Fortune),
            k!("万", "Abundance", "万福・豊かさ", Popular),
        ],
        ("ミ", "ン") => &[
            k!("明", "Bright", "明るさ・希望", Popular),
            k!("民", "Harmony / People", "人々との調和", Fortune),
        ],
        ("メ", "イ") => &[
            k!("明", "Bright", "明るい未来", Popular),
            k!("芽", "Sprout", "新しい芽吹き", Nature),
            k!("恵", "Blessing", "めぐみ", Fortune),
        ],
        ("ラ", "イ") => &[
            k!("来", "Future / Come", "未来・福が来る", Fortune),
            k!("雷", "Thunder", "力強さ・閃き", Strength),
        ],
        ("ラ", "ン") => &[
            k!("蘭", "Orchid", "気品ある蘭の花", Nature),
            k!("藍", "Indigo", "日本の伝統色・藍", Popular),
            k!("嵐", "Storm / Wind", "力強い風", Strength),
        ],
        ("リ", "ク") => &[
            k!("陸", "Land / Earth", "大地・安定", Strength),
            k!("凛", "Dignified", "凛とした美しさ", Popular),
        ],
        ("リ", "ン") => &[
            k!("凛", "Dignified", "凛々しさ", Popular),
            k!("鈴", "Bell", "澄んだ音色", Fortune),
            k!("林", "Woods", "穏やかな林", Nature),
        ],
        ("ル", "イ") => &[
            k!("瑠", "Lapis Lazuli", "美しい宝石", Nature),
            k!("類", "Kindred / Bond", "仲間・調和", Popular),
        ],
        ("レ", "イ") => &[
            k!("麗", "Graceful", "麗しさ・美", Nature),
            k!("怜", "Wise / Clear", "澄んだ知性", Popular),
            k!("礼", "Courtesy", "礼節・敬意", Fortune),
            k!("令", "Noble / Good", "麗しく良い", Strength),
        ],
        ("レ", "ン") => &[
            k!("蓮", "Lotus", "清らかな蓮の花", Nature),
            k!("廉", "Integrity", "清廉・潔さ", Strength),
            k!("恋", "Affection", "愛しさ・ときめき", Popular),
        ],
        ("ロ", "ン") => &[
            k!("龍", "Dragon", "昇り龍・成功", Strength),
            k!("朗", "Cheerful", "朗らか・明るさ", Fortune),
        ],
        _ => return None,
    };
    Some(list)
}

/// 単一モーラに対するポジティブ当て字漢字候補を返す
pub fn lookup_mora_kanji(mora: &str) -> &'static [KanjiOption] {
    use AtejiTheme::*;
    match mora {
        // ア行
        "ア" | "ァ" => &[
            k!("愛", "Love", "愛・いつくしみ", Fortune),
            k!("亜", "Asia / Next", "アジア・広がり", Popular),
            k!("彩", "Vivid Color", "彩り・美しさ", Nature),
            k!("明", "Bright", "明るさ・希望", Strength),
        ],
        "イ" | "ィ" => &[
            k!("伊", "Graceful", "気品・美しさ", Popular),
            k!("依", "Trust", "よりどころ・信頼", Fortune),
            k!("泉", "Fountain", "清らかな泉", Nature),
            k!("勇", "Courage", "勇気・力強さ", Strength),
        ],
        "ウ" | "ゥ" => &[
            k!("羽", "Feather / Wing", "羽ばたき・自由", Nature),
            k!("宇", "Universe", "広大な宇宙", Strength),
            k!("優", "Gentle", "優しさ・上品", Fortune),
            k!("海", "Ocean", "海・広大さ", Popular),
        ],
        "エ" | "ェ" => &[
            k!("恵", "Blessing", "めぐみ・優しさ", Fortune),
            k!("絵", "Art / Picture", "美しい絵画", Nature),
            k!("栄", "Prosperity", "栄光・繁栄", Strength),
            k!("映", "Shine", "輝き・映える", Popular),
        ],
        "オ" | "ォ" => &[
            k!("央", "Center", "中心・輝き", Popular),
            k!("桜", "Cherry Blossom", "桜・日本の美", Nature),
            k!("雄", "Heroic", "雄大・力強さ", Strength),
            k!("音", "Melody", "美しい音色", Fortune),
        ],
        // カ行
        "カ" => &[
            k!("華", "Flower / Splendor", "華やかさ・花", Nature),
            k!("嘉", "Auspicious", "めでたい・喜び", Fortune),
            k!("佳", "Excellent", "美しさ・素晴らしさ", Popular),
            k!("翔", "Soar", "大空へ羽ばたく", Strength),
        ],
        "キ" => &[
            k!("希", "Hope", "希望・願い", Fortune),
            k!("輝", "Radiance", "輝き・光", Strength),
            k!("樹", "Tree", "大樹・生命力", Nature),
            k!("貴", "Precious", "気高さ・尊さ", Popular),
        ],
        "ク" => &[
            k!("久", "Eternal", "永遠・長寿", Fortune),
            k!("空", "Sky", "澄み渡る空", Nature),
            k!("紅", "Crimson", "くれない・情熱", Popular),
            k!("駆", "Dash / Gallop", "力強く駆ける", Strength),
        ],
        "ケ" => &[
            k!("恵", "Blessing", "めぐみ・慈しみ", Fortune),
            k!("慶", "Joy / Celebrate", "慶び・祝福", Popular),
            k!("景", "Bright View", "美しい景色", Nature),
            k!("健", "Strong", "健やか・力強い", Strength),
        ],
        "コ" => &[
            k!("心", "Heart", "こころ・優しさ", Fortune),
            k!("湖", "Lake", "静かで美しい湖", Nature),
            k!("虎", "Tiger", "勇猛・力強さ", Strength),
            k!("幸", "Happiness", "しあわせ", Popular),
        ],
        // サ行
        "サ" => &[
            k!("咲", "Bloom", "花が咲く・笑顔", Nature),
            k!("幸", "Happiness", "しあわせ・幸運", Fortune),
            k!("彩", "Color", "鮮やかな彩り", Popular),
            k!("颯", "Swift Wind", "颯爽・爽やか", Strength),
        ],
        "シ" => &[
            k!("詩", "Poetry", "美しい詩・感性", Nature),
            k!("志", "Ambition", "高い志・信念", Strength),
            k!("紫", "Violet", "高貴な紫", Popular),
            k!("幸", "Fortune", "しあわせ", Fortune),
        ],
        "ス" => &[
            k!("寿", "Longevity", "ことぶき・長寿", Fortune),
            k!("澄", "Clear / Pure", "澄んだ心", Nature),
            k!("鈴", "Bell", "美しい鈴の音", Popular),
            k!("駿", "Swift", "俊敏・優れる", Strength),
        ],
        "セ" => &[
            k!("星", "Star", "輝く星", Nature),
            k!("聖", "Noble / Pure", "清らか・気高い", Fortune),
            k!("世", "World", "世界・時代", Popular),
            k!("誠", "Sincerity", "誠実・真実", Strength),
        ],
        "ソ" => &[
            k!("想", "Thought / Love", "思いやり・願い", Fortune),
            k!("空", "Sky", "広い空・自由", Nature),
            k!("蒼", "Deep Blue", "蒼い海と空", Popular),
            k!("壮", "Grand", "壮大・力強さ", Strength),
        ],
        // タ行
        "タ" => &[
            k!("太", "Grand / Generous", "おおらか・立派", Strength),
            k!("多", "Abundant", "豊かな恵み", Fortune),
            k!("汰", "Clear / Pure", "清らかさ", Popular),
            k!("大", "Great", "大らか・大成", Nature),
        ],
        "チ" | "ティ" => &[
            k!("千", "Thousand", "豊かな実り", Fortune),
            k!("知", "Wisdom", "知恵・聡明", Popular),
            k!("智", "Intelligence", "深い知性", Strength),
            k!("茅", "Nature / Field", "自然の恵み", Nature),
        ],
        "ツ" => &[
            k!("月", "Moon", "美しい月", Nature),
            k!("翼", "Wings", "未来への翼", Strength),
            k!("都", "Graceful City", "みやこ・雅", Popular),
            k!("津", "Harbor", "豊かな集い", Fortune),
        ],
        "テ" => &[
            k!("天", "Heaven / Sky", "天の恵み・大空", Nature),
            k!("照", "Shine", "明るく照らす", Fortune),
            k!("輝", "Radiance", "輝き", Strength),
            k!("哲", "Philosophy", "深い知恵", Popular),
        ],
        "ト" => &[
            k!("斗", "Big Dipper", "北斗の星・大きな器", Nature),
            k!("翔", "Soar", "大空へ羽ばたく", Strength),
            k!("登", "Ascend", "上昇・成功", Fortune),
            k!("都", "Refined", "雅やか", Popular),
        ],
        // ナ行
        "ナ" => &[
            k!("菜", "Blossom / Greens", "可憐な花・自然", Nature),
            k!("奈", "Grace", "穏やか・美しい響き", Popular),
            k!("和", "Harmony", "なごみ・平和", Fortune),
            k!("夏", "Summer", "太陽・活気", Strength),
        ],
        "ニ" => &[
            k!("仁", "Benevolence", "思いやり・仁愛", Fortune),
            k!("虹", "Rainbow", "希望の虹", Nature),
            k!("丹", "Sincere / Red", "まごころ", Popular),
            k!("日", "Sun", "太陽・明るい光", Strength),
        ],
        "ヌ" => &[
            k!("温", "Warmth", "ぬくもり", Fortune),
            k!("布", "Silk / Cloth", "織りなす美", Popular),
        ],
        "ネ" => &[
            k!("音", "Sound / Melody", "美しい音色", Nature),
            k!("寧", "Peaceful", "やすらか・丁寧", Fortune),
            k!("根", "Root", "揺るぎない根", Strength),
        ],
        "ノ" => &[
            k!("乃", "Graceful", "しなやかさ", Popular),
            k!("野", "Field", "広大な自然", Nature),
            k!("希", "Hope", "のぞみ・希望", Fortune),
            k!("昇", "Rise", "昇る太陽", Strength),
        ],
        // ハ行
        "ハ" => &[
            k!("葉", "Leaf", "若葉・生命力", Nature),
            k!("羽", "Wing", "軽やかな羽ばたき", Popular),
            k!("晴", "Sunny / Clear", "晴れやか", Fortune),
            k!("覇", "Champion", "力強さ・リーダー", Strength),
        ],
        "ヒ" => &[
            k!("陽", "Sunlight", "あたたかな太陽", Nature),
            k!("妃", "Princess", "気品・美しさ", Popular),
            k!("光", "Light", "希望の光", Fortune),
            k!("飛", "Fly / Leap", "飛躍・挑戦", Strength),
        ],
        "フ" | "ファ" | "フィ" | "フェ" | "フォ" => &[
            k!("風", "Wind", "爽やかな風", Nature),
            k!("福", "Good Fortune", "幸福・招福", Fortune),
            k!("楓", "Maple", "美しい紅葉", Popular),
            k!("富", "Wealth / Rich", "豊かさ", Strength),
        ],
        "ヘ" => &[
            k!("平", "Peace", "平和・穏やか", Fortune),
            k!("碧", "Emerald / Blue", "碧い海と宝石", Nature),
            k!("兵", "Warrior", "力強さ", Strength),
        ],
        "ホ" => &[
            k!("帆", "Sail", "順風満帆", Fortune),
            k!("星", "Star", "輝く星", Nature),
            k!("穂", "Ear of Grain", "豊かな実り", Popular),
            k!("歩", "Step Forward", "着実な前進", Strength),
        ],
        // マ行
        "マ" => &[
            k!("真", "Truth / Pure", "まこと・純粋", Popular),
            k!("舞", "Dance", "美しい舞", Nature),
            k!("愛", "Love", "まな・深い愛", Fortune),
            k!("勝", "Victory", "勝利・力強さ", Strength),
        ],
        "ミ" => &[
            k!("美", "Beauty", "美しさ", Nature),
            k!("海", "Ocean", "海・広大さ", Popular),
            k!("実", "Fruit / Truth", "実り・誠実", Fortune),
            k!("光", "Light", "光り輝く", Strength),
        ],
        "ム" => &[
            k!("夢", "Dream", "夢・希望", Fortune),
            k!("武", "Samurai / Brave", "勇ましさ・武道", Strength),
            k!("睦", "Harmony", "むつまじい・仲良し", Popular),
            k!("霧", "Mist", "幻想的な自然", Nature),
        ],
        "メ" => &[
            k!("芽", "Sprout", "新しい命・成長", Nature),
            k!("恵", "Blessing", "めぐみ・優しさ", Fortune),
            k!("明", "Bright", "明るい光", Popular),
            k!("愛", "Love", "めぐむ・愛", Strength),
        ],
        "モ" => &[
            k!("萌", "Bloom / Sprout", "芽吹き・生命力", Nature),
            k!("桃", "Peach Blossom", "桃の花・魔除け", Fortune),
            k!("百", "Hundred / Many", "豊かな恵み", Popular),
            k!("守", "Protect", "守り抜く強さ", Strength),
        ],
        // ヤ行
        "ヤ" | "ャ" => &[
            k!("弥", "Ever-growing", "ますます栄える", Fortune),
            k!("也", "Graceful", "おおらか", Popular),
            k!("夜", "Starry Night", "静かな夜空", Nature),
            k!("矢", "Arrow", "真っ直ぐな心", Strength),
        ],
        "ユ" | "ュ" => &[
            k!("優", "Gentle / Kind", "優しさ・優れる", Fortune),
            k!("結", "Tie / Bond", "ご縁を結ぶ", Popular),
            k!("柚", "Yuzu Citrus", "爽やかな香り", Nature),
            k!("勇", "Courage", "勇気・勇敢", Strength),
        ],
        "ヨ" | "ョ" => &[
            k!("陽", "Sun", "明るい太陽", Nature),
            k!("世", "World", "豊かな世界", Popular),
            k!("慶", "Joy", "よし・慶び", Fortune),
            k!("誉", "Honor", "ほまれ・栄誉", Strength),
        ],
        // ラ行
        "ラ" => &[
            k!("良", "Good / Fine", "良さ・誠実", Popular),
            k!("蘭", "Orchid", "美しい蘭の花", Nature),
            k!("楽", "Joy / Fun", "楽しさ・音楽", Fortune),
            k!("雷", "Thunder", "力強さ", Strength),
        ],
        "リ" => &[
            k!("莉", "Jasmine", "可憐なジャスミン", Nature),
            k!("理", "Reason / Jewel", "聡明・美しい玉", Popular),
            k!("利", "Prosper", "実り・機転", Fortune),
            k!("龍", "Dragon", "力強い龍", Strength),
        ],
        "ル" => &[
            k!("瑠", "Lapis Lazuli", "美しい瑠璃色", Nature),
            k!("流", "Flow", "しなやかな流れ", Popular),
            k!("留", "Keep / Cherish", "幸せを留める", Fortune),
            k!("龍", "Dragon", "昇り龍", Strength),
        ],
        "レ" => &[
            k!("麗", "Graceful", "麗しさ・美", Nature),
            k!("礼", "Courtesy", "礼節・感謝", Fortune),
            k!("怜", "Wise", "澄んだ知性", Popular),
            k!("烈", "Fierce / Passionate", "情熱・力強さ", Strength),
        ],
        "ロ" => &[
            k!("朗", "Cheerful", "朗らか・明るさ", Fortune),
            k!("路", "Path / Journey", "輝く人生の道", Popular),
            k!("露", "Morning Dew", "清らかな朝露", Nature),
            k!("龍", "Dragon", "昇り龍", Strength),
        ],
        // ワ行・ン
        "ワ" => &[
            k!("和", "Harmony / Japan", "平和・調和・日本", Fortune),
            k!("羽", "Wing", "羽ばたき", Nature),
            k!("輪", "Circle / Ring", "絆の輪", Popular),
        ],
        "ヲ" => &[k!("緒", "Thread / Bond", "ご縁の糸", Fortune)],
        "ン" => &[
            k!("音", "Sound", "美しい響き", Nature),
            k!("運", "Good Luck", "幸運・運気", Fortune),
            k!("温", "Warmth", "あたたかさ", Popular),
            k!("雲", "Cloud", "大空の雲", Strength),
        ],
        // 濁音・半濁音
        "ガ" => &[
            k!("雅", "Elegance", "みやび・気品", Popular),
            k!("賀", "Celebrate", "慶賀・お祝い", Fortune),
            k!("河", "River", "悠々たる大河", Nature),
            k!("剛", "Strong", "剛健・力強さ", Strength),
        ],
        "ギ" => &[
            k!("義", "Justice / Honor", "正義・誠実", Strength),
            k!("輝", "Shine", "輝き", Popular),
            k!("希", "Hope", "希望", Fortune),
        ],
        "グ" => &[
            k!("紅", "Crimson", "鮮やかな紅", Nature),
            k!("久", "Eternal", "永遠", Fortune),
            k!("剛", "Strong", "力強さ", Strength),
        ],
        "ゲ" => &[
            k!("月", "Moon", "美しい月", Nature),
            k!("慶", "Joy", "慶び", Fortune),
            k!("源", "Source", "生命の源", Strength),
        ],
        "ゴ" => &[
            k!("悟", "Enlightenment", "深い知恵", Popular),
            k!("護", "Protect", "守り抜く力", Strength),
            k!("豪", "Grand / Bold", "豪快・立派", Fortune),
        ],
        "ザ" => &[
            k!("桜", "Sakura", "桜の美しさ", Nature),
            k!("幸", "Fortune", "しあわせ", Fortune),
            k!("颯", "Swift Wind", "爽やかな風", Strength),
        ],
        "ジ" | "ジャ" | "ジュ" | "ジェ" | "ジョ" => &[
            k!("慈", "Compassion", "慈愛・優しさ", Fortune),
            k!("寿", "Longevity", "ことぶき・祝福", Popular),
            k!("樹", "Tree", "大樹・成長", Nature),
            k!("城", "Castle", "揺るぎない強さ", Strength),
        ],
        "ズ" => &[
            k!("瑞", "Auspicious", "みずみずしい吉祥", Fortune),
            k!("鈴", "Bell", "美しい鈴の音", Popular),
            k!("澄", "Clear", "澄み渡る心", Nature),
        ],
        "ゼ" => &[
            k!("善", "Goodness", "善意・正しさ", Fortune),
            k!("禅", "Zen", "静かな心・禅", Popular),
            k!("泉", "Fountain", "清らかな泉", Nature),
        ],
        "ゾ" => &[
            k!("蔵", "Treasure", "豊かな宝", Fortune),
            k!("創", "Create", "創造・未来", Strength),
            k!("蒼", "Blue", "深い蒼", Nature),
        ],
        "ダ" => &[
            k!("大", "Great", "おおらか・大成", Strength),
            k!("暖", "Warmth", "あたたかさ", Fortune),
            k!("太", "Grand", "立派・豊か", Popular),
        ],
        "ディ" => &[
            k!("出", "Bloom / Rise", "希望の芽生え", Nature),
            k!("知", "Wisdom", "知性・聡明", Popular),
            k!("義", "Honor", "誠実・誇り", Strength),
        ],
        "デ" => &[
            k!("出", "Rise / Shine", "新たな門出", Fortune),
            k!("照", "Shine", "明るく照らす", Nature),
            k!("伝", "Tradition", "受け継ぐ心", Popular),
        ],
        "ド" => &[
            k!("道", "Way / Path", "志の道", Strength),
            k!("堂", "Majestic", "堂々たる姿", Popular),
            k!("土", "Earth", "豊かな大地", Nature),
        ],
        "バ" => &[
            k!("葉", "Leaf", "若葉・自然", Nature),
            k!("万", "Abundance", "万福・豊かさ", Fortune),
            k!("馬", "Steed", "力強い前進", Strength),
        ],
        "ビ" => &[
            k!("美", "Beauty", "美しさ", Nature),
            k!("微", "Gentle", "ほほえみ", Fortune),
            k!("響", "Resonate", "美しい響き", Popular),
        ],
        "ブ" => &[
            k!("武", "Samurai / Brave", "勇気・武士道", Strength),
            k!("舞", "Dance", "優雅な舞", Nature),
            k!("豊", "Abundant", "豊かな実り", Fortune),
        ],
        "ベ" => &[
            k!("紅", "Crimson", "華やかな紅", Nature),
            k!("倍", "Double Luck", "幸せが倍に", Fortune),
            k!("勉", "Diligence", "向上心", Strength),
        ],
        "ボ" => &[
            k!("望", "Hope", "希望・願い", Fortune),
            k!("穂", "Grain", "豊かな実り", Nature),
            k!("宝", "Treasure", "大切な宝", Popular),
        ],
        "パ" => &[
            k!("波", "Wave", "きらめく波", Nature),
            k!("晴", "Clear Sky", "晴れやか", Fortune),
            k!("覇", "Champion", "力強さ", Strength),
        ],
        "ピ" => &[
            k!("光", "Light", "希望の光", Nature),
            k!("美", "Beauty", "美しさ", Popular),
            k!("響", "Harmony", "響き", Fortune),
        ],
        "プ" => &[
            k!("風", "Wind", "爽やかな風", Nature),
            k!("福", "Fortune", "幸福", Fortune),
            k!("歩", "Forward", "前進", Strength),
        ],
        "ペ" => &[
            k!("平", "Peace", "平和・穏やか", Fortune),
            k!("碧", "Emerald", "美しい碧", Nature),
        ],
        "ポ" => &[
            k!("歩", "Step", "明るい一歩", Popular),
            k!("帆", "Sail", "順風満帆", Fortune),
            k!("星", "Star", "輝く星", Nature),
        ],
        // 拗音
        "キャ" | "キュ" | "キョ" => &[
            k!("京", "Capital / Grace", "みやこ・気品", Popular),
            k!("響", "Resonate", "美しい響き", Nature),
            k!("清", "Pure", "清らかさ", Fortune),
            k!("強", "Strong", "力強さ", Strength),
        ],
        "シャ" | "シュ" | "シェ" | "ショ" => &[
            k!("翔", "Soar", "大空へ翔ける", Strength),
            k!("祥", "Auspicious", "めでたい・吉祥", Fortune),
            k!("珠", "Pearl / Jewel", "美しい真珠", Nature),
            k!("秀", "Excellent", "優れる・才能", Popular),
        ],
        "チャ" | "チュ" | "チェ" | "チョ" => &[
            k!("千", "Thousand", "豊かな実り", Fortune),
            k!("蝶", "Butterfly", "優雅な蝶", Nature),
            k!("忠", "Loyal", "誠実・忠義", Strength),
            k!("智", "Wisdom", "知性", Popular),
        ],
        "ニャ" | "ニュ" | "ニョ" => &[
            k!("仁", "Benevolence", "優しさ・仁愛", Fortune),
            k!("如", "Grace", "穏やか", Popular),
        ],
        "ヒャ" | "ヒュ" | "ヒョ" => &[
            k!("百", "Hundred", "豊かな恵み", Fortune),
            k!("飛", "Leap", "飛躍", Strength),
            k!("陽", "Sun", "太陽", Nature),
        ],
        "ミャ" | "ミュ" | "ミョ" => &[
            k!("美", "Beauty", "美しさ", Nature),
            k!("明", "Bright", "明るさ", Popular),
            k!("妙", "Wondrous", "たえなる美", Fortune),
        ],
        "リャ" | "リュ" | "リョ" => &[
            k!("龍", "Dragon", "昇り龍・成功", Strength),
            k!("涼", "Cool / Clear", "爽やか・涼やか", Nature),
            k!("良", "Good", "誠実・良さ", Fortune),
            k!("亮", "Clear / Bright", "明朗", Popular),
        ],
        "ウィ" | "ウェ" => &[
            k!("恵", "Blessing", "めぐみ", Fortune),
            k!("羽", "Wing", "自由な羽", Nature),
            k!("栄", "Prosperity", "栄光", Strength),
        ],
        _ => &[
            k!("和", "Harmony", "平和・調和", Fortune),
            k!("愛", "Love", "愛", Popular),
            k!("光", "Light", "光", Nature),
        ],
    }
}
