//! Sistema completo dei kana: base, dakuten, handakuten, yōon, kana piccoli,
//! sokuon, vocali lunghe e suoni estesi per i prestiti linguistici.
//!
//! Le combinazioni NON sono generate come tutte le possibilità teoriche: solo le
//! combinazioni didatticamente rilevanti (tabella standard yōon, dakuten,
//! handakuten, suoni estesi del katakana) vengono definite, e diventano
//! disponibili dinamicamente quando entrambi i componenti sono stati imparati.

use serde::{Deserialize, Serialize};

/// (carattere hiragana, romaji, riga)
pub const HIRAGANA_BASE: &[(&str, &str, &str)] = &[
    ("あ", "a", "a"), ("い", "i", "a"), ("う", "u", "a"), ("え", "e", "a"), ("お", "o", "a"),
    ("か", "ka", "ka"), ("き", "ki", "ka"), ("く", "ku", "ka"), ("け", "ke", "ka"), ("こ", "ko", "ka"),
    ("さ", "sa", "sa"), ("し", "shi", "sa"), ("す", "su", "sa"), ("せ", "se", "sa"), ("そ", "so", "sa"),
    ("た", "ta", "ta"), ("ち", "chi", "ta"), ("つ", "tsu", "ta"), ("て", "te", "ta"), ("と", "to", "ta"),
    ("な", "na", "na"), ("に", "ni", "na"), ("ぬ", "nu", "na"), ("ね", "ne", "na"), ("の", "no", "na"),
    ("は", "ha", "ha"), ("ひ", "hi", "ha"), ("ふ", "fu", "ha"), ("へ", "he", "ha"), ("ほ", "ho", "ha"),
    ("ま", "ma", "ma"), ("み", "mi", "ma"), ("む", "mu", "ma"), ("め", "me", "ma"), ("も", "mo", "ma"),
    ("や", "ya", "ya"), ("ゆ", "yu", "ya"), ("よ", "yo", "ya"),
    ("ら", "ra", "ra"), ("り", "ri", "ra"), ("る", "ru", "ra"), ("れ", "re", "ra"), ("ろ", "ro", "ra"),
    ("わ", "wa", "wa"), ("を", "wo", "wa"), ("ん", "n", "n"),
];

/// (carattere katakana, romaji, riga)
pub const KATAKANA_BASE: &[(&str, &str, &str)] = &[
    ("ア", "a", "a"), ("イ", "i", "a"), ("ウ", "u", "a"), ("エ", "e", "a"), ("オ", "o", "a"),
    ("カ", "ka", "ka"), ("キ", "ki", "ka"), ("ク", "ku", "ka"), ("ケ", "ke", "ka"), ("コ", "ko", "ka"),
    ("サ", "sa", "sa"), ("シ", "shi", "sa"), ("ス", "su", "sa"), ("セ", "se", "sa"), ("ソ", "so", "sa"),
    ("タ", "ta", "ta"), ("チ", "chi", "ta"), ("ツ", "tsu", "ta"), ("テ", "te", "ta"), ("ト", "to", "ta"),
    ("ナ", "na", "na"), ("ニ", "ni", "na"), ("ヌ", "nu", "na"), ("ネ", "ne", "na"), ("ノ", "no", "na"),
    ("ハ", "ha", "ha"), ("ヒ", "hi", "ha"), ("フ", "fu", "ha"), ("ヘ", "he", "ha"), ("ホ", "ho", "ha"),
    ("マ", "ma", "ma"), ("ミ", "mi", "ma"), ("ム", "mu", "ma"), ("メ", "me", "ma"), ("モ", "mo", "ma"),
    ("ヤ", "ya", "ya"), ("ユ", "yu", "ya"), ("ヨ", "yo", "ya"),
    ("ラ", "ra", "ra"), ("リ", "ri", "ra"), ("ル", "ru", "ra"), ("レ", "re", "ra"), ("ロ", "ro", "ra"),
    ("ワ", "wa", "wa"), ("ヲ", "wo", "wa"), ("ン", "n", "n"),
];

