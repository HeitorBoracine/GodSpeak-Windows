//! GodSpeak: modelo reserva da limpeza com IA.
//!
//! Quando o modelo escolhido bate o limite do provedor (erro 429), some do ar (404)
//! ou fica sobrecarregado (5xx), a limpeza tenta o próximo da lista em vez de colar
//! o texto sem limpar. Cada modelo tem a sua própria cota, então revezar entre eles
//! multiplica o que dá para usar por dia. Só vale quando a opção está ligada.

use crate::settings::AppSettings;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Quantos modelos, no máximo, são tentados por limpeza (o escolhido e os reservas).
const MAX_ATTEMPTS: usize = 4;

/// Reservas por provedor, do que costuma limpar melhor para o que costuma limpar pior.
/// Só a Groq tem lista: é onde cada modelo tem a sua cota diária separada. São os modelos
/// de chat da conta gratuita hoje (o llama-3.3-70b foi aposentado lá).
fn fallback_models(provider_id: &str) -> &'static [&'static str] {
    match provider_id {
        "groq" => &[
            "openai/gpt-oss-120b",
            "qwen/qwen3.8-27b",
            "openai/gpt-oss-20b",
        ],
        _ => &[],
    }
}

/// Modelos que bateram o limite, e até quando ficam de fora. Assim os ditados
/// seguintes não gastam uma requisição à toa no modelo que já se sabe esgotado.
fn cooldowns() -> &'static Mutex<HashMap<String, Instant>> {
    static COOLDOWNS: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    COOLDOWNS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cooling_down(model: &str) -> bool {
    cooldowns()
        .lock()
        .map(|map| {
            map.get(&model.to_lowercase())
                .is_some_and(|until| *until > Instant::now())
        })
        .unwrap_or(false)
}

/// Quais modelos tentar, em ordem. Sem reserva ligada (ou sem lista para o provedor),
/// é só o escolhido.
pub fn candidates(settings: &AppSettings, provider_id: &str, selected: &str) -> Vec<String> {
    let mut list = vec![selected.to_string()];
    if settings.post_process_fallback {
        for model in fallback_models(provider_id) {
            if list.len() >= MAX_ATTEMPTS {
                break;
            }
            if !list.iter().any(|m| m.eq_ignore_ascii_case(model)) {
                list.push((*model).to_string());
            }
        }
    }
    if list.len() == 1 {
        return list;
    }
    // Pula os que se sabe esgotados, mas nunca fica sem nenhum para tentar.
    let ready: Vec<String> = list.iter().filter(|m| !cooling_down(m)).cloned().collect();
    if ready.is_empty() {
        list
    } else {
        ready
    }
}

/// Status HTTP de um erro no formato `API request failed with status 429 Too Many Requests: ...`.
pub fn api_error_status(error: &str) -> Option<u16> {
    let rest = error.split("with status ").nth(1)?;
    rest.split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// O erro pede para tentar outro modelo? Limite (429), modelo que não existe para a
/// conta (404) ou provedor sobrecarregado (500, 502, 503, 504).
pub fn should_try_next(error: &str) -> bool {
    matches!(
        api_error_status(error),
        Some(404 | 429 | 500 | 502 | 503 | 504)
    )
}

/// Anota que o modelo não deve ser tentado por um tempo.
pub fn note_failure(model: &str, error: &str) {
    let secs = match api_error_status(error) {
        Some(429) => wait_seconds(error).unwrap_or(60).clamp(5, 3600),
        Some(404) => 3600,
        _ => 30,
    };
    if let Ok(mut map) = cooldowns().lock() {
        map.insert(
            model.to_lowercase(),
            Instant::now() + Duration::from_secs(secs),
        );
    }
}

/// "Please try again in 14m24s." vira o texto `14m24s`.
fn wait_text(error: &str) -> Option<String> {
    let rest = error.split("try again in ").nth(1)?;
    let text = rest
        .split(|c: char| c.is_whitespace() || c == '"')
        .next()?
        .trim_end_matches('.');
    (!text.is_empty()).then(|| text.to_string())
}

/// Converte `1h2m3.5s`, `14m24s`, `30s` ou `250ms` em segundos.
fn wait_seconds(error: &str) -> Option<u64> {
    let text = wait_text(error)?;
    let mut total = 0.0_f64;
    let mut number = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() || c == '.' {
            number.push(c);
            continue;
        }
        let value: f64 = number.parse().ok()?;
        number.clear();
        match c {
            'h' => total += value * 3600.0,
            'm' if chars.peek() == Some(&'s') => {
                chars.next();
                total += value / 1000.0;
            }
            'm' => total += value * 60.0,
            's' => total += value,
            _ => return None,
        }
    }
    Some(total.ceil() as u64)
}

