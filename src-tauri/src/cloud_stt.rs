//! GodSpeak: transcrição na nuvem. Manda o áudio para qualquer API compatível com a da OpenAI
//! (`POST {base}/audio/transcriptions`, como o Groq e a própria OpenAI) e devolve o texto bruto.
//! O texto passa depois pelos mesmos ajustes locais da transcrição no computador (hesitações,
//! palavras personalizadas, correções, números).

use crate::settings::AppSettings;
use anyhow::{anyhow, Result};
use std::future::Future;
use std::io::Cursor;
use std::time::Duration;

/// Tempo máximo de uma transcrição na nuvem (conexão + envio + resposta).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);

/// Roda uma tarefa assíncrona de qualquer contexto, inclusive de dentro do runtime do Tauri,
/// numa thread própria com um runtime pequeno (bloquear o runtime principal travaria o app).
fn run_blocking<F, T>(fut: F) -> T
where
    F: Future<Output = T> + Send,
    T: Send,
{
    std::thread::scope(|s| {
        s.spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime da nuvem")
                .block_on(fut)
        })
        .join()
        .expect("thread da nuvem")
    })
}

/// Áudio 16 kHz mono (f32) -> WAV de 16 bits na memória.
fn to_wav(samples: &[f32]) -> Result<Vec<u8>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = Cursor::new(Vec::with_capacity(samples.len() * 2 + 44));
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for &s in samples {
            writer.write_sample((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        }
        writer.finalize()?;
    }
    Ok(cursor.into_inner())
}

/// Endereço base, chave e modelo da nuvem, já conferidos.
struct Account {
    base_url: String,
    api_key: String,
    model: String,
    provider_label: String,
}

fn account(settings: &AppSettings) -> Result<Account> {
    let id = settings.cloud_stt_provider_id.clone();
    let provider = settings
        .post_process_providers
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| anyhow!("@cloud.providerNotFound|{id}"))?;
    let api_key = settings
        .post_process_api_keys
        .get(&id)
        .cloned()
        .unwrap_or_default();
    if api_key.trim().is_empty() && id != "custom" {
        return Err(anyhow!("@cloud.missingKey|{}", provider.label));
    }
    let model = settings
        .cloud_stt_models
        .get(&id)
        .cloned()
        .unwrap_or_default();
    if model.trim().is_empty() {
        return Err(anyhow!("@cloud.missingModel|{}", provider.label));
    }
    Ok(Account {
        base_url: provider.base_url.trim_end_matches('/').to_string(),
        api_key,
        model,
        provider_label: provider.label.clone(),
    })
}

async fn send(
    account: &Account,
    wav: Vec<u8>,
    language: Option<&str>,
    prompt: Option<String>,
) -> Result<String> {
    let part = reqwest::multipart::Part::bytes(wav)
        .file_name("audio.wav")
        .mime_str("audio/wav")?;
    let mut form = reqwest::multipart::Form::new()
        .part("file", part)
        .text("model", account.model.clone())
        .text("response_format", "json");
    if let Some(language) = language {
        form = form.text("language", language.to_string());
    }
    // O Whisper trata o "prompt" como texto anterior: puxa a escrita para esses termos.
    if let Some(prompt) = prompt {
        form = form.text("prompt", prompt);
    }
    let client = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()?;
    let mut request = client
        .post(format!("{}/audio/transcriptions", account.base_url))
        .multipart(form);
    if !account.api_key.trim().is_empty() {
        request = request.bearer_auth(account.api_key.trim());
    }
    let response = request.send().await?;
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["error"]["message"].as_str().map(str::to_string))
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(anyhow!("{}: {message}", account.provider_label));
    }
    let json: serde_json::Value = serde_json::from_str(&body)?;
    Ok(json["text"].as_str().unwrap_or_default().trim().to_string())
}

/// Transcreve [samples] (16 kHz mono) na nuvem. Bloqueia até a resposta.
pub fn transcribe(settings: &AppSettings, samples: &[f32]) -> Result<String> {
    let account = account(settings)?;
    let wav = to_wav(samples)?;
    let language = match settings.selected_language.as_str() {
        "" | "auto" => None,
        other => Some(
            other
                .split(['-', '_'])
                .next()
                .unwrap_or(other)
                .to_lowercase(),
        ),
    };
    let prompt = if settings.custom_words.is_empty() {
        None
    } else {
        Some(settings.custom_words.join(", "))
    };
    run_blocking(send(&account, wav, language.as_deref(), prompt))
}

/// Teste da conta: manda 1 s de silêncio, como o ditado manda, e diz se a API respondeu.
pub fn test(settings: &AppSettings) -> Result<String> {
    let account = account(settings)?;
    let wav = to_wav(&vec![0.0f32; 16_000])?;
    run_blocking(send(&account, wav, None, None))?;
    Ok(format!(
        "@cloud.testOk|{}|{}",
        account.provider_label, account.model
    ))
}
