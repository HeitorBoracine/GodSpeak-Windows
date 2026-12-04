//! GodSpeak: ajusta o texto ditado ao que já está na caixa de texto, antes e depois
//! do cursor. Porta do `ContextAdjust` do app do Android (TextFixes.kt):
//!
//! - maiúscula ou minúscula na primeira letra (começo de frase ou meio dela);
//! - ponto final que sobra quando o ditado entra no meio de uma frase;
//! - espaços, para nunca colar o texto grudado no que já estava lá.

use std::collections::HashSet;

const ABBREVIATIONS: &[&str] = &[
    "etc", "sr", "sra", "dr", "dra", "prof", "profa", "ex", "obs", "tel", "av", "eng",
];

/// Primeira palavra (com maiúscula) de cada termo do vocabulário e de cada
/// correção: nomes próprios e marcas que não devem perder a maiúscula no meio da frase.
pub fn protected_terms(vocabulary: &[String], replacements: &str) -> HashSet<String> {
    fn first_word(phrase: &str) -> Option<String> {
        let word: String = phrase
            .trim()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '\'' || *c == '’')
            .collect();
        word.chars()
            .next()
            .filter(|c| c.is_uppercase())
            .map(|_| word)
    }

    let mut out = HashSet::new();
    for term in vocabulary {
        out.extend(first_word(term));
    }
    for line in replacements.lines() {
        for sep in ["->", "=>", "="] {
            if let Some((_, meant)) = line.split_once(sep) {
                out.extend(first_word(meant));
                break;
            }
        }
    }
    out
}

/// O cursor está no começo do campo, de uma linha ou logo depois de um fim de frase?
fn needs_sentence_start(before: &str) -> bool {
    let trimmed = before.trim_end_matches([' ', '\t', '\u{00A0}']);
    let Some(last) = trimmed.chars().last() else {
        return true;
    };
    if last == '\n' || last == '\r' {
        return true;
    }
    if ".!?…".contains(last) {
        return true;
    }
    let line = trimmed.rsplit('\n').next().unwrap_or("").trim();
    let mut chars = line.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if "-–—•*".contains(c))
}

/// O cursor está no começo do campo ou de uma linha (só espaços antes dele)?
fn at_line_start(before: &str) -> bool {
    let trimmed = before.trim_end_matches([' ', '\t', '\u{00A0}']);
    trimmed.is_empty() || trimmed.ends_with(['\n', '\r'])
}

fn capitalize_line_start(text: &str) -> String {
    match text.chars().next() {
        Some(first) if first.is_lowercase() && !looks_technical_start(text) => {
            first.to_uppercase().collect::<String>() + &text[first.len_utf8()..]
        }
        _ => text.to_string(),
    }
}

/// Texto técnico (caminho, endereço, e-mail, flag): não se mexe na primeira letra.
fn looks_technical_start(text: &str) -> bool {
    let token: String = text.chars().take_while(|c| !c.is_whitespace()).collect();
    if token.is_empty() {
        return false;
    }
    if token.starts_with('-') || token.starts_with('/') || token.starts_with('\\') {
        return true;
    }
    if token.contains("://") || token.contains(['/', '\\', '@', '_']) {
        return true;
    }
    // Ponto no meio da palavra ("arquivo.txt"), não no começo nem no fim.
    let chars: Vec<char> = token.chars().collect();
    chars
        .iter()
        .position(|c| *c == '.')
        .is_some_and(|i| i >= 1 && i < chars.len() - 1)
}

fn should_keep_capital(text: &str, protected: &HashSet<String>) -> bool {
    let word: String = text
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '\'' || *c == '’')
        .collect();
    let Some(first) = word.chars().next() else {
        return true;
    };
    if !first.is_uppercase() {
        return true;
    }
    if word == "I" || word.starts_with("I'") || word.starts_with("I’") {
        return true;
    }
    // Siglas ("API", "CPF") e marcas com maiúscula no meio ("GodSpeak", "WhatsApp").
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() >= 2 && letters.iter().skip(1).any(|c| c.is_uppercase()) {
        return true;
    }
    protected.contains(&word)
}

fn adjust_case(text: &str, before: &str, protected: &HashSet<String>) -> String {
    let Some(first) = text.chars().next() else {
        return String::new();
    };
    let rest = &text[first.len_utf8()..];
    if needs_sentence_start(before) {
        if first.is_lowercase() && !looks_technical_start(text) {
            return first.to_uppercase().collect::<String>() + rest;
        }
    } else if first.is_uppercase() && !should_keep_capital(text, protected) {
        return first.to_lowercase().collect::<String>() + rest;
    }
    text.to_string()
}

/// Ditado entrando no meio de uma frase não termina com ponto.
fn adjust_trailing_period(text: &str, after: &str) -> String {
    if !text.ends_with('.') || text.ends_with("..") {
        return text.to_string();
    }
    let after = after.trim_start_matches([' ', '\t', '\u{00A0}']);
    let Some(next) = after.chars().next() else {
        return text.to_string();
    };
    let without_dot = &text[..text.len() - 1];
    let last_word: String = without_dot
        .chars()
        .rev()
        .take_while(|c| c.is_alphabetic())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>()
        .to_lowercase();
    if ABBREVIATIONS.contains(&last_word.as_str()) {
        return text.to_string();
    }
    if next == '.' || next.is_lowercase() || ",;:)]}»”’".contains(next) {
        without_dot.to_string()
    } else {
        text.to_string()
    }
}

