//! GodSpeak: ajustes de texto que valem para qualquer motor (no computador ou na nuvem):
//! correções exatas ("o que ele escreve -> o que você quis dizer") e números por extenso em dígitos
//! (inglês e português do Brasil).

use crate::settings::AppSettings;
use regex::{NoExpand, Regex};

/// Aplica os ajustes do usuário, na ordem: números e depois as correções (as regras do usuário têm a última palavra).
pub fn apply(text: &str, settings: &AppSettings) -> String {
    let mut out = text.to_string();
    if settings.numbers_to_digits {
        out = numbers_to_digits(&out);
    }
    if !settings.text_replacements.trim().is_empty() {
        out = apply_replacements(&out, &settings.text_replacements);
    }
    out
}

/// Cada linha é uma regra `ouvido -> certo` (também aceita `=>` e `=`). Vale para palavras ou frases
/// inteiras, sem diferenciar maiúsculas de minúsculas.
pub fn apply_replacements(text: &str, rules: &str) -> String {
    let mut out = text.to_string();
    for line in rules.lines() {
        let Some((heard, meant)) = split_rule(line) else {
            continue;
        };
        if heard.is_empty() {
            continue;
        }
        let escaped = regex::escape(heard);
        let starts_word = heard.chars().next().is_some_and(char::is_alphanumeric);
        let ends_word = heard.chars().last().is_some_and(char::is_alphanumeric);
        let pattern = format!(
            "(?i){}{}{}",
            if starts_word { r"\b" } else { "" },
            escaped,
            if ends_word { r"\b" } else { "" }
        );
        if let Ok(re) = Regex::new(&pattern) {
            out = re.replace_all(&out, NoExpand(meant)).into_owned();
        }
    }
    out
}

fn split_rule(line: &str) -> Option<(&str, &str)> {
    for sep in ["->", "=>", "="] {
        if let Some((a, b)) = line.split_once(sep) {
            return Some((a.trim(), b.trim()));
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Vocabulário: troca palavras parecidas com as da lista (mesmo algoritmo do GodSpeak Android)
// ---------------------------------------------------------------------------------------------

/// Nível de sensibilidade a partir do limiar guardado nas configurações (a tela guarda 0,01 =
/// desligado, 0,10 = conservador, 0,18 = equilibrado, 0,30 = agressivo). None = desligado.
pub fn fuzzy_level_from_threshold(threshold: f64) -> Option<usize> {
    if threshold <= 0.02 {
        None
    } else if threshold <= 0.14 {
        Some(0)
    } else if threshold <= 0.24 {
        Some(1)
    } else {
        Some(2)
    }
}

const FUZZY_RATIOS: [f64; 3] = [0.16, 0.26, 0.34];

fn strip_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'ç' => 's',
        other => other,
    }
}

/// Escrita reduzida para comparar: sem acento, sem pontuação e com letras de som parecido unificadas
/// (c/k/qu, ph/f, y/i, z/s...).
fn fold(s: &str) -> String {
    let lower: String = s
        .to_lowercase()
        .chars()
        .map(strip_accent)
        .filter(|c| c.is_alphanumeric())
        .collect();
    let x = lower
        .replace("ph", "f")
        .replace("th", "t")
        .replace("ck", "k")
        .replace("qu", "k")
        .replace('q', "k")
        .replace("sh", "x")
        .replace("ch", "x");
    let chars: Vec<char> = x.chars().collect();
    let mut out = String::with_capacity(chars.len());
    let mut last: Option<char> = None;
    for (i, &c) in chars.iter().enumerate() {
        let mapped = match c {
            'c' => {
                if matches!(chars.get(i + 1), Some('e') | Some('i') | Some('y')) {
                    's'
                } else {
                    'k'
                }
            }
            'y' => 'i',
            'w' => 'u',
            'z' => 's',
            'h' => continue,
            other => other,
        };
        // Letras repetidas contam como uma só ("ss", "ll").
        if last != Some(mapped) {
            out.push(mapped);
            last = Some(mapped);
        }
    }
    out
}

/// Distância de edição, parando cedo quando já passou do limite.
fn bounded_distance(a: &[char], b: &[char], limit: usize) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![0usize; b.len() + 1];
        cur[0] = i;
        let mut row_min = cur[0];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            row_min = row_min.min(cur[j]);
        }
        if row_min > limit {
            return limit + 1;
        }
        prev = cur;
    }
    prev[b.len()]
}

