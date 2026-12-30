//! Lo que depende del sistema: una sola ventana abierta y devolver memoria.
use std::fs::File;
use std::path::Path;

pub const TITULO: &str = "Autistas Launcher";
/// Argumento con el que un launcher recién actualizado abre al siguiente: debe esperar a que el anterior se cierre.
pub const RELEVO: &str = "--relevo";

/// Devuelve el cerrojo si este es el único launcher abierto. Si ya hay otro, en Windows lo trae al frente.
pub fn unico(raiz: &Path) -> Option<File> {
    std::fs::create_dir_all(raiz).ok()?;
    let f = File::create(raiz.join("abierto.lock")).ok()?;
    let intentos = if std::env::args().any(|a| a == RELEVO) { 60 } else { 1 };
    for i in 0..intentos {
        if i > 0 { std::thread::sleep(std::time::Duration::from_millis(250)); }
        if f.try_lock().is_ok() { return Some(f); }
    }
    #[cfg(windows)]
    // SAFETY: el título termina en cero; si la ventana no existe, FindWindowW devuelve nulo y no se usa.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE};
        let t: Vec<u16> = TITULO.encode_utf16().chain([0]).collect();
        let v = FindWindowW(std::ptr::null(), t.as_ptr());
        if !v.is_null() {
            ShowWindow(v, SW_RESTORE);
            SetForegroundWindow(v);
        }
    }
    None
}

/// Pide al sistema que recupere la memoria que el launcher ya no usa.
pub fn soltar_memoria() {
    #[cfg(windows)]
    // SAFETY: con los dos límites al máximo, Windows solo retira las páginas en desuso de este proceso.
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