/// Kana piccoli insegnati come componenti-carta.
pub const SMALL_HIRAGANA: &[(&str, &str)] = &[("ゃ", "ya"), ("ゅ", "yu"), ("ょ", "yo"), ("っ", "tsu")];
pub const SMALL_KATAKANA: &[(&str, &str)] = &[("ャ", "ya"), ("ュ", "yu"), ("ョ", "yo"), ("ッ", "tsu")];

/// Vocali piccole per i suoni estesi del katakana (disponibili automaticamente).
pub const SMALL_VOWEL_KATAKANA: &[(&str, &str)] = &[("ァ", "a"), ("ィ", "i"), ("ゥ", "u"), ("ェ", "e"), ("ォ", "o")];

pub const DAKUTEN: &str = "゛";
pub const HANDAKUTEN: &str = "゜";
pub const DAKUTEN_KATA: &str = "゛";
pub const HANDAKUTEN_KATA: &str = "゜";
pub const CHOONPU: &str = "ー";

/// Descrizione di un componente kana usato dal seeding.
#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub script: String,
    pub char: String,
    pub romaji: String,
    /// base | small | diacritic | dakuten | handakuten | small_vowel | sokuon
    pub kind: String,
    pub base_char: String,
    pub row: String,
    pub is_card: bool,
    pub unlocked_by_default: bool,
    pub sort_order: i64,
}

/// Definizione di una combinazione kana.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComboDef {
    pub script: String,
    pub base_char: String,
    pub base_romaji: String,
    pub small_char: String,
    pub small_romaji: String,
    pub result: String,
    pub romaji: String,
    /// yoon | dakuten | handakuten | foreign
    pub kind: String,
    pub sort_order: i64,
}

