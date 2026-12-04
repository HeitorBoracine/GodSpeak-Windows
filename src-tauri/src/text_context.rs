//! GodSpeak: ler o texto do campo em foco (pela Automação da Interface do Windows).
//!
//! Serve a duas coisas, como no Android: dar à IA o trecho que já está na caixa
//! antes e depois do cursor (para a limpeza encaixar o texto novo) e comparar o
//! campo depois do ditado para aprender as correções do usuário.
//!
//! Só funciona em programas que expõem o texto à acessibilidade do Windows (Bloco
//! de Notas, Word, a maioria dos apps nativos). Em outros, devolve nada e o ditado
//! segue normalmente, sem contexto.

use std::sync::Mutex;
use std::time::Duration;

/// Texto do campo em foco.
#[derive(Debug, Clone, Default)]
pub struct FieldText {
    /// Antes do cursor (vazio se o programa não diz onde o cursor está).
    pub before: String,
    /// Depois do cursor.
    pub after: String,
    /// O campo inteiro.
    pub whole: String,
    /// Campo de senha: nunca lemos nem aprendemos nada dele.
    pub password: bool,
}

/// Quanto esperar a resposta do programa. Alguns demoram ou travam.
const READ_TIMEOUT: Duration = Duration::from_millis(600);

/// O contexto lido quando o ditado começou (o cursor ainda não mudou).
static CONTEXT: Mutex<Option<FieldText>> = Mutex::new(None);

/// Começa a ler o campo em foco em segundo plano; o resultado fica guardado para
/// [`take_context`]. Chamado quando o ditado começa.
pub fn capture_context_in_background() {
    *CONTEXT.lock().unwrap() = None;
    std::thread::spawn(|| {
        let field = read_focused(200);
        *CONTEXT.lock().unwrap() = field;
    });
}

/// O contexto guardado (e o esquece), com o limite de caracteres de cada lado.
pub fn take_context() -> Option<(String, String)> {
    let field = CONTEXT.lock().unwrap().take()?;
    if field.password {
        return None;
    }
    let before = tail_chars(field.before.trim_end_matches('\u{0}'), 120);
    let after = head_chars(&field.after, 60);
    let before = (!before.trim().is_empty()).then_some(before);
    let after = (!after.trim().is_empty()).then_some(after);
    if before.is_none() && after.is_none() {
        return None;
    }
    Some((before.unwrap_or_default(), after.unwrap_or_default()))
}

fn tail_chars(s: &str, n: usize) -> String {
    let count = s.chars().count();
    s.chars().skip(count.saturating_sub(n)).collect()
}

fn head_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Lê o campo em foco agora. Bloqueia por até [`READ_TIMEOUT`].
pub fn read_focused(max_side: usize) -> Option<FieldText> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(read_focused_blocking(max_side));
    });
    rx.recv_timeout(READ_TIMEOUT).ok().flatten()
}

#[cfg(not(windows))]
fn read_focused_blocking(_max_side: usize) -> Option<FieldText> {
    None
}

#[cfg(windows)]
fn read_focused_blocking(max_side: usize) -> Option<FieldText> {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern, IUIAutomationValuePattern,
        TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start, UIA_TextPatternId,
        UIA_ValuePatternId,
    };

    unsafe {
        // Já iniciado nesta thread ou não: tanto faz, só precisamos do COM.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
        let element = automation.GetFocusedElement().ok()?;

        if element
            .CurrentIsPassword()
            .map(|b| b.as_bool())
            .unwrap_or(false)
        {
            return Some(FieldText {
                password: true,
                ..Default::default()
            });
        }

        if let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
        {
            let doc = pattern.DocumentRange().ok()?;
            let whole = doc.GetText(20_000).ok()?.to_string();
            let mut before = String::new();
            let mut after = String::new();
            if let Ok(selections) = pattern.GetSelection() {
                if selections.Length().unwrap_or(0) > 0 {
                    if let Ok(selection) = selections.GetElement(0) {
                        if let Ok(range) = doc.Clone() {
                            let _ = range.MoveEndpointByRange(
                                TextPatternRangeEndpoint_End,
                                &selection,
                                TextPatternRangeEndpoint_Start,
                            );
                            before = range
                                .GetText(20_000)
                                .map(|t| t.to_string())
                                .unwrap_or_default();
                        }
                        if let Ok(range) = doc.Clone() {
                            let _ = range.MoveEndpointByRange(
                                TextPatternRangeEndpoint_Start,
                                &selection,
                                TextPatternRangeEndpoint_End,
                            );
                            after = range
                                .GetText(max_side as i32)
                                .map(|t| t.to_string())
                                .unwrap_or_default();
                        }
                    }
                }
            }
            return Some(FieldText {
                before,
                after,
                whole,
                password: false,
            });
        }

        if let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        {
            let whole = pattern.CurrentValue().ok()?.to_string();
            // Sem o cursor: serve para aprender correções, mas não como contexto.
            return Some(FieldText {
                whole,
                ..Default::default()
            });
        }
    }
    None
}

/// Há certeza de que NÃO existe campo de texto em foco (área de trabalho, botão,
/// lista de arquivos...)? Na dúvida, devolve `false` e o texto é colado como sempre:
/// navegadores e alguns apps não dizem o que está em foco, e não queremos deixar
/// de digitar onde dava para digitar.
pub fn focus_is_clearly_not_a_text_field() -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(not_a_text_field_blocking());
    });
    rx.recv_timeout(READ_TIMEOUT).unwrap_or(false)
}

#[cfg(not(windows))]
fn not_a_text_field_blocking() -> bool {
    false
}

#[cfg(windows)]
fn not_a_text_field_blocking() -> bool {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationValuePattern, UIA_ValuePatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};

    // Tipos de controle que nunca recebem texto digitado.
    const NON_TEXT_TYPES: &[i32] = &[
        50000, // botão
        50001, // calendário
        50002, // caixa de seleção
        50005, // link
        50006, // imagem
        50007, // item de lista
        50009, // menu
        50010, // barra de menus
        50011, // item de menu
        50012, // barra de progresso
        50013, // botão de opção
        50014, // barra de rolagem
        50015, // controle deslizante
        50017, // barra de status
        50019, // aba
        50020, // texto fixo
        50021, // barra de ferramentas
        50022, // dica
        50024, // item de árvore
        50029, // item de dados
        50031, // botão dividido
        50034, // cabeçalho
        50035, // item de cabeçalho
        50037, // barra de título
        50038, // separador
    ];

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return true; // nenhuma janela em foco
        }
        let mut class = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..len.min(class.len())]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            // Área de trabalho e barra de tarefas.
            return true;
        }

        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(automation) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        else {
            return false;
        };
        let Ok(element) = automation.GetFocusedElement() else {
            return false;
        };
        // Um campo que aceita escrita (mesmo de um tipo "estranho") vale como campo.
        if let Ok(value) =
            element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        {
            if !value
                .CurrentIsReadOnly()
                .map(|b| b.as_bool())
                .unwrap_or(true)
            {
                return false;
            }
        }
        let Ok(kind) = element.CurrentControlType() else {
            return false;
        };
        NON_TEXT_TYPES.contains(&kind.0)
    }
}