fn fuzzy_matches(w: &str, t: &str, allowed: usize) -> bool {
    if w == t {
        return true;
    }
    let (wc, tc): (Vec<char>, Vec<char>) = (w.chars().collect(), t.chars().collect());
    if allowed == 0 || tc.len() < 5 || wc.len() < 4 {
        return false;
    }
    if wc[0] != tc[0] || wc.len().abs_diff(tc.len()) > allowed {
        return false;
    }
    bounded_distance(&wc, &tc, allowed) <= allowed
}

/// Troca palavras do texto parecidas (pela escrita, não pelo som) com as da lista pela grafia da lista.
/// `level`: 0 conservador, 1 equilibrado, 2 agressivo.
pub fn apply_vocabulary(text: &str, terms: &[String], level: usize) -> String {
    if terms.is_empty() || text.trim().is_empty() {
        return text.to_string();
    }
    let word_re = Regex::new(r"[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*").expect("regex");
    let mut out = text.to_string();
    for term in terms {
        let term = term.trim();
        let n = term.split_whitespace().count().clamp(1, 4);
        let t_norm = fold(term);
        if t_norm.is_empty() {
            continue;
        }
        let allowed = (t_norm.chars().count() as f64 * FUZZY_RATIOS[level.min(2)]) as usize;
        let tokens: Vec<(usize, usize)> = word_re
            .find_iter(&out)
            .map(|m| (m.start(), m.end()))
            .collect();
        let mut edits: Vec<(usize, usize)> = Vec::new();
        let mut i = 0;
        while i + n <= tokens.len() {
            // As palavras da janela têm de estar separadas só por espaço (nada de vírgula no meio).
            let contiguous =
                (i..i + n - 1).all(|k| out[tokens[k].1..tokens[k + 1].0].trim().is_empty());
            if !contiguous {
                i += 1;
                continue;
            }
            let (from, to) = (tokens[i].0, tokens[i + n - 1].1);
            let window = &out[from..to];
            if window != term && fuzzy_matches(&fold(window), &t_norm, allowed) {
                edits.push((from, to));
                i += n;
            } else {
                i += 1;
            }
        }
        for (from, to) in edits.into_iter().rev() {
            out.replace_range(from..to, term);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Números por extenso -> dígitos
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Word {
    /// 0 a 9
    Unit(u64),
    /// 10 a 19
    Teen(u64),
    /// 20, 30 ... 90
    Tens(u64),
    /// 100 a 900 em português ("duzentos"); "cento" é 100 e pede "e" depois
    Hundreds(u64),
    /// "hundred" (multiplica o que veio antes)
    HundredMul,
    Thousand,
    Million,
}

fn lookup(word: &str) -> Option<Word> {
    use Word::*;
    Some(match word {
        "zero" => Unit(0),
        "one" => Unit(1),
        "two" => Unit(2),
        "three" => Unit(3),
        "four" => Unit(4),
        "five" => Unit(5),
        "six" => Unit(6),
        "seven" => Unit(7),
        "eight" => Unit(8),
        "nine" => Unit(9),
        "ten" => Teen(10),
        "eleven" => Teen(11),
        "twelve" => Teen(12),
        "thirteen" => Teen(13),
        "fourteen" => Teen(14),
        "fifteen" => Teen(15),
        "sixteen" => Teen(16),
        "seventeen" => Teen(17),
        "eighteen" => Teen(18),
        "nineteen" => Teen(19),
        "twenty" => Tens(20),
        "thirty" => Tens(30),
        "forty" => Tens(40),
        "fifty" => Tens(50),
        "sixty" => Tens(60),
        "seventy" => Tens(70),
        "eighty" => Tens(80),
        "ninety" => Tens(90),
        "hundred" => HundredMul,
        "thousand" => Thousand,
        "million" => Million,
        // Português
        "um" | "uma" => Unit(1),
        "dois" | "duas" => Unit(2),
        "três" | "tres" => Unit(3),
        "quatro" => Unit(4),
        "cinco" => Unit(5),
        "seis" => Unit(6),
        "sete" => Unit(7),
        "oito" => Unit(8),
        "nove" => Unit(9),
        "dez" => Teen(10),
        "onze" => Teen(11),
        "doze" => Teen(12),
        "treze" => Teen(13),
        "catorze" | "quatorze" => Teen(14),
        "quinze" => Teen(15),
        "dezesseis" | "dezasseis" => Teen(16),
        "dezessete" | "dezassete" => Teen(17),
        "dezoito" => Teen(18),
        "dezenove" | "dezanove" => Teen(19),
        "vinte" => Tens(20),
        "trinta" => Tens(30),
        "quarenta" => Tens(40),
        "cinquenta" => Tens(50),
        "sessenta" => Tens(60),
        "setenta" => Tens(70),
        "oitenta" => Tens(80),
        "noventa" => Tens(90),
        "cem" | "cento" => Hundreds(100),
        "duzentos" | "duzentas" => Hundreds(200),
        "trezentos" | "trezentas" => Hundreds(300),
        "quatrocentos" | "quatrocentas" => Hundreds(400),
        "quinhentos" | "quinhentas" => Hundreds(500),
        "seiscentos" | "seiscentas" => Hundreds(600),
        "setecentos" | "setecentas" => Hundreds(700),
        "oitocentos" | "oitocentas" => Hundreds(800),
        "novecentos" | "novecentas" => Hundreds(900),
        "mil" => Thousand,
        "milhão" | "milhao" | "milhões" | "milhoes" => Million,
        _ => return None,
    })
}

/// Um trecho de texto: palavra (só letras), espaço ou outra coisa (pontuação).
#[derive(Clone, Debug)]
struct Tok {
    text: String,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Word,
    Space,
    Other,
}

fn tokenize(text: &str) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    for ch in text.chars() {
        let kind = if ch.is_alphabetic() {
            Kind::Word
        } else if ch.is_whitespace() {
            Kind::Space
        } else {
            Kind::Other
        };
        match out.last_mut() {
            Some(last) if last.kind == kind && kind != Kind::Other => last.text.push(ch),
            _ => out.push(Tok {
                text: ch.to_string(),
                kind,
            }),
        }
    }
    out
}

/// Valor de uma sequência de palavras de número, ou None se ela não formar um número válido.
fn value_of(words: &[Word]) -> Option<u64> {
    let mut total: u64 = 0;
    let mut current: u64 = 0;
    // O que já entrou em `current`: impede "vinte trinta" ou "cinco seis" de virar uma soma.
    let mut has_tens_or_teen = false;
    let mut has_unit = false;
    let mut has_hundreds = false;
    for &w in words {
        match w {
            Word::Unit(n) => {
                if has_unit || has_tens_or_teen && current % 10 != 0 {
                    return None;
                }
                current += n;
                has_unit = true;
            }
            Word::Teen(n) => {
                if has_tens_or_teen || has_unit {
                    return None;
                }
                current += n;
                has_tens_or_teen = true;
            }
            Word::Tens(n) => {
                if has_tens_or_teen || has_unit {
                    return None;
                }
                current += n;
                has_tens_or_teen = true;
            }
            Word::Hundreds(n) => {
                if has_hundreds || has_tens_or_teen || has_unit {
                    return None;
                }
                current += n;
                has_hundreds = true;
            }
            Word::HundredMul => {
                if current == 0 {
                    current = 1;
                }
                if current >= 100 {
                    return None;
                }
                current *= 100;
                has_hundreds = true;
                has_tens_or_teen = false;
                has_unit = false;
            }
            Word::Thousand | Word::Million => {
                let mult = if w == Word::Thousand {
                    1_000
                } else {
                    1_000_000
                };
                if current == 0 {
                    current = 1;
                }
                total += current * mult;
                current = 0;
                has_tens_or_teen = false;
                has_unit = false;
                has_hundreds = false;
            }
        }
    }
    Some(total + current)
}

fn is_connector(t: &Tok) -> bool {
    t.kind == Kind::Word && matches!(t.text.to_lowercase().as_str(), "e" | "and")
}

fn word_at(toks: &[Tok], i: usize) -> Option<Word> {
    toks.get(i)
        .filter(|t| t.kind == Kind::Word)
        .and_then(|t| lookup(&t.text.to_lowercase()))
}

/// Lê a sequência de palavras de número que começa em `start`. Devolve as palavras e onde ela termina
/// (índice do token seguinte ao último número).
fn read_number(toks: &[Tok], start: usize) -> (Vec<Word>, usize) {
    let mut words: Vec<Word> = Vec::new();
    let mut end = start;
    let mut k = start;
    loop {
        let Some(w) = word_at(toks, k) else { break };
        let mut trial = words.clone();
        trial.push(w);
        if value_of(&trial).is_none() {
            break;
        }
        words = trial;
        end = k + 1;
        // Próxima palavra: depois de um espaço, com um "e"/"and" opcional no meio.
        let mut m = k + 1;
        if toks.get(m).is_some_and(|t| t.kind == Kind::Space) {
            m += 1;
        } else if matches!(w, Word::Tens(_)) && toks.get(m).is_some_and(|t| t.text == "-") {
            // "twenty-one", "vinte-e-um" não existe, mas "twenty-one" é como se escreve.
            m += 1;
        } else {
            break;
        }
        if toks.get(m).is_some_and(is_connector) {
            if toks.get(m + 1).is_some_and(|t| t.kind == Kind::Space)
                && word_at(toks, m + 2).is_some()
            {
                m += 2;
            } else {
                break;
            }
        }
        if word_at(toks, m).is_some() {
            k = m;
        } else {
            break;
        }
    }
    (words, end)
}

const EN_WORDS: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
    "hundred",
    "thousand",
    "million",
];

/// Palavras depois de "one" que fazem dele uma quantidade ("one percent", "one hour").
const ONE_MEASURES: &[&str] = &[
    "percent", "am", "pm", "o'clock", "dollar", "dollars", "buck", "bucks", "cent", "cents",
    "second", "seconds", "minute", "minutes", "hour", "hours", "week", "weeks", "month", "months",
    "year", "years", "mile", "miles", "foot", "feet", "inch", "inches", "yard", "yards", "pound",
    "pounds", "lb", "lbs", "ton", "tons", "gallon", "gallons", "ounce", "ounces", "degree",
    "degrees", "k", "x",
];

/// Palavras antes de "one" que fazem dele um rótulo ("page one").
const ONE_LABELS: &[&str] = &[
    "number",
    "page",
    "step",
    "chapter",
    "version",
    "option",
    "room",
    "unit",
    "suite",
    "apartment",
    "apt",
    "line",
    "item",
    "phase",
    "level",
    "grade",
    "gate",
    "building",
    "lot",
    "bay",
    "route",
    "highway",
    "exit",
    "floor",
    "part",
    "section",
    "week",
    "day",
    "figure",
    "table",
    "tier",
    "plan",
];

const FRACTION_WORDS: &[&str] = &[
    "half", "halves", "third", "thirds", "fourth", "fourths", "quarter", "quarters", "fifth",
    "fifths", "sixth", "sixths", "seventh", "sevenths", "eighth", "eighths", "ninth", "ninths",
    "tenth", "tenths",
];

const TIME_BEFORE: &[&str] = &[
    "at", "by", "around", "before", "after", "until", "till", "from", "to",
];

fn ordinal_of(word: &str) -> Option<&'static str> {
    Some(match word {
        "first" => "1st",
        "second" => "2nd",
        "third" => "3rd",
        "fourth" => "4th",
        "fifth" => "5th",
        "sixth" => "6th",
        "seventh" => "7th",
        "eighth" => "8th",
        "ninth" => "9th",
        _ => return None,
    })
}

