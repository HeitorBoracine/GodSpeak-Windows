//! GodSpeak: pular a limpeza com IA. Enquanto a IA trabalha, apertar o atalho de novo entrega o
//! texto transcrito na hora (sem a limpeza), em vez de esperar a resposta.

use std::sync::atomic::{AtomicBool, Ordering};

static POLISHING: AtomicBool = AtomicBool::new(false);
static SKIP: AtomicBool = AtomicBool::new(false);

/// A limpeza com IA começou.
pub fn begin_polishing() {
    SKIP.store(false, Ordering::SeqCst);
    POLISHING.store(true, Ordering::SeqCst);
}

/// A limpeza terminou (ou foi pulada).
pub fn end_polishing() {
    POLISHING.store(false, Ordering::SeqCst);
    SKIP.store(false, Ordering::SeqCst);
}

/// O usuário pediu para pular? (consultado enquanto a IA trabalha)
pub fn skip_requested() -> bool {
    SKIP.load(Ordering::SeqCst)
}

/// Chamado quando o atalho é apertado durante o processamento. Se a limpeza com IA está rodando,
/// marca o pedido de pular e devolve true (o aperto foi consumido); senão, false.
pub fn request_skip_if_polishing() -> bool {
    if POLISHING.load(Ordering::SeqCst) {
        SKIP.store(true, Ordering::SeqCst);
        true
    } else {
        false
    }
}
