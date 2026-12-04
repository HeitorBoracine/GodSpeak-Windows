//! GodSpeak: descobrir qual programa está em primeiro plano (onde o texto vai entrar) e quais
//! programas estão abertos. Serve para a regra "limpeza com IA só em alguns programas".

use std::sync::Mutex;

/// O programa que estava em primeiro plano quando o ditado começou.
static DICTATION_APP: Mutex<Option<String>> = Mutex::new(None);

/// Guarda o programa em primeiro plano agora (chamado quando o ditado começa).
pub fn remember_dictation_app() {
    *DICTATION_APP.lock().unwrap() = foreground_exe();
}

/// O programa guardado por [`remember_dictation_app`] (nome do .exe, como `chrome.exe`).
pub fn dictation_app() -> Option<String> {
    DICTATION_APP.lock().unwrap().clone()
}

#[cfg(windows)]
fn exe_name_of(pid: u32) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/']).next().map(str::to_string)
    }
}

/// Nome do programa da janela em primeiro plano.
#[cfg(windows)]
pub fn foreground_exe() -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        exe_name_of(pid)
    }
}

/// Programas com janela visível agora (sem repetir), em ordem alfabética.
#[cfg(windows)]
pub fn running_apps() -> Vec<String> {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    };

    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let names = &mut *(lparam.0 as *mut Vec<String>);
        if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                if let Some(name) = exe_name_of(pid) {
                    names.push(name);
                }
            }
        }
        BOOL(1)
    }

    let mut names: Vec<String> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut names as *mut Vec<String> as isize));
    }
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

#[cfg(not(windows))]
pub fn foreground_exe() -> Option<String> {
    None
}

#[cfg(not(windows))]
pub fn running_apps() -> Vec<String> {
    Vec::new()
}