fn lower_at(toks: &[Tok], i: usize) -> Option<String> {
    toks.get(i)
        .filter(|t| t.kind == Kind::Word)
        .map(|t| t.text.to_lowercase())
}

fn is_en_number_word(toks: &[Tok], i: usize) -> bool {
    lower_at(toks, i).is_some_and(|w| EN_WORDS.contains(&w.as_str()))
}

/// Palavra que vem depois de `end`, separada só por um espaço.
fn next_word_after(toks: &[Tok], end: usize) -> Option<(String, usize)> {
    if toks.get(end).is_some_and(|t| t.kind == Kind::Space) {
        lower_at(toks, end + 1).map(|w| (w, end + 1))
    } else {
        None
    }
}

fn prev_word_before(toks: &[Tok], start: usize) -> Option<String> {
    let mut j = start;
    while j > 0 {
        j -= 1;
        if toks[j].kind == Kind::Space {
            continue;
        }
        return lower_at(toks, j);
    }
    None
}

fn original_text(toks: &[Tok], from: usize, to: usize) -> String {
    toks[from..to].iter().map(|t| t.text.as_str()).collect()
}

/// Regras extras do inglês (as mesmas do GodSpeak Android): telefones e códigos, anos, horas,
/// dólares, ordinais, frações e dois números seguidos. Devolve o texto e o próximo token, ou None
/// para seguir com a conversão comum.
fn english_extras(toks: &[Tok], i: usize) -> Option<(String, usize)> {
    if !is_en_number_word(toks, i) {
        return None;
    }
    // Telefone/código: três ou mais dígitos falados em sequência ("five five five one two one two").
    let digit = |k: usize| -> Option<u64> {
        match word_at(toks, k) {
            Some(Word::Unit(n)) if is_en_number_word(toks, k) => Some(n),
            _ => None,
        }
    };
    if digit(i).is_some() {
        let mut digits = String::new();
        let mut k = i;
        let mut last_end = i;
        let mut count = 0;
        while let Some(n) = digit(k) {
            digits.push_str(&n.to_string());
            count += 1;
            last_end = k + 1;
            if toks.get(k + 1).is_some_and(|t| t.kind == Kind::Space) && digit(k + 2).is_some() {
                k += 2;
            } else {
                break;
            }
        }
        if count >= 3 {
            return Some((digits, last_end));
        }
    }

    let (words, end) = read_number(toks, i);
    if words.is_empty() {
        return None;
    }
    let value = value_of(&words)?;
    let plain_single = words.len() == 1;

    // Ordinal: "twenty third" -> 23rd
    if matches!(words.last(), Some(Word::Tens(_))) {
        let sep = toks.get(end).map(|t| t.text.as_str());
        if matches!(sep, Some(" ") | Some("-")) {
            if let Some(ord) = lower_at(toks, end + 1).and_then(|w| ordinal_of(&w)) {
                return Some((format!("{}{}", value / 10, ord), end + 2));
            }
        }
    }
    // Frações ficam por extenso: "one third", "three quarters"
    if let Some((w, _)) = next_word_after(toks, end) {
        if FRACTION_WORDS.contains(&w.as_str()) && w != "second" {
            let (_, wi) = next_word_after(toks, end)?;
            return Some((original_text(toks, i, wi + 1), wi + 1));
        }
        // Dólares: "fifty dollars" -> $50, "five dollars and fifty cents" -> $5.50
        if w == "dollar" || w == "dollars" {
            let wi = end + 1;
            let mut amount = format!("${}", value);
            let mut next = wi + 1;
            // "and N cents"
            if toks.get(next).is_some_and(|t| t.kind == Kind::Space)
                && lower_at(toks, next + 1).as_deref() == Some("and")
                && toks.get(next + 2).is_some_and(|t| t.kind == Kind::Space)
            {
                let (cw, ce) = read_number(toks, next + 3);
                if let Some(cents) = value_of(&cw).filter(|c| *c < 100 && !cw.is_empty()) {
                    if next_word_after(toks, ce).is_some_and(|(x, _)| x == "cent" || x == "cents") {
                        amount = format!("${}.{:02}", value, cents);
                        next = ce + 2;
                    }
                }
            }
            return Some((amount, next));
        }
    }
    // Outro número logo em seguida (ano, hora ou dois números seguidos).
    if toks.get(end).is_some_and(|t| t.kind == Kind::Space) && is_en_number_word(toks, end + 1) {
        let (w2, e2) = read_number(toks, end + 1);
        if let Some(v2) = value_of(&w2).filter(|_| !w2.is_empty()) {
            let b_plain = !matches!(
                next_word_after(toks, e2).map(|x| x.0).as_deref(),
                Some("point") | Some("percent")
            );
            if b_plain {
                // Anos: "nineteen ninety nine", "twenty twenty six"
                if plain_single && (value == 19 || value == 20) && (10..=99).contains(&v2) {
                    return Some((format!("{}{}", value, v2), e2));
                }
                // Hora: "at seven thirty", "ten fifteen pm"
                if (1..=12).contains(&value) && (10..=59).contains(&v2) {
                    let before = prev_word_before(toks, i);
                    let after = next_word_after(toks, e2).map(|x| x.0);
                    let by_before = before.as_deref().is_some_and(|b| TIME_BEFORE.contains(&b));
                    let by_after = matches!(after.as_deref(), Some("am") | Some("pm"));
                    if by_before || by_after {
                        return Some((format!("{}:{}", value, v2), e2));
                    }
                }
                // Dois números seguidos: o primeiro fica por extenso, o segundo vira dígito.
                return Some((format!("{} {}", original_text(toks, i, end), v2), e2));
            }
        }
    }
    // "one" sozinho: só vira dígito quando é claramente uma quantidade ou rótulo.
    if words.len() == 1 && value == 1 && matches!(words[0], Word::Unit(1)) {
        let after = next_word_after(toks, end).map(|x| x.0);
        let before = prev_word_before(toks, i);
        let measure = after.as_deref().is_some_and(|a| ONE_MEASURES.contains(&a));
        let label = before.as_deref().is_some_and(|b| ONE_LABELS.contains(&b));
        let listed = {
            let mut a = after.clone();
            if matches!(
                a.as_deref(),
                Some("or") | Some("to") | Some("and") | Some("through")
            ) {
                let idx = end + 1 + a.as_ref().map(|x| x.len()).unwrap_or(0) + 1;
                a = lower_at(toks, idx);
            }
            a.as_deref().is_some_and(|x| EN_WORDS.contains(&x))
                || toks.get(end + 1).is_some_and(|t| {
                    t.text.chars().all(|c| c.is_ascii_digit()) && !t.text.is_empty()
                })
        };
        if measure || label || listed {
            // deixa a conversão comum tratar o resto (ex.: "one percent" -> "1%")
            let digits = "1".to_string();
            if after.as_deref() == Some("percent") {
                return Some(("1%".to_string(), end + 2));
            }
            return Some((digits, end));
        }
    }
    None
}