impl ComboDef {
    pub fn base_is_card(&self) -> bool {
        // I kana derivati (が, ヴ...) e i kana base sono carte; i diacritici no.
        self.small_char != DAKUTEN && self.small_char != HANDAKUTEN
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum KanaErrorKind {
    Correct,
    BaseKana,
    SmallKana,
    Combination,
    Pronunciation,
    Recognition,
    WrongKana,
    InvalidRomaji,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct KanaDiagnosis {
    pub correct: bool,
    pub error_kind: KanaErrorKind,
    pub responsible_component: String,
    pub expected_romaji: String,
    pub given_romaji: String,
    pub explanation_it: String,
    pub review_targets: Vec<String>,
}

fn dakuten_pairs(script: &str) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    // (base_char, base_romaji, derived_char, derived_romaji)
    if script == "hiragana" {
        vec![
            ("か", "ka", "が", "ga"), ("き", "ki", "ぎ", "gi"), ("く", "ku", "ぐ", "gu"), ("け", "ke", "げ", "ge"), ("こ", "ko", "ご", "go"),
            ("さ", "sa", "ざ", "za"), ("し", "shi", "じ", "ji"), ("す", "su", "ず", "zu"), ("せ", "se", "ぜ", "ze"), ("そ", "so", "ぞ", "zo"),
            ("た", "ta", "だ", "da"), ("ち", "chi", "ぢ", "ji"), ("つ", "tsu", "づ", "zu"), ("て", "te", "で", "de"), ("と", "to", "ど", "do"),
            ("は", "ha", "ば", "ba"), ("ひ", "hi", "び", "bi"), ("ふ", "fu", "ぶ", "bu"), ("へ", "he", "べ", "be"), ("ほ", "ho", "ぼ", "bo"),
        ]
    } else {
        vec![
            ("カ", "ka", "ガ", "ga"), ("キ", "ki", "ギ", "gi"), ("ク", "ku", "グ", "gu"), ("ケ", "ke", "ゲ", "ge"), ("コ", "ko", "ゴ", "go"),
            ("サ", "sa", "ザ", "za"), ("シ", "shi", "ジ", "ji"), ("ス", "su", "ズ", "zu"), ("セ", "se", "ゼ", "ze"), ("ソ", "so", "ゾ", "zo"),
            ("タ", "ta", "ダ", "da"), ("チ", "chi", "ヂ", "ji"), ("ツ", "tsu", "ヅ", "zu"), ("テ", "te", "デ", "de"), ("ト", "to", "ド", "do"),
            ("ハ", "ha", "バ", "ba"), ("ヒ", "hi", "ビ", "bi"), ("フ", "fu", "ブ", "bu"), ("ヘ", "he", "ベ", "be"), ("ホ", "ho", "ボ", "bo"),
            ("ウ", "u", "ヴ", "vu"),
        ]
    }
}

fn handakuten_pairs(script: &str) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    if script == "hiragana" {
        vec![("は", "ha", "ぱ", "pa"), ("ひ", "hi", "ぴ", "pi"), ("ふ", "fu", "ぷ", "pu"), ("へ", "he", "ぺ", "pe"), ("ほ", "ho", "ぽ", "po")]
    } else {
        vec![("ハ", "ha", "パ", "pa"), ("ヒ", "hi", "ピ", "pi"), ("フ", "fu", "プ", "pu"), ("ヘ", "he", "ペ", "pe"), ("ホ", "ho", "ポ", "po")]
    }
}

fn yoon_bases(script: &str) -> Vec<(&'static str, &'static str)> {
    if script == "hiragana" {
        vec![("き", "ki"), ("し", "shi"), ("ち", "chi"), ("に", "ni"), ("ひ", "hi"), ("み", "mi"), ("り", "ri"), ("ぎ", "gi"), ("じ", "ji"), ("び", "bi"), ("ぴ", "pi")]
    } else {
        vec![("キ", "ki"), ("シ", "shi"), ("チ", "chi"), ("ニ", "ni"), ("ヒ", "hi"), ("ミ", "mi"), ("リ", "ri"), ("ギ", "gi"), ("ジ", "ji"), ("ビ", "bi"), ("ピ", "pi")]
    }
}

fn yoon_small(script: &str) -> [(&'static str, &'static str, &'static str); 3] {
    if script == "hiragana" {
        [("ゃ", "ya", "a"), ("ゅ", "yu", "u"), ("ょ", "yo", "o")]
    } else {
        [("ャ", "ya", "a"), ("ュ", "yu", "u"), ("ョ", "yo", "o")]
    }
}

fn yoon_romaji(base_romaji: &str, vowel: &str) -> String {
    let stem = base_romaji.trim_end_matches('i');
    match (stem, vowel) {
        ("sh", "a") => "sha".into(),
        ("sh", "u") => "shu".into(),
        ("sh", "o") => "sho".into(),
        ("ch", "a") => "cha".into(),
        ("ch", "u") => "chu".into(),
        ("ch", "o") => "cho".into(),
        ("j", "a") => "ja".into(),
        ("j", "u") => "ju".into(),
        ("j", "o") => "jo".into(),
        _ => format!("{stem}y{vowel}"),
    }
}

/// Genera tutte le definizioni dei componenti kana (senza duplicati).
pub fn component_defs() -> Vec<ComponentDef> {
    let mut defs: Vec<ComponentDef> = Vec::new();
    let mut sort = 0i64;
    for (script, table) in [("hiragana", HIRAGANA_BASE), ("katakana", KATAKANA_BASE)] {
        for (ch, romaji, row) in table {
            defs.push(ComponentDef {
                script: script.into(),
                char: ch.to_string(),
                romaji: romaji.to_string(),
                kind: "base".into(),
                base_char: String::new(),
                row: row.to_string(),
                is_card: true,
                unlocked_by_default: false,
                sort_order: sort,
            });
            sort += 1;
        }
        let smalls = if script == "hiragana" { SMALL_HIRAGANA } else { SMALL_KATAKANA };
        for (ch, romaji) in smalls {
            let kind = if *ch == "っ" || *ch == "ッ" { "sokuon" } else { "small" };
            defs.push(ComponentDef {
                script: script.into(),
                char: ch.to_string(),
                romaji: romaji.to_string(),
                kind: kind.into(),
                base_char: String::new(),
                row: "small".into(),
                is_card: true,
                unlocked_by_default: false,
                sort_order: 200 + if script == "hiragana" { 0 } else { 10 },
            });
        }
        // Marcatori diacritici: disponibili automaticamente, non sono carte.
        for (ch, kind) in [(DAKUTEN, "diacritic"), (HANDAKUTEN, "diacritic")] {
            let ch_s = if script == "katakana" && ch == DAKUTEN { DAKUTEN_KATA } else if script == "katakana" { HANDAKUTEN_KATA } else { ch };
            defs.push(ComponentDef {
                script: script.into(),
                char: ch_s.to_string(),
                romaji: if kind == "diacritic" && ch == DAKUTEN { "dakuten" } else { "handakuten" }.into(),
                kind: kind.into(),
                base_char: String::new(),
                row: "diacritic".into(),
                is_card: false,
                unlocked_by_default: true,
                sort_order: 210,
            });
        }
        // Derivati da dakuten / handakuten: componenti con carta propria nella combinazione.
        for (base, base_r, derived, derived_r) in dakuten_pairs(script).into_iter().chain(handakuten_pairs(script)) {
            let is_handaku = matches!(base, "は" | "ハ" | "ひ" | "ヒ" | "ふ" | "フ" | "へ" | "ヘ" | "ほ" | "ホ");
            defs.push(ComponentDef {
                script: script.into(),
                char: derived.to_string(),
                romaji: derived_r.to_string(),
                kind: if is_handaku { "handakuten" } else { "dakuten" }.into(),
                base_char: base.to_string(),
                row: format!("derived:{base_r}"),
                is_card: false,
                unlocked_by_default: false,
                sort_order: 300,
            });
        }
    }
    // Vocali piccole katakana: componenti automatici per i suoni estesi.
    for (ch, romaji) in SMALL_VOWEL_KATAKANA {
        defs.push(ComponentDef {
            script: "katakana".into(),
            char: ch.to_string(),
            romaji: romaji.to_string(),
            kind: "small_vowel".into(),
            base_char: String::new(),
            row: "small_vowel".into(),
            is_card: false,
            unlocked_by_default: true,
            sort_order: 310,
        });
    }
    defs
}

/// Genera le combinazioni didatticamente rilevanti (non tutte quelle teoriche).
pub fn combination_defs() -> Vec<ComboDef> {
    let mut combos = Vec::new();
    for script in ["hiragana", "katakana"] {
        // 1. Dakuten e handakuten: base + segno diacritico.
        for (base, base_r, derived, derived_r) in dakuten_pairs(script) {
            combos.push(ComboDef {
                script: script.into(),
                base_char: base.into(),
                base_romaji: base_r.into(),
                small_char: DAKUTEN.into(),
                small_romaji: "dakuten".into(),
                result: derived.into(),
                romaji: derived_r.into(),
                kind: "dakuten".into(),
                sort_order: 0,
            });
        }
        for (base, base_r, derived, derived_r) in handakuten_pairs(script) {
            combos.push(ComboDef {
                script: script.into(),
                base_char: base.into(),
                base_romaji: base_r.into(),
                small_char: HANDAKUTEN.into(),
                small_romaji: "handakuten".into(),
                result: derived.into(),
                romaji: derived_r.into(),
                kind: "handakuten".into(),
                sort_order: 0,
            });
        }
        // 2. Yōon: kana della riga -i + kana piccolo ゃ/ゅ/ょ.
        for (base, base_r) in yoon_bases(script) {
            for (small, small_r, vowel) in yoon_small(script) {
                combos.push(ComboDef {
                    script: script.into(),
                    base_char: base.into(),
                    base_romaji: base_r.into(),
                    small_char: small.into(),
                    small_romaji: small_r.into(),
                    result: format!("{base}{small}"),
                    romaji: yoon_romaji(base_r, vowel),
                    kind: "yoon".into(),
                    sort_order: 0,
                });
            }
        }
    }
    // 3. Suoni estesi del katakana usati nei prestiti linguistici.
    let foreign: &[(&str, &str, &str, &str)] = &[
        ("フ", "ァ", "ファ", "fa"), ("フ", "ィ", "フィ", "fi"), ("フ", "ェ", "フェ", "fe"), ("フ", "ォ", "フォ", "fo"), ("フ", "ュ", "フュ", "fyu"),
        ("ウ", "ィ", "ウィ", "wi"), ("ウ", "ェ", "ウェ", "we"), ("ウ", "ォ", "ウォ", "wo"),
        ("ヴ", "ァ", "ヴァ", "va"), ("ヴ", "ィ", "ヴィ", "vi"), ("ヴ", "ェ", "ヴェ", "ve"), ("ヴ", "ォ", "ヴォ", "vo"),
        ("テ", "ィ", "ティ", "ti"), ("テ", "ュ", "テュ", "tyu"), ("デ", "ィ", "ディ", "di"), ("デ", "ュ", "デュ", "dyu"),
        ("ト", "ゥ", "トゥ", "tu"), ("ド", "ゥ", "ドゥ", "du"),
        ("シ", "ェ", "シェ", "she"), ("ジ", "ェ", "ジェ", "je"), ("チ", "ェ", "チェ", "che"),
        ("ツ", "ァ", "ツァ", "tsa"), ("ツ", "ィ", "ツィ", "tsi"), ("ツ", "ェ", "ツェ", "tse"), ("ツ", "ォ", "ツォ", "tso"),
        ("ク", "ァ", "クァ", "kwa"), ("ク", "ィ", "クィ", "kwi"), ("ク", "ェ", "クェ", "kwe"), ("ク", "ォ", "クォ", "kwo"),
    ];
    for (base, small, result, romaji) in foreign {
        let base_romaji = base_romaji_of(base);
        let small_romaji = SMALL_VOWEL_KATAKANA
            .iter()
            .find(|(c, _)| c == small)
            .map(|(_, r)| r.to_string())
            .unwrap_or_default();
        combos.push(ComboDef {
            script: "katakana".into(),
            base_char: base.to_string(),
            base_romaji,
            small_char: small.to_string(),
            small_romaji,
            result: result.to_string(),
            romaji: romaji.to_string(),
            kind: "foreign".into(),
            sort_order: 0,
        });
    }
    // Ordine stabile e progressivo: dakuten/handakuten prima, poi yōon, poi estesi.
    let kind_rank = |k: &str| match k {
        "dakuten" => 0,
        "handakuten" => 1,
        "yoon" => 2,
        _ => 3,
    };
    combos.sort_by(|a, b| {
        (a.script.as_str(), kind_rank(&a.kind), a.result.clone())
            .cmp(&(b.script.as_str(), kind_rank(&b.kind), b.result.clone()))
    });
    for (i, c) in combos.iter_mut().enumerate() {
        c.sort_order = i as i64;
    }
    combos
}

fn base_romaji_of(char: &str) -> String {
    for (ch, r, _) in KATAKANA_BASE.iter().chain(HIRAGANA_BASE.iter()) {
        if *ch == char {
            return r.to_string();
        }
    }
    match char {
        "ヴ" => "vu".into(),
        _ => String::new(),
    }
}

/// Canonicalizzazione "morbida" del romaji per confronti di pronuncia.
/// Accetta le varianti comuni (sya/sha, si/shi, ti/chi, tu/tsu, hu/fu, zi/ji, ou/oo/o...).
pub fn canonical_romaji(input: &str) -> String {
    let mut s = input.trim().to_lowercase();
    // macron e accenti
    for (from, to) in [("ā", "aa"), ("ī", "ii"), ("ū", "uu"), ("ē", "ee"), ("ō", "ou")] {
        s = s.replace(from, to);
    }
    // rimuove spazi, trattini e apostrofi di separazione (n' resta n)
    s = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '\'' && *c != '’')
        .collect();
    // varianti ortografiche (ordine importante: prima i trigrammi)
    for (from, to) in [
        ("sya", "sha"), ("syu", "shu"), ("syo", "sho"),
        ("zya", "ja"), ("zyu", "ju"), ("zyo", "jo"), ("jya", "ja"), ("jyu", "ju"), ("jyo", "jo"),
        ("tya", "cha"), ("tyu", "chu"), ("tyo", "cho"),
        ("syi", "shi"), ("sye", "she"),
        ("si", "shi"), ("zi", "ji"), ("di", "ji"), ("du", "zu"), ("dzu", "zu"),
        ("ti", "chi"), ("tu", "tsu"), ("hu", "fu"),
        ("wo", "o"),
    ] {
        s = s.replace(from, to);
    }
    // vocali lunghe: ou/oo -> o, uu -> u, aa -> a, ii -> i, ee -> e, ei -> e
    for (from, to) in [("ou", "o"), ("oo", "o"), ("uu", "u"), ("aa", "a"), ("ii", "i"), ("ee", "e"), ("ei", "e")] {
        s = s.replace(from, to);
    }
    s
}

/// Confronta la risposta romaji con una combinazione e identifica il componente responsabile.
pub fn diagnose(combo: &ComboDef, given_romaji: &str, all_combos: &[ComboDef]) -> KanaDiagnosis {
    let given = given_romaji.trim().to_lowercase();
    let given_c = canonical_romaji(&given);
    let expected_c = canonical_romaji(&combo.romaji);

    let base_c = canonical_romaji(&combo.base_romaji);
    let small_c = canonical_romaji(&combo.small_romaji);

    let base_card = format!("{}-{}", combo.script, combo.base_char);
    let small_card = format!("{}-{}", combo.script, combo.small_char);
    let combo_card = format!("{}-{}", combo.script, combo.result);

    if given.is_empty() {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::Recognition,
            responsible_component: "recognition".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: "Nessuna risposta ricevuta: prova a leggere il kana e a scriverne la pronuncia.".into(),
            review_targets: vec![combo_card],
        };
    }