fn leading_spacer(before: &str, text: &str) -> &'static str {
    let (Some(prev), Some(first)) = (before.chars().last(), text.chars().next()) else {
        return "";
    };
    if prev.is_whitespace() || "([{«“‘/".contains(prev) {
        return "";
    }
    if prev == '-' {
        let mut rev = before.chars().rev();
        rev.next();
        if rev.next().is_some_and(|c| c.is_alphanumeric()) {
            return "";
        }
    }
    if ".,;:!?…)]}»”’".contains(first) {
        return "";
    }
    " "
}

fn trailing_spacer(text: &str, after: &str) -> &'static str {
    let (Some(last), Some(next)) = (text.chars().last(), after.chars().next()) else {
        return "";
    };
    if next.is_whitespace() || last.is_whitespace() || "([{«“‘/".contains(last) {
        return "";
    }
    if ".,;:!?…)]}»”’\"'".contains(next) {
        return "";
    }
    " "
}

/// O texto pronto para colar: com espaço antes e/ou depois quando precisa. Se a IA
/// já viu o contexto (`ai_used_context`), a primeira letra é decisão dela e fica.
pub fn prepare(
    text: &str,
    before: &str,
    after: &str,
    ai_used_context: bool,
    protected: &HashSet<String>,
) -> String {
    let mut body = text.trim().to_string();
    if body.is_empty() {
        return String::new();
    }
    if !ai_used_context {
        body = adjust_case(&body, before, protected);
    } else if at_line_start(before) {
        // A IA às vezes se confunde com a vírgula da linha de cima ("Boa tarde,")
        // e começa em minúscula. Em começo de linha a maiúscula é regra.
        body = capitalize_line_start(&body);
    }
    body = adjust_trailing_period(&body, after);
    let lead = leading_spacer(before, &body);
    let trail = trailing_spacer(&body, after);
    format!("{lead}{body}{trail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> HashSet<String> {
        HashSet::new()
    }

    #[test]
    fn adds_a_space_after_a_full_stop() {
        assert_eq!(
            prepare(
                "Outra coisa é isso.",
                "Eu escrevi um texto.",
                "",
                false,
                &none()
            ),
            " Outra coisa é isso."
        );
    }

    #[test]
    fn no_extra_space_when_the_text_already_ends_with_one() {
        assert_eq!(
            prepare("Oi, tudo bem?", "Olá. ", "", false, &none()),
            "Oi, tudo bem?"
        );
    }

    #[test]
    fn starts_with_a_capital_in_an_empty_field() {
        assert_eq!(
            prepare("olá, tudo bem?", "", "", false, &none()),
            "Olá, tudo bem?"
        );
    }

    #[test]
    fn starts_lowercase_in_the_middle_of_a_sentence() {
        assert_eq!(
            prepare("Também vou", "Eu acho que ", "", false, &none()),
            "também vou"
        );
        // Depois de uma vírgula, também.
        assert_eq!(prepare("Mas", "Oi,", "", false, &none()), " mas");
    }

    #[test]
    fn keeps_proper_nouns_and_acronyms() {
        assert_eq!(
            prepare("API nova", "Eu uso a ", "", false, &none()),
            "API nova"
        );
        assert_eq!(
            prepare("GodSpeak é bom", "Eu uso o ", "", false, &none()),
            "GodSpeak é bom"
        );
        let mut protected = HashSet::new();
        protected.insert("Maria".to_string());
        assert_eq!(
            prepare("Maria chegou", "Ontem ", "", false, &protected),
            "Maria chegou"
        );
    }

    #[test]
    fn capital_is_untouched_when_the_ai_saw_the_context() {
        assert_eq!(
            prepare("Maria chegou", "Ontem ", "", true, &none()),
            "Maria chegou"
        );
    }

    #[test]
    fn a_new_line_starts_with_a_capital_even_when_the_ai_chose_lowercase() {
        // "Boa tarde," + linhas em branco, e a IA devolveu minúscula.
        assert_eq!(
            prepare("olá, tudo bem?", "Boa tarde,\n\n", "", true, &none()),
            "Olá, tudo bem?"
        );
        // Mesma frase (sem quebra de linha): a decisão da IA continua valendo.
        assert_eq!(
            prepare("olá, tudo bem?", "Boa tarde,", "", true, &none()),
            " olá, tudo bem?"
        );
    }

    #[test]
    fn drops_the_full_stop_inside_a_sentence() {
        assert_eq!(
            prepare(
                "meio do texto.",
                "Isto é o ",
                " fim da frase.",
                true,
                &none()
            ),
            "meio do texto"
        );
    }

    #[test]
    fn spaces_around_text_inserted_between_words() {
        assert_eq!(prepare("novo", "Antes", "depois", true, &none()), " novo ");
    }

    #[test]
    fn no_space_after_an_opening_bracket_or_before_punctuation() {
        assert_eq!(prepare("texto", "(", "", true, &none()), "texto");
        assert_eq!(prepare(", e mais", "Oi", "", true, &none()), ", e mais");
    }

    #[test]
    fn technical_text_keeps_its_first_letter() {
        assert_eq!(
            prepare("arquivo.txt está aqui", "", "", false, &none()),
            "arquivo.txt está aqui"
        );
    }

    #[test]
    fn protected_terms_come_from_vocabulary_and_replacements() {
        let terms = protected_terms(
            &["Claude Code".to_string(), "minúscula".to_string()],
            "cloud code -> Claude Code\nfoo = Bar",
        );
        assert!(terms.contains("Claude"));
        assert!(terms.contains("Bar"));
        assert!(!terms.contains("minúscula"));
    }
}
