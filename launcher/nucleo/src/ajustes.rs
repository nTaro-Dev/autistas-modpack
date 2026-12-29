use crate::rutas::{guardar_json, leer_json, Rutas};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub ram_mb: u64,
    /// Esconder el launcher mientras se juega.
    pub ocultar: bool,
    /// Jugar a través del launcher oficial aunque se pueda iniciar sesión aquí.
    pub usar_oficial: bool,
}

impl Default for Ajustes {
    fn default() -> Self { Self { ram_mb: 4096, ocultar: true, usar_oficial: false } }
}

pub const RAM_MIN: u64 = 3072;

/// Tope del control de RAM: deja al menos una cuarta parte de la memoria para el sistema.
pub fn ram_max() -> u64 {
    let mb = sysinfo::System::new().map_or(8192, |mut s| {
        s.refresh_memory();
        s.total_memory() / 1024 / 1024
    });
    ((mb * 3 / 4) / 512 * 512).clamp(RAM_MIN, 16384)
}

impl Ajustes {
    pub fn cargar(rutas: &Rutas) -> Self {
        let mut a: Self = leer_json(&rutas.ajustes()).unwrap_or_default();
        a.ram_mb = a.ram_mb.clamp(RAM_MIN, ram_max());
        a
    }
    pub fn guardar(&self, rutas: &Rutas) -> Result<()> { guardar_json(&rutas.ajustes(), self) }
}