    if given_c == expected_c {
        return KanaDiagnosis {
            correct: true,
            error_kind: KanaErrorKind::Correct,
            responsible_component: "combination".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: format!("Corretto: {} si legge «{}».", combo.result, combo.romaji),
            review_targets: vec![],
        };
    }

    // La risposta non contiene lettere latine valide: problema di riconoscimento.
    if !given.chars().all(|c| c.is_ascii_alphabetic() || c.is_whitespace() || c == '-' || c == '\'') {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::Recognition,
            responsible_component: "recognition".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: "La risposta non è in romaji valido. Scrivi la pronuncia usando lettere latine (es. «kya»).".into(),
            review_targets: vec![combo_card],
        };
    }

    // Il kana grande è stato letto, manca quello piccolo (o viceversa).
    if given_c == base_c && base_c != expected_c {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::SmallKana,
            responsible_component: "small".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: format!(
                "Hai letto il kana grande {} («{}») ma hai ignorato il kana piccolo {}: insieme formano «{}».",
                combo.base_char, combo.base_romaji, combo.small_char, combo.romaji
            ),
            review_targets: vec![small_card, combo_card],
        };
    }
    if given_c == small_c && small_c != expected_c {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::BaseKana,
            responsible_component: "base".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: format!(
                "Hai letto solo il kana piccolo {} («{}»): il suono nasce dall'unione con il kana grande {} («{}»).",
                combo.small_char, combo.small_romaji, combo.base_char, combo.base_romaji
            ),
            review_targets: vec![base_card, combo_card],
        };
    }
    // Se il romaji assomiglia a base+small concatenati ma con un errore di vocale.
    if given_c.starts_with(&base_c) && base_c.len() >= 2 {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::Combination,
            responsible_component: "combination".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given,
            explanation_it: format!(
                "La consonante del kana grande {} è giusta, ma la vocale viene da {}: {} si legge «{}».",
                combo.base_char, combo.small_char, combo.result, combo.romaji
            ),
            review_targets: vec![small_card, combo_card],
        };
    }

    // Confusione con un'altra combinazione che condivide lo stesso kana grande o piccolo.
    let shares_base = all_combos.iter().any(|other| {
        other.script == combo.script
            && other.result != combo.result
            && other.base_char == combo.base_char
            && canonical_romaji(&other.romaji) == given_c
    });
    let shares_small = all_combos.iter().any(|other| {
        other.script == combo.script
            && other.result != combo.result
            && other.small_char == combo.small_char
            && canonical_romaji(&other.romaji) == given_c
    });
    if shares_base {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::SmallKana,
            responsible_component: "small".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given.clone(),
            explanation_it: format!(
                "Hai confuso il kana piccolo: «{}» corrisponde a un'altra combinazione con lo stesso {} ({}). {} si legge «{}».",
                given, combo.base_char, combo.base_char, combo.result, combo.romaji
            ),
            review_targets: vec![small_card, combo_card],
        };
    }
    if shares_small {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::BaseKana,
            responsible_component: "base".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given.clone(),
            explanation_it: format!(
                "Il kana piccolo {} è giusto, ma il kana grande è sbagliato: «{}» non è la lettura di {}.",
                combo.small_char, given, combo.result
            ),
            review_targets: vec![base_card, combo_card],
        };
    }

    // Suoni simili (pronuncia): differenza di una sola consonante "morbida".
    if similar_pronunciation(&given_c, &expected_c) {
        return KanaDiagnosis {
            correct: false,
            error_kind: KanaErrorKind::Pronunciation,
            responsible_component: "pronunciation".into(),
            expected_romaji: combo.romaji.clone(),
            given_romaji: given.clone(),
            explanation_it: format!(
                "Pronuncia imprecisa: «{}» è vicino a «{}», ma {} si legge «{}».",
                given, combo.romaji, combo.result, combo.romaji
            ),
            review_targets: vec![combo_card],
        };
    }

    KanaDiagnosis {
        correct: false,
        error_kind: KanaErrorKind::WrongKana,
        responsible_component: "base".into(),
        expected_romaji: combo.romaji.clone(),
        given_romaji: given,
        explanation_it: format!(
            "«{}» non corrisponde a {}. {} si legge «{}» (da {} «{}» + {} «{}»).",
            combo.romaji, combo.result, combo.result, combo.romaji,
            combo.base_char, combo.base_romaji, combo.small_char, combo.small_romaji
        ),
        review_targets: vec![base_card, small_card, combo_card],
    }
}

