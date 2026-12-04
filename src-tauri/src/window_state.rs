//! Lembra o tamanho, a posição e o estado (maximizada ou não) da janela
//! principal entre uma abertura e outra do programa.
//!
//! Esconder a janela na bandeja e mostrá-la de novo já mantém o tamanho, porque
//! ela só é escondida, não destruída. O que faltava era guardar em disco, para
//! que a próxima abertura do zero use o último tamanho.

use crate::portable;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Window, WindowEvent,
};

const FILE_NAME: &str = "window_state.json";
const MAIN_LABEL: &str = "main";
/// Arrastar a borda dispara dezenas de eventos: só grava quando para de mexer.
const SAVE_DELAY: Duration = Duration::from_millis(600);

/// Medidas em pixels físicos: `size` é a área interna, `x`/`y` o canto superior
/// esquerdo da janela. Sempre do tamanho normal (não maximizado).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
struct WindowState {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    maximized: bool,
}

/// Cada mudança de tamanho/posição passa a ser a mais recente; só a última
/// espera terminar o atraso e grava.
static LATEST_CHANGE: AtomicU64 = AtomicU64::new(0);

fn state_path(app: &AppHandle) -> Option<PathBuf> {
    portable::resolve_app_data(app, FILE_NAME).ok()
}

fn load(app: &AppHandle) -> Option<WindowState> {
    let text = std::fs::read_to_string(state_path(app)?).ok()?;
    serde_json::from_str(&text).ok()
}

fn store(app: &AppHandle, state: &WindowState) {
    let Some(path) = state_path(app) else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(state) {
        Ok(text) => {
            if let Err(e) = std::fs::write(&path, text) {
                log::warn!("Failed to save window state: {e}");
            }
        }
        Err(e) => log::warn!("Failed to encode window state: {e}"),
    }
}

/// Grava o estado atual da janela. Minimizada não conta: o Windows a joga para
/// uma posição fora da tela (-32000) e o tamanho não é o que a pessoa escolheu.
fn save(window: &Window) {
    if window.is_minimized().unwrap_or(false) {
        return;
    }
    let app = window.app_handle();
    let maximized = window.is_maximized().unwrap_or(false);
    let previous = load(app);

    let state = if maximized {
        // Maximizada: guarda só a flag e mantém o último tamanho normal, para
        // que "restaurar" volte ao que a pessoa tinha escolhido.
        match previous {
            Some(prev) => WindowState {
                maximized: true,
                ..prev
            },
            None => match current_geometry(window, true) {
                Some(state) => state,
                None => return,
            },
        }
    } else {
        match current_geometry(window, false) {
            Some(state) => state,
            None => return,
        }
    };

    if previous != Some(state) {
        store(app, &state);
    }
}

fn current_geometry(window: &Window, maximized: bool) -> Option<WindowState> {
    let size = window.inner_size().ok()?;
    let position = window.outer_position().ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some(WindowState {
        width: size.width,
        height: size.height,
        x: position.x,
        y: position.y,
        maximized,
    })
}

/// Chamado a cada evento de janela: acompanha a principal.
pub fn track(window: &Window, event: &WindowEvent) {
    if window.label() != MAIN_LABEL {
        return;
    }
    match event {
        WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
            let ticket = LATEST_CHANGE.fetch_add(1, Ordering::SeqCst) + 1;
            let window = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(SAVE_DELAY);
                if LATEST_CHANGE.load(Ordering::SeqCst) == ticket {
                    save(&window);
                }
            });
        }
        // Fechar esconde na bandeja: é o último momento em que a pessoa mexeu.
        WindowEvent::CloseRequested { .. } => save(window),
        _ => {}
    }
}

/// Grava o estado da janela principal agora (ao sair do programa).
pub fn save_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_LABEL) {
        save(&window.as_ref().window());
    }
}

/// Aplica o último tamanho e posição à janela recém-criada, ainda escondida.
/// Se a posição guardada não cabe mais em nenhum monitor (monitor removido,
/// resolução trocada), usa o tamanho mas centraliza.
pub fn restore(app: &AppHandle, window: &WebviewWindow) {
    let Some(state) = load(app) else { return };

    let monitors = window.available_monitors().unwrap_or_default();
    // Monitor que contém o centro da janela guardada.
    let center = (
        state.x as i64 + state.width as i64 / 2,
        state.y as i64 + state.height as i64 / 2,
    );
    let home = monitors.iter().find(|m| {
        let p = m.position();
        let s = m.size();
        center.0 >= p.x as i64
            && center.0 < p.x as i64 + s.width as i64
            && center.1 >= p.y as i64
            && center.1 < p.y as i64 + s.height as i64
    });

    match home {
        Some(monitor) => {
            let p = monitor.position();
            let s = monitor.size();
            // Nunca maior que o monitor, e inteira dentro dele.
            let width = state.width.min(s.width);
            let height = state.height.min(s.height);
            let x = state.x.clamp(p.x, p.x + (s.width - width) as i32);
            let y = state.y.clamp(p.y, p.y + (s.height - height) as i32);
            let _ = window.set_size(PhysicalSize::new(width, height));
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
        None => {
            let (width, height) = match window.primary_monitor() {
                Ok(Some(m)) => (
                    state.width.min(m.size().width),
                    state.height.min(m.size().height),
                ),
                _ => (state.width, state.height),
            };
            let _ = window.set_size(PhysicalSize::new(width, height));
            let _ = window.center();
        }
    }

    if state.maximized {
        let _ = window.maximize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_through_json() {
        let state = WindowState {
            width: 1280,
            height: 900,
            x: -1920,
            y: 40,
            maximized: true,
        };
        let text = serde_json::to_string(&state).unwrap();
        assert_eq!(serde_json::from_str::<WindowState>(&text).unwrap(), state);
    }

    #[test]
    fn broken_file_is_ignored() {
        assert!(serde_json::from_str::<WindowState>("{ not json").is_err());
    }
}