/// Troca números por extenso por dígitos, em inglês e em português. Um "um", "uma" ou "one"
/// sozinho fica como texto (é artigo ou pronome); dentro de um número maior ("vinte e um") vira dígito.
pub fn numbers_to_digits(text: &str) -> String {
    let toks = tokenize(text);
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < toks.len() {
        if word_at(&toks, i).is_none() {
            out.push_str(&toks[i].text);
            i += 1;
            continue;
        }
        if let Some((text, next)) = english_extras(&toks, i) {
            out.push_str(&text);
            i = next;
            continue;
        }
        let (words, end) = read_number(&toks, i);
        let single_article = words.len() == 1 && matches!(words[0], Word::Unit(1));
        if words.is_empty() || single_article {
            out.push_str(&toks[i].text);
            i += 1;
            continue;
        }
        let mut digits = value_of(&words).unwrap_or(0).to_string();
        let mut next = end;
        // Parte decimal: "três vírgula cinco", "three point five".
        if toks.get(next).is_some_and(|t| t.kind == Kind::Space) {
            if let Some(sep) = toks.get(next + 1).filter(|t| t.kind == Kind::Word) {
                let s = sep.text.to_lowercase();
                if matches!(s.as_str(), "vírgula" | "virgula" | "point") {
                    let mut k = next + 2;
                    let mut frac = String::new();
                    let mut last = next;
                    while k < toks.len() {
                        if toks[k].kind == Kind::Space {
                            k += 1;
                            continue;
                        }
                        match word_at(&toks, k) {
                            Some(Word::Unit(n)) => {
                                frac.push_str(&n.to_string());
                                last = k + 1;
                                k += 1;
                            }
                            _ => break,
                        }
                    }
                    if !frac.is_empty() {
                        digits.push(if s == "point" { '.' } else { ',' });
                        digits.push_str(&frac);
                        next = last;
                    }
                }
            }
        }
        // Porcentagem: "dez por cento", "ten percent".
        let lw = |n: usize| toks.get(n).map(|t| t.text.to_lowercase());
        if toks.get(next).is_some_and(|t| t.kind == Kind::Space) {
            if lw(next + 1).as_deref() == Some("percent") {
                digits.push('%');
                next += 2;
            } else if lw(next + 1).as_deref() == Some("por")
                && toks.get(next + 2).is_some_and(|t| t.kind == Kind::Space)
                && lw(next + 3).as_deref() == Some("cento")
            {
                digits.push('%');
                next += 4;
            }
        }
        out.push_str(&digits);
        i = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_numbers() {
        assert_eq!(
            numbers_to_digits("I have twenty five apples"),
            "I have 25 apples"
        );
        assert_eq!(numbers_to_digits("one hundred and twenty"), "120");
        assert_eq!(numbers_to_digits("three point five"), "3.5");
        assert_eq!(numbers_to_digits("ten percent"), "10%");
        assert_eq!(numbers_to_digits("one of them"), "one of them");
    }

    #[test]
    fn portuguese_numbers() {
        assert_eq!(
            numbers_to_digits("tenho vinte e cinco anos"),
            "tenho 25 anos"
        );
        assert_eq!(numbers_to_digits("cento e vinte"), "120");
        assert_eq!(numbers_to_digits("dois mil e quinhentos"), "2500");
        assert_eq!(numbers_to_digits("um milhão"), "1000000");
        assert_eq!(numbers_to_digits("três vírgula cinco"), "3,5");
        assert_eq!(numbers_to_digits("dez por cento"), "10%");
        assert_eq!(numbers_to_digits("vinte e um"), "21");
    }

    #[test]
    fn articles_and_plain_text_stay() {
        assert_eq!(
            numbers_to_digits("um café e uma água"),
            "um café e uma água"
        );
        assert_eq!(numbers_to_digits("eu e você"), "eu e você");
        assert_eq!(numbers_to_digits("dois"), "2");
    }

    #[test]
    fn english_extras_like_android() {
        assert_eq!(numbers_to_digits("in nineteen ninety nine"), "in 1999");
        assert_eq!(numbers_to_digits("twenty twenty six"), "2026");
        assert_eq!(
            numbers_to_digits("let's meet at seven thirty"),
            "let's meet at 7:30"
        );
        assert_eq!(
            numbers_to_digits("call five five five one two one two"),
            "call 5551212"
        );
        assert_eq!(numbers_to_digits("fifty dollars"), "$50");
        assert_eq!(numbers_to_digits("five dollars and fifty cents"), "$5.50");
        assert_eq!(numbers_to_digits("the twenty third"), "the 23rd");
        assert_eq!(numbers_to_digits("twenty-one"), "21");
        assert_eq!(numbers_to_digits("one third"), "one third");
        assert_eq!(
            numbers_to_digits("two twelve inch pipes"),
            "two 12 inch pipes"
        );
        assert_eq!(numbers_to_digits("page one"), "page 1");
        assert_eq!(numbers_to_digits("one percent"), "1%");
        assert_eq!(numbers_to_digits("this one is good"), "this one is good");
    }

    #[test]
    fn vocabulary_fuzzy_like_android() {
        let terms = vec!["Claude Code".to_string(), "GodSpeak".to_string()];
        assert_eq!(
            apply_vocabulary("use o cloud code agora", &terms, 1),
            "use o Claude Code agora"
        );
        assert_eq!(
            apply_vocabulary("o godspeek é bom", &terms, 1),
            "o GodSpeak é bom"
        );
        // vírgula no meio impede juntar palavras
        assert_eq!(apply_vocabulary("cloud, code", &terms, 1), "cloud, code");
        assert_eq!(apply_vocabulary("nuvem", &terms, 1), "nuvem");
        assert_eq!(fuzzy_level_from_threshold(0.01), None);
        assert_eq!(fuzzy_level_from_threshold(0.18), Some(1));
        assert_eq!(fuzzy_level_from_threshold(0.3), Some(2));
    }

    #[test]
    fn replacements() {
        assert_eq!(
            apply_replacements("use o cloud code agora", "cloud code -> Claude Code"),
            "use o Claude Code agora"
        );
        assert_eq!(
            apply_replacements("Cloud Code", "cloud code => Claude Code"),
            "Claude Code"
        );
        assert_eq!(apply_replacements("cloudy", "cloud -> Claude"), "cloudy");
    }
}
