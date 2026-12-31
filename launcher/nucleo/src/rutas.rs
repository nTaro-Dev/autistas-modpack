//! Carpetas del launcher y lectura y escritura de sus archivos.
use anyhow::{Context, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Rutas {
    pub raiz: PathBuf,
}

impl Rutas {
    /// `%APPDATA%\AutistasLauncher` en Windows, `~/.local/share/AutistasLauncher` en Linux.
    pub fn del_usuario() -> Result<Self> {
        Ok(Self { raiz: dirs::data_dir().context("No se encontró la carpeta de datos del usuario")?.join("AutistasLauncher") })
    }
    /// Carpeta de juego: mods, config, mundos, capturas.
    pub fn instancia(&self) -> PathBuf { self.raiz.join("juego") }
    /// Minecraft y Forge: versions, libraries, assets.
    pub fn minecraft(&self) -> PathBuf { self.raiz.join("minecraft") }
    pub fn java(&self) -> PathBuf { self.raiz.join("java") }
    pub fn descargas(&self) -> PathBuf { self.raiz.join("descargas") }
    /// Copias de tus archivos que una actualización tuvo que reemplazar.
    pub fn respaldos(&self) -> PathBuf { self.raiz.join("respaldos") }
    pub fn estado(&self) -> PathBuf { self.raiz.join("estado.json") }
    /// `options.txt` tal como venía en el pack instalado: sirve para saber qué cambiaste tú.
    pub fn opciones_base(&self) -> PathBuf { self.raiz.join("options.base.txt") }
    pub fn ajustes(&self) -> PathBuf { self.raiz.join("ajustes.json") }
    /// Existe mientras Mojang rechaza el inicio de sesión de este launcher.
    pub fn sin_activar(&self) -> PathBuf { self.raiz.join("mojang-pendiente.txt") }
    pub fn cuenta(&self) -> PathBuf { self.raiz.join("cuenta.dat") }
    pub fn registro(&self) -> PathBuf { self.raiz.join("salida-juego.txt") }
}

/// En Windows el antivirus puede retener un instante un archivo recién escrito (errores 5 y 32): se insiste durante un par de segundos.
pub fn renombrar(de: &Path, a: &Path) -> std::io::Result<()> {
    for _ in 0..20 {
        match fs::rename(de, a) {
            Err(e) if cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32)) => std::thread::sleep(std::time::Duration::from_millis(100)),
            r => return r,
        }
    }
    fs::rename(de, a)
}

/// Escribe en un archivo temporal y lo renombra: un corte de luz nunca deja el archivo a medias.
pub fn escribir(destino: &Path, datos: &[u8]) -> Result<()> { volcar(destino, &mut &*datos) }

/// Como `escribir`, pero desde un lector, sin cargarlo entero en memoria.
pub fn volcar(destino: &Path, datos: &mut dyn Read) -> Result<()> {
    let carpeta = destino.parent().context("Ruta sin carpeta")?;
    fs::create_dir_all(carpeta).with_context(|| format!("No se pudo crear {}", carpeta.display()))?;
    let mut nombre = destino.file_name().context("Ruta sin nombre")?.to_os_string();
    nombre.push(".nuevo");
    let temporal = carpeta.join(nombre);
    fs::File::create(&temporal).and_then(|mut f| std::io::copy(datos, &mut f)).with_context(|| format!("No se pudo escribir {}", temporal.display()))?;
    renombrar(&temporal, destino).with_context(|| format!("No se pudo reemplazar {}", destino.display()))
}

pub fn guardar_json(destino: &Path, valor: &impl Serialize) -> Result<()> {
    escribir(destino, &serde_json::to_vec_pretty(valor)?)
}

/// Lee un JSON; si falta o está dañado devuelve `None`.
pub fn leer_json<T: DeserializeOwned>(ruta: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(ruta).ok()?).ok()
}
