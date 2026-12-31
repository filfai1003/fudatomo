//! Writing Practice — conversione romaji → kana e verifica ortografica della risposta.
//!
//! La verifica distingue il riconoscimento semantico dalla precisione ortografica:
//! un errore di scrittura viene registrato come `WritingAttempt` e non azzera la
//! conoscenza del significato (la valutazione SRS viene limitata a "Difficile").

use crate::engines::kana::{
    combination_defs, HANDAKUTEN, HIRAGANA_BASE, KATAKANA_BASE, SMALL_HIRAGANA, SMALL_KATAKANA,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WritingErrorType {
    Empty,
    InvalidRomaji,
    Sokuon,
    SmallKana,
    Dakuten,
    LongVowel,
    ScriptMismatch,
    WrongKana,
    MissingKana,
    ExtraKana,
    WrongKanji,
}

impl WritingErrorType {
    pub fn label_it(&self) -> &'static str {
        match self {
            WritingErrorType::Empty => "Risposta vuota",
            WritingErrorType::InvalidRomaji => "Romaji non valido",
            WritingErrorType::Sokuon => "Sokuon (っ/ッ) errato o mancante",
            WritingErrorType::SmallKana => "Kana piccolo errato (ゃゅょ/ャュョ)",
            WritingErrorType::Dakuten => "Dakuten/handakuten errato (゛/゜)",
            WritingErrorType::LongVowel => "Vocale lunga errata (ー)",
            WritingErrorType::ScriptMismatch => "Alfabeto sbagliato (hiragana/katakana)",
            WritingErrorType::WrongKana => "Kana errato",
            WritingErrorType::MissingKana => "Kana mancante",
            WritingErrorType::ExtraKana => "Kana in più",
            WritingErrorType::WrongKanji => "Kanji errato",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WritingDiff {
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub wrong: Vec<WrongElement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WrongElement {
    pub expected: String,
    pub got: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WritingResult {
    pub correct: bool,
    pub normalized_input: String,
    pub converted_kana: String,
    pub expected: String,
    pub error_types: Vec<WritingErrorType>,
    pub error_labels: Vec<String>,
    pub diff: WritingDiff,
    /// True se l'errore è solo ortografico: il significato resta riconosciuto.
    pub orthographic_only: bool,
    pub semantic_preserved: bool,
    pub matched_variant: bool,
    pub explanation_it: String,
}

fn to_katakana(s: &str) -> String {
    s.chars()
        .map(|c| {
            let code = c as u32;
            if (0x3041..=0x3096).contains(&code) {
                char::from_u32(code + 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

fn is_kana(c: char) -> bool {
    let code = c as u32;
    (0x3040..=0x30FF).contains(&code) || code == 0x31F0 || (0x31F0..=0x31FF).contains(&code)
}

fn is_kanji(c: char) -> bool {
    let code = c as u32;
    (0x4E00..=0x9FFF).contains(&code) || (0x3400..=0x4DBF).contains(&code)
}

fn is_small_kana(c: char) -> bool {
    matches!(c, 'ゃ' | 'ゅ' | 'ょ' | 'っ' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'ャ' | 'ュ' | 'ョ' | 'ッ' | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ゎ' | 'ヮ')
}

fn is_large_of(small: char) -> Option<char> {
    Some(match small {
        'ゃ' => 'や', 'ゅ' => 'ゆ', 'ょ' => 'よ', 'っ' => 'つ',
        'ャ' => 'ヤ', 'ュ' => 'ユ', 'ョ' => 'ヨ', 'ッ' => 'ツ',
        'ぁ' => 'あ', 'ぃ' => 'い', 'ぅ' => 'う', 'ぇ' => 'え', 'ぉ' => 'お',
        'ァ' => 'ア', 'ィ' => 'イ', 'ゥ' => 'ウ', 'ェ' => 'エ', 'ォ' => 'オ',
        _ => return None,
    })
}

fn small_of(large: char) -> Option<char> {
    Some(match large {
        'や' => 'ゃ', 'ゆ' => 'ゅ', 'よ' => 'ょ', 'つ' => 'っ',
        'ヤ' => 'ャ', 'ユ' => 'ュ', 'ヨ' => 'ョ', 'ツ' => 'ッ',
        'あ' => 'ぁ', 'い' => 'ぃ', 'う' => 'ぅ', 'え' => 'ぇ', 'お' => 'ぉ',
        'ア' => 'ァ', 'イ' => 'ィ', 'ウ' => 'ゥ', 'エ' => 'ェ', 'オ' => 'ォ',
        _ => return None,
    })
}

/// Vocale di base di un kana (per riconoscere errori di vocale lunga).
fn vowel_of(c: char) -> Option<char> {
    let hira = if (0x30A1..=0x30F6).contains(&(c as u32)) {
        char::from_u32(c as u32 - 0x60).unwrap_or(c)
    } else {
        c
    };
    Some(match hira {
        'ゃ' | 'ぁ' => 'a',
        'ゅ' | 'ぅ' => 'u',
        'ょ' | 'ぉ' => 'o',
        'ぃ' => 'i',
        'ぇ' => 'e',
        'あ' | 'か' | 'さ' | 'た' | 'な' | 'は' | 'ま' | 'や' | 'ら' | 'わ' | 'が' | 'ざ' | 'だ' | 'ば' | 'ぱ' => 'a',
        'い' | 'き' | 'し' | 'ち' | 'に' | 'ひ' | 'み' | 'り' | 'ぎ' | 'じ' | 'ぢ' | 'び' | 'ぴ' => 'i',
        'う' | 'く' | 'す' | 'つ' | 'ぬ' | 'ふ' | 'む' | 'ゆ' | 'る' | 'ぐ' | 'ず' | 'づ' | 'ぶ' | 'ぷ' | 'ゔ' => 'u',
        'え' | 'け' | 'せ' | 'て' | 'ね' | 'へ' | 'め' | 'れ' | 'げ' | 'ぜ' | 'で' | 'べ' | 'ぺ' => 'e',
        'お' | 'こ' | 'そ' | 'と' | 'の' | 'ほ' | 'も' | 'よ' | 'ろ' | 'を' | 'ご' | 'ぞ' | 'ど' | 'ぼ' | 'ぽ' => 'o',
        'ん' => 'n',
        _ => return None,
    })
}

fn dakuten_base(c: char) -> Option<char> {
    Some(match c {
        'が' => 'か', 'ぎ' => 'き', 'ぐ' => 'く', 'げ' => 'け', 'ご' => 'こ',
        'ざ' => 'さ', 'じ' => 'し', 'ず' => 'す', 'ぜ' => 'せ', 'ぞ' => 'そ',
        'だ' => 'た', 'ぢ' => 'ち', 'づ' => 'つ', 'で' => 'て', 'ど' => 'と',
        'ば' => 'は', 'び' => 'ひ', 'ぶ' => 'ふ', 'べ' => 'へ', 'ぼ' => 'ほ',
        'ぱ' => 'は', 'ぴ' => 'ひ', 'ぷ' => 'ふ', 'ぺ' => 'へ', 'ぽ' => 'ほ',
        'ゔ' => 'う',
        'ガ' => 'カ', 'ギ' => 'キ', 'グ' => 'ク', 'ゲ' => 'ケ', 'ゴ' => 'コ',
        'ザ' => 'サ', 'ジ' => 'シ', 'ズ' => 'ス', 'ゼ' => 'セ', 'ゾ' => 'ソ',
        'ダ' => 'タ', 'ヂ' => 'チ', 'ヅ' => 'ツ', 'デ' => 'テ', 'ド' => 'ト',
        'バ' => 'ハ', 'ビ' => 'ヒ', 'ブ' => 'フ', 'ベ' => 'ヘ', 'ボ' => 'ホ',
        'パ' => 'ハ', 'ピ' => 'ヒ', 'プ' => 'フ', 'ペ' => 'ヘ', 'ポ' => 'ホ',
        'ヴ' => 'ウ',
        _ => return None,
    })
}

/// Tabella romaji → kana per la conversione dell'input.
pub fn kana_table(script: &str) -> Vec<(String, String)> {
    let mut table: Vec<(String, String)> = Vec::new();
    let mut push = |romaji: &str, kana: String| {
        table.push((romaji.to_string(), kana));
    };

    let base = if script == "katakana" { KATAKANA_BASE } else { HIRAGANA_BASE };
    for (ch, romaji, _) in base {
        let kana = (*ch).to_string();
        push(romaji, kana.clone());
        // varianti comuni
        let variants: &[&str] = match *romaji {
            "shi" => &["si"],
            "chi" => &["ti"],
            "tsu" => &["tu"],
            "fu" => &["hu"],
            "wo" => &["o"],
            "n" => &["nn", "n'"],
            _ => &[],
        };
        for v in variants {
            push(v, kana.clone());
        }
    }
    // dakuten / handakuten
    for (base_c, base_r, derived, derived_r) in [
        ("か", "ka", "が", "ga"), ("き", "ki", "ぎ", "gi"), ("く", "ku", "ぐ", "gu"), ("け", "ke", "げ", "ge"), ("こ", "ko", "ご", "go"),
        ("さ", "sa", "ざ", "za"), ("し", "shi", "じ", "ji"), ("す", "su", "ず", "zu"), ("せ", "se", "ぜ", "ze"), ("そ", "so", "ぞ", "zo"),
        ("た", "ta", "だ", "da"), ("ち", "chi", "ぢ", "ji"), ("つ", "tsu", "づ", "zu"), ("て", "te", "で", "de"), ("と", "to", "ど", "do"),
        ("は", "ha", "ば", "ba"), ("ひ", "hi", "び", "bi"), ("ふ", "fu", "ぶ", "bu"), ("へ", "he", "べ", "be"), ("ほ", "ho", "ぼ", "bo"),
        ("は", "ha", "ぱ", "pa"), ("ひ", "hi", "ぴ", "pi"), ("ふ", "fu", "ぷ", "pu"), ("へ", "he", "ぺ", "pe"), ("ほ", "ho", "ぽ", "po"),
        ("う", "u", "ゔ", "vu"),
    ] {
        let _ = (base_c, base_r);
        let kana = match script {
            "katakana" => to_katakana(derived),
            _ => derived.to_string(),
        };
        push(derived_r, kana.clone());
        if derived_r == "ji" {
            push("zi", kana.clone());
            push("di", kana.clone());
        }
        if derived_r == "zu" {
            push("du", kana.clone());
            push("dzu", kana.clone());
        }
    }
    // kana piccoli
    let smalls = if script == "katakana" { SMALL_KATAKANA } else { SMALL_HIRAGANA };
    for (ch, romaji) in smalls {
        let kana = if script == "katakana" { to_katakana(ch) } else { ch.to_string() };
        if *ch == "っ" || *ch == "ッ" {
            push("xtsu", kana.clone());
            push("ltsu", kana);
        } else {
            push(&format!("x{romaji}"), kana.clone());
            push(&format!("l{romaji}"), kana);
        }
    }
    // yōon e suoni estesi
    for combo in combination_defs() {
        if combo.script != script {
            continue;
        }
        if combo.kind == "dakuten" || combo.kind == "handakuten" {
            continue;
        }
        let kana = if script == "katakana" { combo.result.clone() } else { combo.result.clone() };
        push(&combo.romaji, kana.clone());
        // varianti yōon: sya/sha, tya/cha, zya/ja...
        let alt: Option<String> = match combo.romaji.as_str() {
            "sha" => Some("sya".into()),
            "shu" => Some("syu".into()),
            "sho" => Some("syo".into()),
            "cha" => Some("tya".into()),
            "chu" => Some("tyu".into()),
            "cho" => Some("tyo".into()),
            "ja" => Some("zya".into()),
            "ju" => Some("zyu".into()),
            "jo" => Some("zyo".into()),
            "she" => Some("sye".into()),
            "je" => Some("zye".into()),
            "che" => Some("tye".into()),
            _ => None,
        };
        if let Some(a) = alt {
            push(&a, kana);
        }
    }
    // ordina per lunghezza decrescente per il matching greedy
    table.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
    table
}

/// Converte una stringa romaji in kana (hiragana o katakana).
/// Restituisce Err se incontra una sequenza non convertibile.
pub fn romaji_to_kana(input: &str, script: &str) -> Result<String, String> {
    let s: String = input
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let table = kana_table(script);
    let mut out = String::new();
    let bytes: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == '-' || c == 'ー' {
            out.push('ー');
            i += 1;
            continue;
        }
        if !c.is_ascii_alphabetic() && c != '\'' {
            return Err(format!("carattere non romaji: «{c}»"));
        }
        // sokuon: doppia consonante (tranne n)
        if i + 1 < bytes.len() && bytes[i] == bytes[i + 1] && !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'n') {
            out.push(if script == "katakana" { 'ッ' } else { 'っ' });
            i += 1;
            continue;
        }
        if c == 't' && i + 2 < bytes.len() && bytes[i + 1] == 'c' && bytes[i + 2] == 'h' {
            out.push(if script == "katakana" { 'ッ' } else { 'っ' });
            i += 1;
            continue;
        }
        // n davanti a consonante o fine stringa → ん
        if c == 'n' && (i + 1 >= bytes.len() || !matches!(bytes[i + 1], 'a' | 'i' | 'u' | 'e' | 'o' | 'y' | 'n' | '\'')) {
            out.push(if script == "katakana" { 'ン' } else { 'ん' });
            i += 1;
            continue;
        }
        if c == 'n' && i + 1 < bytes.len() && bytes[i + 1] == '\'' {
            out.push(if script == "katakana" { 'ン' } else { 'ん' });
            i += 2;
            continue;
        }
        // matching greedy
        let rest: String = bytes[i..].iter().collect();
        let mut matched = false;
        for (rom, kana) in &table {
            if rest.starts_with(rom.as_str()) {
                // "n" da solo non deve mangiare "na/ni/nu/ne/no/nya..."
                if rom == "n" && rest.len() > 1 && matches!(rest.chars().nth(1), Some('a' | 'i' | 'u' | 'e' | 'o' | 'y')) {
                    continue;
                }
                out.push_str(kana);
                i += rom.chars().count();
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(format!("sequenza romaji non riconosciuta vicino a «{}»", rest.chars().take(4).collect::<String>()));
        }
    }
    Ok(out)
}

/// Normalizza una stringa kana per il confronto: niente spazi, ー coerente.
fn normalize_kana(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '・')
        .collect()
}

/// Confronta due kana considerando equivalenti le varianti valide di vocale lunga
/// (ー / vocale ripetuta / おう・おお / えい・ええ).
fn long_vowel_equivalent(expected: &str, given: &str) -> bool {
    fn to_hiragana_char(c: char) -> char {
        if (0x30A1..=0x30F6).contains(&(c as u32)) {
            char::from_u32(c as u32 - 0x60).unwrap_or(c)
        } else {
            c
        }
    }
    fn vowel_char(v: char, katakana: bool) -> char {
        let h = match v {
            'a' => 'あ',
            'i' => 'い',
            'u' => 'う',
            'e' => 'え',
            _ => 'お',
        };
        if katakana {
            char::from_u32(h as u32 + 0x60).unwrap_or(h)
        } else {
            h
        }
    }
    // Rende esplicita la vocale lunga: ー, おう/おお, えい/ええ diventano la stessa
    // sequenza (es. コーヒー → コオヒイ, がっこう → がっこお).
    fn expand(s: &str) -> String {
        let katakana = s.chars().any(|c| (0x30A1..=0x30F6).contains(&(c as u32)));
        let mut out: Vec<char> = Vec::new();
        let mut prev_vowel: Option<char> = None;
        for c in s.chars() {
            let h = to_hiragana_char(c);
            if c == 'ー' {
                if let Some(v) = prev_vowel {
                    out.push(vowel_char(v, katakana));
                }
                continue;
            }
            if let Some(v) = vowel_of(c) {
                if (v == 'u' && prev_vowel == Some('o')) || (v == 'i' && prev_vowel == Some('e')) {
                    out.push(vowel_char(if v == 'u' { 'o' } else { 'e' }, katakana));
                    continue;
                }
                prev_vowel = Some(v);
            } else if h == 'ん' || c == 'っ' || c == 'ッ' {
                // ん e sokuon non hanno vocale propria
            } else {
                prev_vowel = None;
            }
            out.push(c);
        }
        out.into_iter().collect()
    }
    expand(expected) == expand(given)
}

fn strip_diacritics(s: &str) -> String {
    s.chars()
        .map(|c| dakuten_base(c).unwrap_or(c))
        .map(|c| {
            if (0x30A1..=0x30F6).contains(&(c as u32)) {
                char::from_u32(c as u32 - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// Differenza elementare (LCS) tra due stringhe di caratteri.
fn lcs_diff(expected: &str, got: &str) -> (Vec<char>, Vec<char>, Vec<(char, char)>) {
    let a: Vec<char> = expected.chars().collect();
    let b: Vec<char> = got.chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut missing = Vec::new();
    let mut extra = Vec::new();
    let mut wrong = Vec::new();
    while i < n && j < m {
        if a[i] == b[j] {
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            // elemento atteso non presente: potrebbe essere una sostituzione con b[j]
            // se anche b[j] è extra. Controlliamo se possiamo allineare una sostituzione.
            if j < m && dp[i + 1][j + 1] + 1 >= dp[i + 1][j].max(dp[i][j + 1]) && dp[i + 1][j] == dp[i][j + 1] {
                wrong.push((a[i], b[j]));
                i += 1;
                j += 1;
            } else {
                missing.push(a[i]);
                i += 1;
            }
        } else {
            extra.push(b[j]);
            j += 1;
        }
    }
    while i < n {
        missing.push(a[i]);
        i += 1;
    }
    while j < m {
        extra.push(b[j]);
        j += 1;
    }
    (missing, extra, wrong)
}

fn classify_pair(expected: char, got: char) -> Option<WritingErrorType> {
    if expected == got {
        return None;
    }
    if expected == 'っ' || expected == 'ッ' || got == 'っ' || got == 'ッ' {
        return Some(WritingErrorType::Sokuon);
    }
    if is_small_kana(expected) || is_small_kana(got) {
        if is_large_of(expected) == Some(got) || is_large_of(got) == Some(expected) {
            return Some(WritingErrorType::SmallKana);
        }
        if is_small_kana(expected) != is_small_kana(got) {
            return Some(WritingErrorType::SmallKana);
        }
    }
    if expected == 'ー' || got == 'ー' {
        return Some(WritingErrorType::LongVowel);
    }
    // stesso kana base, diacritico diverso
    if strip_diacritics(&expected.to_string()) == strip_diacritics(&got.to_string()) {
        return Some(WritingErrorType::Dakuten);
    }
    // stessa consonante, vocale diversa: errore di kana / vocale lunga
    if vowel_of(expected) != vowel_of(got) && expected != 'ん' && got != 'ん' {
        return Some(WritingErrorType::WrongKana);
    }
    Some(WritingErrorType::WrongKana)
}

/// Verifica una risposta di scrittura.
///
/// - `expected_forms`: tutte le forme accettate (parola con kanji, lettura kana, ...).
///   La prima è la forma mostrata come risposta corretta.
/// - `script`: "hiragana" | "katakana" | "mixed" (vocaboli).
/// - `input`: testo digitato dall'utente (kana o romaji).
pub fn check_writing(expected_forms: &[String], input: &str, script: &str) -> WritingResult {
    let expected_display = expected_forms.first().cloned().unwrap_or_default();
    let raw = input.trim();
    let target_script = match script {
        "hiragana" | "katakana" => script,
        _ => {
            // per i vocaboli scegli lo script della lettura se disponibile
            if expected_forms.len() > 1 && expected_forms[1].chars().any(|c| (0x30A1..=0x30F6).contains(&(c as u32))) {
                "katakana"
            } else {
                "hiragana"
            }
        }
    };

    if raw.is_empty() {
        return WritingResult {
            correct: false,
            normalized_input: String::new(),
            converted_kana: String::new(),
            expected: expected_display.clone(),
            error_types: vec![WritingErrorType::Empty],
            error_labels: vec![WritingErrorType::Empty.label_it().to_string()],
            diff: WritingDiff { missing: expected_display.chars().map(|c| c.to_string()).collect(), extra: vec![], wrong: vec![] },
            orthographic_only: true,
            semantic_preserved: true,
            matched_variant: false,
            explanation_it: format!("Nessuna risposta scritta. La risposta corretta è «{expected_display}»."),
        };
    }

    // Input già in kana/kanji? Altrimenti converti da romaji.
    let has_japanese = raw.chars().any(|c| is_kana(c) || is_kanji(c));
    let (converted, conversion_error) = if has_japanese {
        (raw.to_string(), None)
    } else {
        match romaji_to_kana(raw, target_script) {
            Ok(k) => (k, None),
            Err(e) => (String::new(), Some(e)),
        }
    };

    if let Some(err) = conversion_error {
        return WritingResult {
            correct: false,
            normalized_input: raw.to_string(),
            converted_kana: String::new(),
            expected: expected_display.clone(),
            error_types: vec![WritingErrorType::InvalidRomaji],
            error_labels: vec![WritingErrorType::InvalidRomaji.label_it().to_string()],
            diff: WritingDiff { missing: vec![], extra: vec![], wrong: vec![] },
            orthographic_only: true,
            semantic_preserved: true,
            matched_variant: false,
            explanation_it: format!("Non riesco a convertire «{raw}» in kana ({err}). Controlla la traslitterazione romaji."),
        };
    }

    let normalized_input = normalize_kana(&converted);
    let normalized_raw = normalize_kana(raw);

    // 1. Corrispondenza esatta con una forma accettata (kana o kanji).
    let mut exact = false;
    let mut matched_variant = false;
    for form in expected_forms {
        let f = normalize_kana(form);
        if f.is_empty() {
            continue;
        }
        if f == normalized_raw || f == normalized_input {
            exact = true;
            break;
        }
    }
    // 2. Varianti valide di vocali lunghe / script (solo per forme in kana).
    if !exact {
        for form in expected_forms {
            let f = normalize_kana(form);
            if f.chars().any(is_kana) && !f.chars().any(is_kanji) {
                if long_vowel_equivalent(&f, &normalized_input) || long_vowel_equivalent(&f, &normalized_raw) {
                    exact = true;
                    matched_variant = true;
                    break;
                }
            }
        }
    }

    if exact {
        return WritingResult {
            correct: true,
            normalized_input: normalized_input.clone(),
            converted_kana: converted.clone(),
            expected: expected_display.clone(),
            error_types: vec![],
            error_labels: vec![],
            diff: WritingDiff { missing: vec![], extra: vec![], wrong: vec![] },
            orthographic_only: false,
            semantic_preserved: true,
            matched_variant,
            explanation_it: if matched_variant {
                format!("Corretto! «{}» è una variante di scrittura valida di «{}».", raw, expected_display)
            } else {
                format!("Corretto! «{}» corrisponde a «{}».", raw, expected_display)
            },
        };
    }

    // 3. Scegli la forma attesa più vicina tra quelle in kana (o la prima).
    let kana_forms: Vec<String> = expected_forms
        .iter()
        .map(|f| normalize_kana(f))
        .filter(|f| !f.is_empty() && f.chars().any(is_kana))
        .collect();
    let comparison = kana_forms
        .iter()
        .min_by_key(|f| {
            let (m, e, w) = lcs_diff(&to_hiragana(f), &to_hiragana(&normalized_input));
            m.len() + e.len() + w.len()
        })
        .cloned()
        .unwrap_or_else(|| normalize_kana(&expected_display));

    let expected_cmp = to_hiragana(&comparison);
    let given_cmp = to_hiragana(&normalized_input);

    // Riconoscimento dello script sbagliato: stesso contenuto ma hiragana/katakana scambiati.
    let script_mismatch = expected_cmp == given_cmp && comparison != normalized_input;
    if script_mismatch {
        let et = vec![WritingErrorType::ScriptMismatch];
        return WritingResult {
            correct: false,
            normalized_input,
            converted_kana: converted.clone(),
            expected: expected_display.clone(),
            error_types: et.clone(),
            error_labels: et.iter().map(|e| e.label_it().to_string()).collect(),
            diff: WritingDiff {
                missing: vec![],
                extra: vec![],
                wrong: vec![WrongElement { expected: comparison.clone(), got: converted.clone() }],
            },
            orthographic_only: true,
            semantic_preserved: true,
            matched_variant: false,
            explanation_it: format!(
                "Il contenuto è giusto ma lo script è sbagliato: «{}» non corrisponde a «{}». Riprova con lo script corretto.",
                raw, expected_display
            ),
        };
    }

    let (missing, extra, wrong) = lcs_diff(&expected_cmp, &given_cmp);
    let mut types: Vec<WritingErrorType> = Vec::new();
    for (exp, got) in &wrong {
        if let Some(t) = classify_pair(*exp, *got) {
            if !types.contains(&t) {
                types.push(t);
            }
        }
    }
    // Classifica gli elementi mancanti/in eccesso in base al contenuto.
    for ch in &missing {
        let t = if *ch == 'っ' || *ch == 'ッ' {
            WritingErrorType::Sokuon
        } else if is_small_kana(*ch) {
            WritingErrorType::SmallKana
        } else if *ch == 'ー' {
            WritingErrorType::LongVowel
        } else {
            WritingErrorType::MissingKana
        };
        if !types.contains(&t) {
            types.push(t);
        }
    }
    for ch in &extra {
        let t = if *ch == 'っ' || *ch == 'ッ' {
            WritingErrorType::Sokuon
        } else if is_small_kana(*ch) {
            WritingErrorType::SmallKana
        } else if *ch == 'ー' {
            WritingErrorType::LongVowel
        } else {
            WritingErrorType::ExtraKana
        };
        if !types.contains(&t) {
            types.push(t);
        }
    }
    if types.is_empty() {
        types.push(WritingErrorType::WrongKana);
    }

    // Se l'utente ha scritto in kanji sbagliato (input con kanji che non matcha).
    if raw.chars().any(is_kanji) && !types.contains(&WritingErrorType::WrongKanji) {
        types.push(WritingErrorType::WrongKanji);
    }

    let error_labels: Vec<String> = types.iter().map(|t| t.label_it().to_string()).collect();
    let mut explanation = format!(
        "La tua risposta «{}» non corrisponde a «{}».",
        raw, expected_display
    );
    if !missing.is_empty() {
        explanation.push_str(&format!(
            " Mancano: {}.",
            missing.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
        ));
    }
    if !extra.is_empty() {
        explanation.push_str(&format!(
            " In più: {}.",
            extra.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
        ));
    }
    if !wrong.is_empty() {
        explanation.push_str(&format!(
            " Errati: {}.",
            wrong
                .iter()
                .map(|(exp, got)| format!("«{}» invece di «{}»", got, exp))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    explanation.push_str(&format!(" Dettaglio: {}.", error_labels.join(", ")));

    WritingResult {
        correct: false,
        normalized_input,
        converted_kana: converted,
        expected: expected_display,
        error_types: types,
        error_labels,
        diff: WritingDiff {
            missing: missing.iter().map(|c| c.to_string()).collect(),
            extra: extra.iter().map(|c| c.to_string()).collect(),
            wrong: wrong
                .iter()
                .map(|(e, g)| WrongElement { expected: e.to_string(), got: g.to_string() })
                .collect(),
        },
        orthographic_only: true,
        semantic_preserved: true,
        matched_variant: false,
        explanation_it: explanation,
    }
}

fn to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| {
            if (0x30A1..=0x30F6).contains(&(c as u32)) {
                char::from_u32(c as u32 - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn romaji_conversion_basics() {
        assert_eq!(romaji_to_kana("gakkou", "hiragana").unwrap(), "がっこう");
        assert_eq!(romaji_to_kana("kyou", "hiragana").unwrap(), "きょう");
        assert_eq!(romaji_to_kana("sha", "hiragana").unwrap(), "しゃ");
        assert_eq!(romaji_to_kana("sya", "hiragana").unwrap(), "しゃ");
        assert_eq!(romaji_to_kana("kitte", "hiragana").unwrap(), "きって");
        assert_eq!(romaji_to_kana("nihon", "hiragana").unwrap(), "にほん");
        assert_eq!(romaji_to_kana("kan'i", "hiragana").unwrap(), "かんい");
        assert_eq!(romaji_to_kana("koohii", "katakana").unwrap(), "コオヒイ");
        assert_eq!(romaji_to_kana("ko-hi-", "katakana").unwrap(), "コーヒー");
        assert_eq!(romaji_to_kana("fa", "katakana").unwrap(), "ファ");
        assert_eq!(romaji_to_kana("n", "hiragana").unwrap(), "ん");
        assert_eq!(romaji_to_kana("nn", "hiragana").unwrap(), "ん");
        assert_eq!(romaji_to_kana("wi", "katakana").unwrap(), "ウィ");
        assert!(romaji_to_kana("qqq", "hiragana").is_err());
    }

    #[test]
    fn accepts_exact_kana_input() {
        let r = check_writing(&["きゃ".into()], "きゃ", "hiragana");
        assert!(r.correct);
        let r = check_writing(&["きゃ".into()], "kya", "hiragana");
        assert!(r.correct);
    }

    #[test]
    fn small_kana_error_is_detected() {
        let r = check_writing(&["きゃ".into()], "きや", "hiragana");
        assert!(!r.correct);
        assert!(r.error_types.contains(&WritingErrorType::SmallKana), "{:?}", r.error_types);
        assert!(r.semantic_preserved);
        assert!(r.explanation_it.contains("きゃ"));
    }

    #[test]
    fn sokuon_error_is_detected() {
        let r = check_writing(&["きって".into()], "きて", "hiragana");
        assert!(!r.correct);
        assert!(r.error_types.contains(&WritingErrorType::Sokuon), "{:?}", r.error_types);
        assert_eq!(r.diff.missing, vec!["っ".to_string()]);
    }

    #[test]
    fn dakuten_error_is_detected() {
        let r = check_writing(&["がっこう".into()], "かっこう", "hiragana");
        assert!(!r.correct);
        assert!(r.error_types.contains(&WritingErrorType::Dakuten), "{:?}", r.error_types);
    }

    #[test]
    fn long_vowel_variants_are_accepted() {
        let r = check_writing(&["コーヒー".into()], "コオヒイ", "katakana");
        assert!(r.correct, "{}", r.explanation_it);
        assert!(r.matched_variant);
        let r2 = check_writing(&["コーヒー".into()], "ko-hi-", "katakana");
        assert!(r2.correct);
    }

    #[test]
    fn script_mismatch_is_detected() {
        let r = check_writing(&["カタカナ".into()], "かたかな", "katakana");
        assert!(!r.correct);
        assert!(r.error_types.contains(&WritingErrorType::ScriptMismatch), "{:?}", r.error_types);
    }

    #[test]
    fn vocab_accepts_kanji_and_reading() {
        let forms = vec!["学校".to_string(), "がっこう".to_string()];
        assert!(check_writing(&forms, "学校", "mixed").correct);
        assert!(check_writing(&forms, "gakkou", "mixed").correct);
        assert!(check_writing(&forms, "がっこう", "mixed").correct);
        let wrong = check_writing(&forms, "がこう", "mixed");
        assert!(!wrong.correct);
        assert!(wrong.semantic_preserved);
    }

    #[test]
    fn empty_and_invalid_input() {
        let r = check_writing(&["あ".into()], "   ", "hiragana");
        assert_eq!(r.error_types, vec![WritingErrorType::Empty]);
        let r = check_writing(&["あ".into()], "123!!", "hiragana");
        assert_eq!(r.error_types, vec![WritingErrorType::InvalidRomaji]);
    }
}
