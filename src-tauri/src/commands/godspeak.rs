//! GodSpeak: comandos das funções novas (nuvem, regras por programa, correções, números).

use crate::settings::{get_settings, write_settings, AppSettings};
use tauri::AppHandle;

/// Opções que a tela pode mudar por `update_godspeak_setting`.
const GODSPEAK_KEYS: &[&str] = &[
    "transcription_engine",
    "cloud_stt_provider_id",
    "cloud_stt_models",
    "post_process_app_mode",
    "post_process_apps",
    "text_replacements",
    "numbers_to_digits",
    "post_process_same_account",
    "learn_corrections",
    "copy_when_no_field",
];

/// Muda uma opção do GodSpeak. `value_json` é o valor em JSON (por exemplo `"cloud"` ou `["chrome.exe"]`).
#[tauri::command]
#[specta::specta]
pub fn update_godspeak_setting(
    app: AppHandle,
    key: String,
    value_json: String,
) -> Result<(), String> {
    if !GODSPEAK_KEYS.contains(&key.as_str()) {
        return Err(format!("unknown setting: {key}"));
    }
    let value: serde_json::Value =
        serde_json::from_str(&value_json).map_err(|e| format!("invalid value: {e}"))?;
    let mut json = serde_json::to_value(get_settings(&app)).map_err(|e| e.to_string())?;
    json.as_object_mut()
        .ok_or_else(|| "configurações inválidas".to_string())?
        .insert(key, value);
    let mut updated: AppSettings =
        serde_json::from_value(json).map_err(|e| format!("invalid value: {e}"))?;
    // Com "mesma conta", a limpeza acompanha o provedor da transcrição na nuvem.
    updated.sync_cleanup_account();
    write_settings(&app, updated);
    Ok(())
}

/// Teste da conta de transcrição na nuvem: manda 1 s de silêncio e diz se a API respondeu.
#[tauri::command]
#[specta::specta]
pub async fn test_cloud_transcription(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::cloud_stt::test(&get_settings(&app)).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Teste da conta da limpeza com IA: pede uma resposta curta ao modelo escolhido.
#[tauri::command]
#[specta::specta]
pub async fn test_post_process_account(app: AppHandle) -> Result<String, String> {
    let settings = get_settings(&app);
    let provider = settings
        .active_post_process_provider()
        .cloned()
        .ok_or_else(|| "@cloud.noProvider".to_string())?;
    let model = settings
        .post_process_models
        .get(&provider.id)
        .cloned()
        .unwrap_or_default();
    if model.trim().is_empty() {
        return Err(format!("@cloud.missingModel|{}", provider.label));
    }
    let key = settings
        .post_process_api_keys
        .get(&provider.id)
        .cloned()
        .unwrap_or_default();
    if key.trim().is_empty() && provider.id != "custom" {
        return Err(format!("@cloud.missingKey|{}", provider.label));
    }
    let disable_reasoning = matches!(provider.id.as_str(), "custom" | "openrouter");
    match crate::llm_client::send_chat_completion(
        &provider,
        key,
        &model,
        "Reply with only the word: ok".to_string(),
        disable_reasoning,
    )
    .await
    {
        Ok(Some(text)) => Ok(format!(
            "@cloud.testReply|{}|{}",
            provider.label,
            text.trim()
        )),
        Ok(None) => Err(format!("@cloud.noText|{}", provider.label)),
        Err(e) => Err(e.to_string()),
    }
}

/// Programas com janela aberta agora (nomes dos .exe), para escolher em quais a limpeza vale.
#[tauri::command]
#[specta::specta]
pub fn list_running_apps() -> Vec<String> {
    crate::foreground::running_apps()
}
