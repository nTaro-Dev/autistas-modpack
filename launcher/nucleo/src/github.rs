//! Releases del repositorio: la última con `.mrpack` es la versión del modpack.
use crate::red::{Hash, Red};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const REPO: &str = "nTaro-Dev/autistas-modpack";
/// Las versiones del propio launcher se publican en el mismo repositorio con esta etiqueta delante.
pub const ETIQUETA_LAUNCHER: &str = "launcher-v";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    assets: Vec<Adjunto>,
}

#[derive(Deserialize)]
struct Adjunto {
    name: String,
    size: u64,
    digest: Option<String>,
    updated_at: String,
    browser_download_url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Publicacion {
    pub etiqueta: String,
    pub nombre: String,
    pub notas: String,
    pub fecha: String,
    pub url: String,
    pub tam: u64,
    /// Cambia si se vuelve a subir el `.mrpack` dentro de la misma release.
    pub huella: String,
}

impl Publicacion {
    pub fn hash(&self) -> Option<Hash> { self.huella.strip_prefix("sha256:").map(|h| Hash::Sha256(h.into())) }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Novedades {
    pub pack: Publicacion,
    pub launcher: Option<NuevoLauncher>,
}

/// Un launcher más nuevo que este.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NuevoLauncher {
    pub version: String,
    pub pagina: String,
    /// Enlace, tamaño y SHA-256 del ejecutable. Sin hash publicado no se instala solo.
    pub exe: Option<(String, u64, String)>,
}

fn numeros(v: &str) -> Vec<u64> { v.split('.').map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)).collect() }

fn elegir(releases: Vec<Release>, version_launcher: &str) -> Result<Novedades> {
    let mut publicas: Vec<_> = releases.into_iter().filter(|r| !r.draft && !r.prerelease).collect();
    publicas.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    let launcher = publicas
        .iter()
        .filter_map(|r| {
            let exe = r.assets.iter().find(|a| a.name.ends_with(".exe")).and_then(|a| Some((a.browser_download_url.clone(), a.size, a.digest.as_ref()?.strip_prefix("sha256:")?.to_string())));
            Some(NuevoLauncher { version: r.tag_name.strip_prefix(ETIQUETA_LAUNCHER)?.to_string(), pagina: r.html_url.clone(), exe })
        })
        .max_by_key(|l| numeros(&l.version))
        .filter(|l| numeros(&l.version) > numeros(version_launcher));
    let pack = publicas
        .into_iter()
        .filter(|r| !r.tag_name.starts_with(ETIQUETA_LAUNCHER))
        .find_map(|r| {
            let a = r.assets.into_iter().find(|a| a.name.ends_with(".mrpack"))?;
            Some(Publicacion {
                nombre: r.name.filter(|n| !n.is_empty()).unwrap_or_else(|| r.tag_name.clone()),
                huella: a.digest.unwrap_or_else(|| format!("{}@{}", r.tag_name, a.updated_at)),
                etiqueta: r.tag_name,
                notas: r.body.unwrap_or_default(),
                fecha: r.published_at.unwrap_or_default(),
                url: a.browser_download_url,
                tam: a.size,
            })
        })
        .context("No hay ninguna release con un archivo .mrpack")?;
    Ok(Novedades { pack, launcher })
}

pub async fn buscar(red: &Red, version_launcher: &str) -> Result<Novedades> {
    let r = red.json(&format!("https://api.github.com/repos/{REPO}/releases?per_page=100")).await.context("No se pudo consultar GitHub")?;
    elegir(r, version_launcher)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn release(etiqueta: &str, fecha: &str, archivo: &str, previa: bool) -> serde_json::Value {
        serde_json::json!({"tag_name": etiqueta, "name": etiqueta, "body": "", "html_url": format!("https://x/{etiqueta}"), "draft": false, "prerelease": previa,
            "published_at": fecha, "assets": [{"name": archivo, "size": 1, "digest": null, "updated_at": fecha, "browser_download_url": "https://x/a"}]})
    }

    #[test]
    fn elige_el_pack_mas_nuevo_e_ignora_launcher_y_previas() {
        let r = serde_json::from_value(serde_json::json!([
            release("launcher-v1.10.0", "2027-01-05", "Launcher.exe", false),
            release("launcher-v1.9.0", "2027-01-04", "Launcher.exe", false),
            release("v3.0.0", "2027-01-03", "Autistas-Cliente.mrpack", true),
            release("v2.3.0", "2026-12-01", "Autistas-Cliente.mrpack", false),
            release("v2.4.0", "2027-01-01", "Autistas-Cliente.mrpack", false),
        ])).unwrap();
        let n = elegir(r, "1.9.0").unwrap();
        assert_eq!(n.pack.etiqueta, "v2.4.0");
        assert_eq!(n.launcher.unwrap(), NuevoLauncher { version: "1.10.0".into(), pagina: "https://x/launcher-v1.10.0".into(), exe: None }, "sin hash no se instala solo");
    }

    #[test]
    fn no_avisa_si_el_launcher_esta_al_dia() {
        let r = serde_json::from_value(serde_json::json!([release("launcher-v1.0.0", "2027-01-05", "L.exe", false), release("v1", "2027-01-01", "a.mrpack", false)])).unwrap();
        assert!(elegir(r, "1.0.0").unwrap().launcher.is_none());
    }
}
