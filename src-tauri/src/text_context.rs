//! GodSpeak: ler o texto do campo em foco (pela Automação da Interface do Windows).
//!
//! Serve a duas coisas, como no Android: dar à IA o trecho que já está na caixa
//! antes e depois do cursor (para a limpeza encaixar o texto novo) e comparar o
//! campo depois do ditado para aprender as correções do usuário.
//!
//! Só funciona em programas que expõem o texto à acessibilidade do Windows (Bloco
//! de Notas, Word, a maioria dos apps nativos). Em outros, devolve nada e o ditado
//! segue normalmente, sem contexto.

use log::info;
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
    /// O programa disse onde o cursor está (ou o campo está vazio): só então dá
    /// para ajustar o ditado ao que vem antes e depois.
    pub cursor_known: bool,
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

/// O contexto guardado para a limpeza com IA (continua guardado, para o ajuste
/// final do texto), com o limite de caracteres de cada lado.
pub fn llm_context() -> Option<(String, String)> {
    let field = CONTEXT.lock().unwrap().clone()?;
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

/// O que vem antes e depois do cursor, para ajustar maiúscula, ponto e espaços do
/// texto ditado. `None` quando não dá para saber (programa que não diz onde está o
/// cursor, campo de senha): aí o texto é colado como veio. Esquece o contexto.
pub fn take_adjust_context() -> Option<(String, String)> {
    let field = CONTEXT.lock().unwrap().take()?;
    if field.password {
        return None;
    }
    let mut before = field.before.trim_end_matches('\u{0}').to_string();
    let after = field.after.clone();
    let mut cursor_known = field.cursor_known;
    // O programa devolveu o texto do campo mas nada antes nem depois do cursor
    // (a leitura da posição falhou): assume o cursor no fim, onde se costuma
    // digitar numa caixa de mensagem.
    if !cursor_known && before.is_empty() && after.is_empty() && !field.whole.trim().is_empty() {
        before = field.whole.trim_end_matches('\u{0}').to_string();
        cursor_known = true;
        info!("Field context: cursor position unknown, assuming the end of the text");
    }
    // Só números dos caracteres, nunca o texto: ajuda a ver por que um espaço faltou.
    let codes = |chars: Vec<char>| -> Vec<String> {
        chars
            .iter()
            .map(|c| format!("U+{:04X}", *c as u32))
            .collect()
    };
    info!(
        "Field context for adjusting: cursor_known={}, before={} chars (last {:?}), after={} chars (first {:?}), whole={} chars",
        cursor_known,
        before.chars().count(),
        codes(before.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect()),
        after.chars().count(),
        codes(after.chars().take(3).collect()),
        field.whole.chars().count()
    );
    if !(cursor_known || field.whole.trim().is_empty()) {
        return None;
    }
    Some((tail_chars(&before, 200), head_chars(&after, 100)))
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
            let mut cursor_known = false;
            if let Ok(selections) = pattern.GetSelection() {
                if selections.Length().unwrap_or(0) > 0 {
                    if let Ok(selection) = selections.GetElement(0) {
                        cursor_known = true;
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
            return Some(without_placeholder(
                &element,
                FieldText {
                    before,
                    after,
                    whole,
                    password: false,
                    cursor_known,
                },
            ));
        }

        if let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        {
            let whole = pattern.CurrentValue().ok()?.to_string();
            // Sem o cursor: serve para aprender correções, mas não como contexto.
            return Some(without_placeholder(
                &element,
                FieldText {
                    whole,
                    ..Default::default()
                },
            ));
        }
    }
    None
}

/// Minúsculas, sem espaços sobrando nem reticências no fim: para comparar o
/// texto do campo com o rótulo dele.
fn normalize_for_compare(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim_end_matches(|c: char| c == '…' || c == '.')
        .trim()
        .to_lowercase()
}

/// O texto lido é só o "placeholder" do campo ("Digite uma mensagem")? Alguns
/// programas (Teams, navegadores) mostram esse texto à acessibilidade como se
/// fosse conteúdo digitado.
fn is_placeholder_text(text: &str, labels: &[String]) -> bool {
    let text = normalize_for_compare(text);
    if text.is_empty() {
        return false;
    }
    labels.iter().any(|label| {
        let label = normalize_for_compare(label);
        if label.is_empty() {
            return false;
        }
        // Igual ao rótulo, ou um pedaço grande dele (o rótulo às vezes traz um
        // complemento, como a tecla de atalho).
        text == label || (text.chars().count() >= 8 && label.contains(&text))
    })
}

/// Rótulos do campo que costumam ser o placeholder: nome, ajuda e a propriedade
/// ARIA `placeholder` (navegadores e apps web).
#[cfg(windows)]
fn field_labels(element: &windows::Win32::UI::Accessibility::IUIAutomationElement) -> Vec<String> {
    let mut labels = Vec::new();
    unsafe {
        if let Ok(name) = element.CurrentName() {
            labels.push(name.to_string());
        }
        if let Ok(help) = element.CurrentHelpText() {
            labels.push(help.to_string());
        }
        if let Ok(aria) = element.CurrentAriaProperties() {
            for part in aria.to_string().split(';') {
                if let Some(value) = part.trim().strip_prefix("placeholder=") {
                    labels.push(value.to_string());
                }
            }
        }
    }
    labels
}

/// O valor do campo pelo padrão Value, se o programa oferece.
#[cfg(windows)]
fn field_value(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> Option<String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationValuePattern, UIA_ValuePatternId};
    unsafe {
        let pattern = element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()?;
        Some(pattern.CurrentValue().ok()?.to_string())
    }
}

/// Tipo, estrutura e classe do campo (nunca o conteúdo), para diagnóstico.
#[cfg(windows)]
fn describe_element(element: &windows::Win32::UI::Accessibility::IUIAutomationElement) -> String {
    unsafe {
        let kind = element.CurrentControlType().map(|k| k.0).unwrap_or(0);
        let framework = element
            .CurrentFrameworkId()
            .map(|f| f.to_string())
            .unwrap_or_default();
        let class = element
            .CurrentClassName()
            .map(|c| c.to_string())
            .unwrap_or_default();
        format!("control_type={kind}, framework={framework:?}, class={class:?}")
    }
}

/// Tira do texto lido o que é só placeholder: sem isso a IA acha que já há texto
/// antes do cursor e começa o ditado em minúscula.
#[cfg(windows)]
fn without_placeholder(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
    field: FieldText,
) -> FieldText {
    let labels = field_labels(element);
    let whole_is_placeholder = is_placeholder_text(&field.whole, &labels);
    let before_is_placeholder = is_placeholder_text(&field.before, &labels);
    let value = field_value(element);
    // Só tamanhos e tipos, nunca o texto: mostra o que o programa expõe do campo.
    info!(
        "Field read: {}; before={} chars, after={} chars, whole={} chars, placeholder={}, value_pattern={}",
        describe_element(element),
        field.before.chars().count(),
        field.after.chars().count(),
        field.whole.chars().count(),
        whole_is_placeholder || before_is_placeholder,
        value
            .as_ref()
            .map_or("none".to_string(), |v| format!("{} chars", v.chars().count()))
    );
    // O texto do campo só mostra o placeholder, mas o campo tem um valor de verdade:
    // vale o valor (com o cursor no fim, onde se costuma digitar).
    if whole_is_placeholder || before_is_placeholder {
        if let Some(value) =
            value.filter(|v| !v.trim().is_empty() && !is_placeholder_text(v, &labels))
        {
            return FieldText {
                before: value.clone(),
                after: String::new(),
                whole: value,
                password: false,
                cursor_known: true,
            };
        }
    }
    if whole_is_placeholder {
        // Campo vazio de verdade: o cursor está no começo.
        return FieldText {
            cursor_known: true,
            ..FieldText::default()
        };
    }
    if before_is_placeholder {
        return FieldText {
            before: String::new(),
            ..field
        };
    }
    field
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
        50008, // lista
        50018, // controle de abas
        50023, // árvore
        50026, // grupo
        50028, // grade de dados
        50032, // janela
        50033, // painel (foco "solto" numa janela, sem campo)
        50036, // tabela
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
            info!("Focus check: no focused element reported, pasting as usual");
            return false;
        };
        info!("Focus check: {}", describe_element(&element));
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
        // Apps WinUI/XAML (WhatsApp, Configurações...) entregam o foco só como o painel que
        // hospeda a interface, sem descer até a caixa de texto: não dá para saber, então cola.
        if kind.0 == 50033 {
            let class = element
                .CurrentClassName()
                .map(|c| c.to_string())
                .unwrap_or_default();
            if class.starts_with("Microsoft.UI.")
                || class.starts_with("Windows.UI.")
                || class.contains("DesktopChildSiteBridge")
                || class.contains("XamlHost")
            {
                info!("Focus check: WinUI host pane, can't tell, pasting as usual");
                return false;
            }
        }
        NON_TEXT_TYPES.contains(&kind.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn placeholder_equal_to_label_is_detected() {
        assert!(is_placeholder_text(
            "Digite uma mensagem",
            &labels(&["Digite uma mensagem"])
        ));
        assert!(is_placeholder_text(
            "  digite uma mensagem… ",
            &labels(&["Digite uma mensagem"])
        ));
    }

    #[test]
    fn label_with_extra_words_still_matches() {
        assert!(is_placeholder_text(
            "Digite uma mensagem",
            &labels(&["Digite uma mensagem, Ctrl+Shift+X para expandir"])
        ));
    }

    #[test]
    fn real_text_is_not_a_placeholder() {
        assert!(!is_placeholder_text(
            "Oi, tudo bem?",
            &labels(&["Digite uma mensagem"])
        ));
        assert!(!is_placeholder_text("", &labels(&["Digite uma mensagem"])));
        assert!(!is_placeholder_text(
            "Digite",
            &labels(&["Digite uma mensagem"])
        ));
        assert!(!is_placeholder_text("abc", &labels(&[])));
    }
}
