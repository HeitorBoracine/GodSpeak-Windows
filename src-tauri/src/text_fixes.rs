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
