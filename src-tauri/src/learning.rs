//! GodSpeak: aprender com as correções do usuário (igual ao Android).
//!
//! Depois que um ditado é colado, olhamos o campo de texto por alguns minutos.
//! Se o usuário corrigir um nome ou termo no próprio texto, a troca entra nas
//! "Correções" e a palavra certa nas "Palavras incomuns". Só valem trocas
//! pequenas de nomes e termos, nunca reescritas, e nunca em campos de senha.

use crate::settings::{get_settings, write_settings};
use log::{debug, info};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const MAX_TOKENS: usize = 400;
const MAX_WORDS_PER_SIDE: usize = 3;
const MAX_CHANGED_WORDS: usize = 12;
const MAX_HUNKS: usize = 3;
const MIN_LETTERS: usize = 4;

/// Quanto tempo depois do ditado o campo continua sendo observado.
const LEARN_WINDOW: Duration = Duration::from_secs(3 * 60);
/// De quanto em quanto tempo olhar o campo.
const POLL: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub heard: String,
    pub meant: String,
}

fn core(token: &str) -> &str {
    token.trim_matches(|c: char| !c.is_alphanumeric())
}

fn tokens(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(core)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![0; b.len() + 1];
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// As correções que o usuário fez entre `before` (o que inserimos) e `after` (o que o campo tem agora).
pub fn learn(before: &str, after: &str) -> Vec<Fix> {
    let a = tokens(before);
    let b = tokens(after);
    if a.is_empty() || b.is_empty() || a.len() > MAX_TOKENS || b.len() > MAX_TOKENS {
        return Vec::new();
    }
    // O campo foi limpo ou trocado (mensagem enviada, texto novo): nada a aprender.
    if b.len() * 2 < a.len() || a == b {
        return Vec::new();
    }

    // Maior subsequência comum entre as palavras; o resto vira "trechos" alterados.
    let mut lcs = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    // (início_a, fim_a, início_b, fim_b)
    let mut hunks: Vec<(usize, usize, usize, usize)> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    let mut open: Option<(usize, usize)> = None;
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            if let Some((oi, oj)) = open.take() {
                hunks.push((oi, i, oj, j));
            }
            i += 1;
            j += 1;
        } else {
            if open.is_none() {
                open = Some((i, j));
            }
            if j < b.len() && (i >= a.len() || lcs[i][j + 1] >= lcs[i + 1][j]) {
                j += 1;
            } else {
                i += 1;
            }
        }
    }
    if let Some((oi, oj)) = open.take() {
        hunks.push((oi, i, oj, j));
    }

    if hunks.len() > MAX_HUNKS {
        return Vec::new();
    }
    let changed: usize = hunks.iter().map(|h| (h.1 - h.0) + (h.3 - h.2)).sum();
    if changed > MAX_CHANGED_WORDS {
        return Vec::new();
    }

    let mut fixes: Vec<Fix> = Vec::new();
    for (a0, a1, b0, b1) in hunks {
        let old_words = &a[a0..a1];
        let new_words = &b[b0..b1];
        if old_words.is_empty() || new_words.is_empty() {
            continue;
        }
        if old_words.len() > MAX_WORDS_PER_SIDE || new_words.len() > MAX_WORDS_PER_SIDE {
            continue;
        }
        let heard = old_words.join(" ");
        let meant = new_words.join(" ");
        let nh = norm(&heard);
        let nm = norm(&meant);
        if nh.chars().count() < MIN_LETTERS || nm.chars().count() < MIN_LETTERS {
            continue;
        }
        // Nomes e termos têm letra maiúscula ou número; reescritas de palavras comuns não valem.
        if !meant
            .chars()
            .any(|c| c.is_uppercase() || c.is_ascii_digit() || c.is_numeric())
        {
            continue;
        }
        let sentence_start = b0 == 0;
        if nh == nm && sentence_start {
            continue;
        }
        let longest = nh.chars().count().max(nm.chars().count());
        let limit = ((longest as f64 * 0.45) as usize).max(1);
        if nh != nm && distance(&nh, &nm) > limit {
            continue;
        }
        // Só trocar maiúscula/minúscula de uma palavra comum ("casa" -> "Casa") é ambíguo demais.
        if heard.to_lowercase() == meant.to_lowercase() {
            continue;
        }
        let fix = Fix {
            heard: heard.to_lowercase(),
            meant,
        };
        if !fixes.contains(&fix) {
            fixes.push(fix);
        }
    }
    fixes
}