/// Transforma o erro cru do provedor em uma mensagem com código (`@cloud.rateLimitDay|modelo|tempo`),
/// que a tela traduz. Erro que não é conhecido passa como veio.
pub fn explain_error(error: &str, model: &str) -> String {
    match api_error_status(error) {
        Some(429) => {
            let lower = error.to_lowercase();
            let kind = if lower.contains("per day")
                || lower.contains("(rpd)")
                || lower.contains("(tpd)")
            {
                "rateLimitDay"
            } else if lower.contains("per minute")
                || lower.contains("(rpm)")
                || lower.contains("(tpm)")
            {
                "rateLimitMinute"
            } else {
                "rateLimit"
            };
            match wait_text(error) {
                Some(wait) => format!("@cloud.{kind}|{model}|{wait}"),
                None => format!("@cloud.{kind}NoWait|{model}"),
            }
        }
        Some(401 | 403) => "@cloud.invalidKey".to_string(),
        Some(404) => format!("@cloud.modelNotFound|{model}"),
        Some(500 | 502 | 503 | 504) => format!("@cloud.serverBusy|{model}"),
        _ => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROQ_RPD: &str = r#"API request failed with status 429 Too Many Requests: {"error":{"message":"Rate limit reached for model `openai/gpt-oss-120b` in organization `org_x` service tier `on_demand` on requests per day (RPD): Limit 100, Used 100, Requested 1. Please try again in 14m24s. Need more tokens? Upgrade to Dev Tier today at https://console.groq.com/settings/billing","type":"requests","code":"rate_limit_exceeded"}}"#;

    fn settings(fallback: bool) -> AppSettings {
        let mut settings = crate::settings::get_default_settings();
        settings.post_process_fallback = fallback;
        settings
    }

    #[test]
    fn reads_status_and_wait_from_groq_error() {
        assert_eq!(api_error_status(GROQ_RPD), Some(429));
        assert_eq!(wait_text(GROQ_RPD).as_deref(), Some("14m24s"));
        assert_eq!(wait_seconds(GROQ_RPD), Some(14 * 60 + 24));
        assert!(should_try_next(GROQ_RPD));
    }

    #[test]
    fn wait_formats_are_understood() {
        let e = |t: &str| format!("status 429 x. Please try again in {t}. ok");
        assert_eq!(wait_seconds(&e("30s")), Some(30));
        assert_eq!(wait_seconds(&e("1h2m3s")), Some(3723));
        assert_eq!(wait_seconds(&e("250ms")), Some(1));
        assert_eq!(wait_seconds(&e("7.5s")), Some(8));
    }

    #[test]
    fn only_limit_and_availability_errors_try_the_next_model() {
        assert!(!should_try_next(
            "API request failed with status 401 Unauthorized: x"
        ));
        assert!(!should_try_next(
            "API request failed with status 400 Bad Request: x"
        ));
        assert!(should_try_next(
            "API request failed with status 503 Service Unavailable: x"
        ));
        assert!(should_try_next(
            "API request failed with status 404 Not Found: x"
        ));
        assert!(!should_try_next("HTTP request failed (kind: connect)"));
    }

    #[test]
    fn errors_become_translatable_codes() {
        assert_eq!(
            explain_error(GROQ_RPD, "openai/gpt-oss-120b"),
            "@cloud.rateLimitDay|openai/gpt-oss-120b|14m24s"
        );
        assert_eq!(
            explain_error("API request failed with status 401 Unauthorized: x", "m"),
            "@cloud.invalidKey"
        );
        assert_eq!(explain_error("algo estranho", "m"), "algo estranho");
    }

    #[test]
    fn fallback_follows_the_setting_and_provider() {
        let on = candidates(&settings(true), "groq", "openai/gpt-oss-20b");
        assert_eq!(on[0], "openai/gpt-oss-20b");
        assert_eq!(on.len(), 3);
        assert!(on.len() <= MAX_ATTEMPTS);
        assert!(!on[1..].iter().any(|m| m == "openai/gpt-oss-20b"));

        assert_eq!(
            candidates(&settings(false), "groq", "openai/gpt-oss-20b"),
            vec!["openai/gpt-oss-20b"]
        );
        assert_eq!(
            candidates(&settings(true), "openai", "gpt-4o-mini"),
            vec!["gpt-4o-mini"]
        );
    }

    #[test]
    fn a_limited_model_is_skipped_next_time() {
        let selected = "test-only-limited-model";
        note_failure(selected, GROQ_RPD);
        let list = candidates(&settings(true), "groq", selected);
        assert!(!list.iter().any(|m| m == selected));
        assert!(!list.is_empty());
    }
}
