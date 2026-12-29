//! Modo temporal mientras Mojang aprueba la aplicación: instala Forge en la carpeta del launcher oficial y le añade el perfil «Autistas».
//! El launcher oficial comprueba que la cuenta tenga el juego.
use crate::lanzar::JVM;
use crate::minecraft::{ruta_version, Instalacion};
use crate::rutas::{escribir, Rutas};
use anyhow::{bail, ensure, Context, Result};
use base64::Engine;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const PERFIL: &str = "autistas";
#[cfg(windows)]
const TIENDA: &str = "Microsoft.4297127D64EC6_8wekyb3d8bbwe";

/// Carpeta `.minecraft` del launcher oficial.
pub fn carpeta() -> Option<PathBuf> {
    if cfg!(windows) { Some(dirs::data_dir()?.join(".minecraft")) }
    else if cfg!(target_os = "macos") { Some(dirs::data_dir()?.join("minecraft")) }
    else { Some(dirs::home_dir()?.join(".minecraft")) }
}

fn copiar_nuevos(de: &Path, a: &Path) -> Result<()> {
    for e in fs::read_dir(de)? {
        let e = e?;
        let (destino, m) = (a.join(e.file_name()), e.metadata()?);
        if m.is_dir() { copiar_nuevos(&e.path(), &destino)?; }
        else if fs::metadata(&destino).map_or(true, |d| d.len() != m.len()) {
            fs::create_dir_all(a)?;
            fs::copy(e.path(), &destino).with_context(|| format!("No se pudo copiar {}", destino.display()))?;
        }
    }
    Ok(())
}

fn perfil(rutas: &Rutas, id: &str, ram_mb: u64, icono: &str, anterior: Option<&Value>) -> Value {
    let ahora = humantime::format_rfc3339_millis(SystemTime::now()).to_string();
    let creado = anterior.and_then(|p| p.get("created")).cloned().unwrap_or_else(|| json!(ahora));
    json!({
        "name": "Autistas", "type": "custom", "created": creado, "lastUsed": ahora, "icon": icono, "lastVersionId": id,
        "gameDir": rutas.instancia(), "javaArgs": format!("-Xmx{ram_mb}M {}", JVM.join(" ")),
    })
}

/// Copia Forge a `oficial` y crea o actualiza el perfil. Los demás perfiles no cambian.
pub fn instalar(rutas: &Rutas, oficial: &Path, inst: &Instalacion, ram_mb: u64, icono_png: &[u8]) -> Result<()> {
    let icono = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(icono_png));
    // La versión de la Microsoft Store usa su propio archivo.
    let archivos: Vec<_> = ["launcher_profiles.json", "launcher_profiles_microsoft_store.json"].iter().map(|n| oficial.join(n)).filter(|r| r.exists()).collect();
    ensure!(!archivos.is_empty(), "No se encontró el launcher oficial de Minecraft. Instálalo desde minecraft.net, ábrelo una vez y vuelve a intentarlo");
    let mc = rutas.minecraft();
    let destino = ruta_version(oficial, &inst.id, "json");
    escribir(&destino, &fs::read(ruta_version(&mc, &inst.id, "json"))?)?;
    copiar_nuevos(&mc.join("libraries"), &oficial.join("libraries"))?;
    fs::create_dir_all(rutas.instancia())?;
    for r in archivos {
        let mut j: Value = serde_json::from_slice(&fs::read(&r)?).with_context(|| format!("{} está dañado", r.display()))?;
        let Some(perfiles) = j.as_object_mut().map(|o| o.entry("profiles").or_insert_with(|| json!({}))).and_then(Value::as_object_mut) else { bail!("{} tiene un formato desconocido", r.display()) };
        let nuevo = perfil(rutas, &inst.id, ram_mb, &icono, perfiles.get(PERFIL));
        perfiles.insert(PERFIL.into(), nuevo);
        escribir(&r, &serde_json::to_vec_pretty(&j)?)?;
    }
    Ok(())
}

pub fn abrir() -> Result<()> {
    #[cfg(windows)]
    {
        if dirs::data_local_dir().is_some_and(|d| d.join("Packages").join(TIENDA).exists()) {
            std::process::Command::new("explorer.exe").arg(format!("shell:AppsFolder\\{TIENDA}!Minecraft")).spawn()?;
            return Ok(());
        }
        for v in ["ProgramFiles(x86)", "ProgramFiles"] {
            let Some(p) = std::env::var_os(v) else { continue };
            let exe = PathBuf::from(p).join("Minecraft Launcher").join("MinecraftLauncher.exe");
            if exe.exists() {
                std::process::Command::new(exe).spawn()?;
                return Ok(());
            }
        }
        bail!("Todo está listo, pero no se pudo abrir el launcher oficial. Ábrelo tú y elige la instalación «Autistas»")
    }
    #[cfg(not(windows))]
    {
        let r = if cfg!(target_os = "macos") { std::process::Command::new("open").args(["-a", "Minecraft"]).spawn() } else { std::process::Command::new("minecraft-launcher").spawn() };
        r.context("Todo está listo, pero no se pudo abrir el launcher oficial. Ábrelo tú y elige la instalación «Autistas»")?;
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn anade_el_perfil_sin_tocar_los_demas() {
        let t = tempfile::tempdir().unwrap();
        let (rutas, oficial) = (Rutas { raiz: t.path().join("launcher") }, t.path().join(".minecraft"));
        let inst = Instalacion { base: "1.20.1".into(), id: "1.20.1-forge-47".into(), java: "java".into() };
        escribir(&ruta_version(&rutas.minecraft(), &inst.id, "json"), b"{}").unwrap();
        escribir(&rutas.minecraft().join("libraries/a/b/c.jar"), b"jar").unwrap();
        assert!(instalar(&rutas, &oficial, &inst, 4096, b"").is_err(), "sin launcher oficial");
        escribir(&oficial.join("launcher_profiles.json"), br#"{"profiles":{"x":{"name":"Mio"}},"settings":{"locale":"es"},"version":3}"#).unwrap();
        for ram in [4096, 6144] { instalar(&rutas, &oficial, &inst, ram, b"").unwrap(); }
        let j: Value = serde_json::from_slice(&fs::read(oficial.join("launcher_profiles.json")).unwrap()).unwrap();
        assert_eq!((&j["profiles"]["x"]["name"], &j["settings"]["locale"], j["profiles"].as_object().unwrap().len()), (&json!("Mio"), &json!("es"), 2));
        assert_eq!(j["profiles"]["autistas"]["lastVersionId"], "1.20.1-forge-47");
        assert!(j["profiles"]["autistas"]["javaArgs"].as_str().unwrap().starts_with("-Xmx6144M "));
        assert_eq!(fs::read(oficial.join("libraries/a/b/c.jar")).unwrap(), b"jar");
    }
}