fn similar_pronunciation(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let diff = a.chars().zip(b.chars()).filter(|(x, y)| x != y).count();
    diff == 1
}

/// Romaji di un kana base o derivato, usato per generare le risposte attese.
pub fn romaji_for_char(script: &str, ch: &str) -> Option<String> {
    let table = if script == "hiragana" { HIRAGANA_BASE } else { KATAKANA_BASE };
    for (c, r, _) in table {
        if *c == ch {
            return Some(r.to_string());
        }
    }
    for (_, _, derived, r) in dakuten_pairs(script).into_iter().chain(handakuten_pairs(script)) {
        if derived == ch {
            return Some(r.to_string());
        }
    }
    for (c, r) in SMALL_HIRAGANA.iter().chain(SMALL_KATAKANA.iter()) {
        if *c == ch {
            return Some(r.to_string());
        }
    }
    None
}

/// Verifica che un componente sia disponibile: imparato (carta con progresso)
/// oppure automaticamente disponibile (diacritici, vocali piccole).
pub fn component_available(unlocked_by_default: bool, learned: bool) -> bool {
    unlocked_by_default || learned
}

/// Una combinazione è introdotta solo se base e piccolo sono entrambi disponibili.
pub fn combination_eligible(base_available: bool, small_available: bool) -> bool {
    base_available && small_available
}

