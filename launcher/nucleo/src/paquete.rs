//! Lectura del `.mrpack`: índice de Modrinth más los archivos de `overrides`.
use crate::red::sha1_lector;
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::path::Path;

#[derive(Deserialize)]
struct Indice {
    #[serde(rename = "formatVersion")]
    formato: u32,
    #[serde(rename = "versionId")]
    version: String,
    files: Vec<Entrada>,
    dependencies: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Entrada {
    path: String,
    hashes: BTreeMap<String, String>,
    env: Option<BTreeMap<String, String>>,
    downloads: Vec<String>,
    #[serde(rename = "fileSize", default)]
    tam: u64,
}

#[derive(Clone, Debug)]
pub enum Origen {
    Descarga { url: String, sha512: String },
    /// Nombre dentro del `.mrpack`: se extrae solo si hay que instalarlo.
    Incluido(String),
}

#[derive(Clone, Debug)]
pub struct Pieza {
    pub sha1: String,
    pub tam: u64,
    pub origen: Origen,
}

#[derive(Debug)]
pub struct Paquete {
    pub version: String,
    pub minecraft: String,
    pub forge: String,
    /// Ruta dentro de la carpeta de juego, siempre con `/`.
    pub piezas: BTreeMap<String, Pieza>,
    archivo: PathBuf,
}

impl Paquete {
    pub fn abrir(&self) -> Result<zip::ZipArchive<std::fs::File>> { zip::ZipArchive::new(std::fs::File::open(&self.archivo)?).context("El .mrpack está dañado") }
}

pub fn texto_incluido(z: &mut zip::ZipArchive<std::fs::File>, nombre: &str) -> Result<String> {
    let mut v = vec![];
    z.by_name(nombre)?.read_to_end(&mut v)?;
    Ok(String::from_utf8_lossy(&v).into_owned())
}

/// Únicos servidores que admite el formato .mrpack.
const SERVIDORES: [&str; 4] = ["https://cdn.modrinth.com/", "https://github.com/", "https://raw.githubusercontent.com/", "https://gitlab.com/"];

/// Un paquete no puede escribir fuera de la carpeta de juego.
fn ruta_segura(r: &str) -> Result<String> {
    let mala = r.is_empty() || r.contains(['\\', ':', '\0']) || r.split('/').any(|p| p.is_empty() || p == "." || p == ".." || p.ends_with(['.', ' ']));
    if mala { bail!("El paquete trae una ruta no permitida: {r:?}"); }
    Ok(r.into())
}

pub fn leer(ruta: &Path) -> Result<Paquete> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(ruta)?).context("El .mrpack está dañado")?;
    let indice: Indice = serde_json::from_reader(z.by_name("modrinth.index.json").context("El .mrpack no trae índice")?).context("El índice del .mrpack no se entiende")?;
    ensure!(indice.formato == 1, "Formato de .mrpack desconocido ({}): actualiza el launcher", indice.formato);
    let mut piezas = BTreeMap::new();
    for e in indice.files {
        if e.env.as_ref().and_then(|v| v.get("client")).is_some_and(|c| c == "unsupported") { continue; }
        let hash = |n: &str| e.hashes.get(n).cloned().with_context(|| format!("{} no trae {n}", e.path));
        let url = e.downloads.iter().find(|u| SERVIDORES.iter().any(|s| u.starts_with(s))).with_context(|| format!("{} no trae un enlace permitido", e.path))?;
        piezas.insert(ruta_segura(&e.path)?, Pieza { sha1: hash("sha1")?, tam: e.tam, origen: Origen::Descarga { url: url.clone(), sha512: hash("sha512")? } });
    }
    // `client-overrides` va después: manda sobre `overrides`.
    for carpeta in ["overrides/", "client-overrides/"] {
        for i in 0..z.len() {
            let f = z.by_index(i)?;
            let nombre = f.name()?.into_owned();
            let Some(r) = nombre.strip_prefix(carpeta).filter(|r| !r.is_empty() && !r.ends_with('/')).map(ruta_segura).transpose()? else { continue };
            let tam = f.size();
            piezas.insert(r, Pieza { sha1: sha1_lector(f)?, tam, origen: Origen::Incluido(nombre) });
        }
    }
    let dep = |n: &str| indice.dependencies.get(n).cloned().with_context(|| format!("El paquete no indica la versión de {n}"));
    Ok(Paquete { version: indice.version, minecraft: dep("minecraft")?, forge: dep("forge")?, piezas, archivo: ruta.into() })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rechaza_rutas_que_escapan() {
        for mala in ["../a", "mods/../../a", "/etc/a", "C:/a", "mods\\a", "", "mods//a", "mods/.. /a"] { assert!(ruta_segura(mala).is_err(), "{mala}"); }
        assert!(ruta_segura("config/a b+1.toml").is_ok());
    }
}
