//! Núcleo del launcher, sin interfaz: actualiza el modpack desde las releases de GitHub, instala Minecraft con Forge y arranca el juego.
pub mod ajustes;
pub mod cuenta;
pub mod github;
pub mod lanzar;
pub mod launcher;
pub mod minecraft;
pub mod oficial;
pub mod opciones;
pub mod paquete;
pub mod red;
pub mod rutas;
pub mod sincronizar;

use serde::Serialize;
use std::sync::Arc;

/// Avance que se muestra en la barra. `total` 0 significa que no se puede medir.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Progreso {
    pub fase: String,
    pub detalle: String,
    pub hecho: u64,
    pub total: u64,
}

pub type Avisar = Arc<dyn Fn(Progreso) + Send + Sync>;

pub fn aviso(avisar: &Avisar, fase: &str, detalle: &str) {
    avisar(Progreso { fase: fase.into(), detalle: detalle.into(), ..Default::default() });
}
