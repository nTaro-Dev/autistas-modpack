use crate::rutas::{guardar_json, leer_json, Rutas};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub ram_mb: u64,
}

impl Default for Ajustes {
    fn default() -> Self { Self { ram_mb: 4096 } }
}

pub const RAM_MIN: u64 = 3072;

/// Memoria del equipo en MB.
#[cfg(windows)]
fn ram_total() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: Windows rellena la estructura, que declara su propio tamaño.
    unsafe {
        let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..std::mem::zeroed() };
        (GlobalMemoryStatusEx(&mut m) != 0).then_some(m.ullTotalPhys / 1024 / 1024)
    }
}
#[cfg(not(windows))]
fn ram_total() -> Option<u64> { std::fs::read_to_string("/proc/meminfo").ok()?.lines().next()?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024) }

/// Tope del control de RAM: deja al menos una cuarta parte de la memoria para el sistema.
pub fn ram_max() -> u64 { ((ram_total().unwrap_or(8192) * 3 / 4) / 512 * 512).clamp(RAM_MIN, 16384) }

impl Ajustes {
    pub fn cargar(rutas: &Rutas) -> Self {
        let mut a: Self = leer_json(&rutas.ajustes()).unwrap_or_default();
        a.ram_mb = a.ram_mb.clamp(RAM_MIN, ram_max());
        a
    }
    pub fn guardar(&self, rutas: &Rutas) -> Result<()> { guardar_json(&rutas.ajustes(), self) }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn lee_la_memoria_del_equipo() { assert!(super::ram_total().is_some_and(|m| m > 512)); }
}