/// Kana compatibili per l'anteprima delle combinazioni (es. み + ゅ → みゅ).
pub fn preview_combinations_for<'a>(base_char: &str, combos: &'a [ComboDef]) -> Vec<&'a ComboDef> {
    combos.iter().filter(|c| c.base_char == base_char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_tables_have_46_entries_each() {
        assert_eq!(HIRAGANA_BASE.len(), 46);
        assert_eq!(KATAKANA_BASE.len(), 46);
        let unique: std::collections::HashSet<_> = HIRAGANA_BASE.iter().map(|(c, _, _)| *c).collect();
        assert_eq!(unique.len(), 46);
        let unique_k: std::collections::HashSet<_> = KATAKANA_BASE.iter().map(|(c, _, _)| *c).collect();
        assert_eq!(unique_k.len(), 46);
    }

    #[test]
    fn combinations_are_not_all_theoretical_pairs() {
        let combos = combination_defs();
        // 46*46 = 2116 coppie teoriche; qui solo poche centinaia didattiche.
        assert!(combos.len() < 200, "combos={}", combos.len());
        let hira_yoon: Vec<_> = combos
            .iter()
            .filter(|c| c.script == "hiragana" && c.kind == "yoon")
            .collect();
        assert_eq!(hira_yoon.len(), 33);
        let dakuten: Vec<_> = combos
            .iter()
            .filter(|c| c.script == "hiragana" && c.kind == "dakuten")
            .collect();
        assert_eq!(dakuten.len(), 20);
        let handaku: Vec<_> = combos
            .iter()
            .filter(|c| c.script == "hiragana" && c.kind == "handakuten")
            .collect();
        assert_eq!(handaku.len(), 5);
    }

    #[test]
    fn all_combination_results_are_unique_per_script() {
        let combos = combination_defs();
        let mut seen = std::collections::HashSet::new();
        for c in &combos {
            assert!(seen.insert((c.script.clone(), c.result.clone())), "duplicate {}", c.result);
        }
    }

    #[test]
    fn dynamic_eligibility_requires_both_components() {
        assert!(combination_eligible(true, true));
        assert!(!combination_eligible(true, false));
        assert!(!combination_eligible(false, true));
        assert!(component_available(true, false));
        assert!(!component_available(false, false));
    }

    #[test]
    fn diagnose_correct_accepts_variants() {
        let combos = combination_defs();
        let sha = combos.iter().find(|c| c.result == "しゃ").unwrap();
        assert!(diagnose(sha, "sha", &combos).correct);
        assert!(diagnose(sha, "sya", &combos).correct);
        assert!(diagnose(sha, "SHA", &combos).correct);
        let tsu_combo = combos.iter().find(|c| c.result == "ちゃ").unwrap();
        assert!(diagnose(tsu_combo, "tya", &combos).correct);
        assert!(diagnose(tsu_combo, "cha", &combos).correct);
    }

    #[test]
    fn diagnose_identifies_small_kana_error() {
        let combos = combination_defs();
        let kya = combos.iter().find(|c| c.result == "きゃ").unwrap();
        let d = diagnose(kya, "ki", &combos);
        assert!(!d.correct);
        assert_eq!(d.error_kind, KanaErrorKind::SmallKana);
        assert_eq!(d.responsible_component, "small");
        assert!(d.review_targets.iter().any(|t| t.contains("ゃ")));
        // vocale sbagliata del kana piccolo
        let d2 = diagnose(kya, "kyu", &combos);
        assert_eq!(d2.error_kind, KanaErrorKind::SmallKana);
    }

    #[test]
    fn diagnose_identifies_base_kana_error() {
        let combos = combination_defs();
        let kya = combos.iter().find(|c| c.result == "きゃ").unwrap();
        let d = diagnose(kya, "ya", &combos);
        assert_eq!(d.error_kind, KanaErrorKind::BaseKana);
        let d2 = diagnose(kya, "sha", &combos);
        assert_eq!(d2.error_kind, KanaErrorKind::BaseKana);
    }

    #[test]
    fn diagnose_identifies_combination_and_pronunciation() {
        let combos = combination_defs();
        let kya = combos.iter().find(|c| c.result == "きゃ").unwrap();
        let d = diagnose(kya, "kio", &combos);
        assert_eq!(d.error_kind, KanaErrorKind::Combination);
        let d2 = diagnose(kya, "kyi", &combos);
        assert_eq!(d2.error_kind, KanaErrorKind::Pronunciation);
        let d3 = diagnose(kya, "za", &combos);
        assert!(matches!(d3.error_kind, KanaErrorKind::Pronunciation | KanaErrorKind::WrongKana));
    }

    #[test]
    fn diagnose_identifies_recognition_error() {
        let combos = combination_defs();
        let kya = combos.iter().find(|c| c.result == "きゃ").unwrap();
        let d = diagnose(kya, "", &combos);
        assert_eq!(d.error_kind, KanaErrorKind::Recognition);
        let d2 = diagnose(kya, "きゃ", &combos);
        assert_eq!(d2.error_kind, KanaErrorKind::Recognition);
    }

    #[test]
    fn preview_for_mi_contains_myu() {
        let combos = combination_defs();
        let previews = preview_combinations_for("み", &combos);
        assert!(previews.iter().any(|c| c.result == "みゅ"));
    }
}