/// Guarda as correções nas "Correções" e na lista de "Palavras incomuns"; devolve as que eram novas.
pub fn save(app: &AppHandle, fixes: &[Fix]) -> Vec<Fix> {
    let mut settings = get_settings(app);
    let mut rules: Vec<String> = settings
        .text_replacements
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    let mut known: Vec<String> = rules
        .iter()
        .filter_map(|line| {
            let (from, _) = line.split_once("->").or_else(|| line.split_once("=>"))?;
            Some(from.trim().to_lowercase())
        })
        .collect();
    let mut added = Vec::new();
    for fix in fixes {
        if known.contains(&fix.heard) {
            continue;
        }
        rules.push(format!("{} -> {}", fix.heard, fix.meant));
        known.push(fix.heard.clone());
        added.push(fix.clone());
        if !settings.custom_words.iter().any(|w| {
            w.eq_ignore_ascii_case(&fix.meant) || w.to_lowercase() == fix.meant.to_lowercase()
        }) {
            settings.custom_words.push(fix.meant.clone());
        }
    }
    if !added.is_empty() {
        settings.text_replacements = rules.join("\n");
        write_settings(app, settings);
    }
    added
}

/// Cada ditado novo cancela a observação do anterior.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Começa a observar o campo de texto depois que um ditado foi colado.
pub fn start_watching(app: &AppHandle) {
    if !get_settings(app).learn_corrections {
        return;
    }
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    let app_exe = crate::foreground::dictation_app();
    std::thread::spawn(move || {
        // Dá tempo de a colagem aparecer no campo.
        std::thread::sleep(Duration::from_millis(900));
        let Some(first) = crate::text_context::read_focused(0) else {
            debug!("learning: the focused field does not expose its text; nothing to watch");
            return;
        };
        if first.password {
            return;
        }
        let mut snapshot = first.whole;
        let mut last_seen = snapshot.clone();
        let mut stable_polls = 0u32;
        let started = Instant::now();
        while started.elapsed() < LEARN_WINDOW && GENERATION.load(Ordering::SeqCst) == generation {
            std::thread::sleep(POLL);
            if !get_settings(&app).learn_corrections {
                return;
            }
            // Só enquanto o usuário continua no mesmo programa.
            if crate::foreground::foreground_exe() != app_exe {
                continue;
            }
            let Some(now) = crate::text_context::read_focused(0) else {
                continue;
            };
            if now.password {
                return;
            }
            if now.whole != last_seen {
                last_seen = now.whole.clone();
                stable_polls = 0;
                continue;
            }
            stable_polls += 1;
            // O texto parou de mudar (o usuário terminou de editar) e é diferente do último que avaliamos.
            if stable_polls == 2 && now.whole != snapshot {
                let fixes = learn(&snapshot, &now.whole);
                snapshot = now.whole;
                if fixes.is_empty() {
                    continue;
                }
                let added = save(&app, &fixes);
                if !added.is_empty() {
                    let shown = added
                        .iter()
                        .take(2)
                        .map(|f| format!("{} → {}", f.heard, f.meant))
                        .collect::<Vec<_>>()
                        .join("; ");
                    info!("learning: learned {} correction(s): {}", added.len(), shown);
                    let _ = app.emit("correction-learned", shown);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(heard: &str, meant: &str) -> Fix {
        Fix {
            heard: heard.into(),
            meant: meant.into(),
        }
    }

    #[test]
    fn learns_a_name_fix() {
        assert_eq!(
            learn("abri o hike vision ontem", "abri o Hikvision ontem"),
            vec![fix("hike vision", "Hikvision")]
        );
    }

    #[test]
    fn ignores_plain_word_rewrites() {
        assert!(learn("eu gosto de casa", "eu adoro de casa").is_empty());
    }

    #[test]
    fn ignores_pure_capitalization_of_plain_words() {
        assert!(learn("vamos para casa agora", "vamos para Casa agora").is_empty());
    }

    #[test]
    fn ignores_when_the_field_was_cleared() {
        assert!(learn("uma frase bem comprida que foi digitada", "ok").is_empty());
    }

    #[test]
    fn no_change_learns_nothing() {
        assert!(learn("igual ao outro", "igual ao outro").is_empty());
    }
}
