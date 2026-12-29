//! Construye la línea de comandos del juego y lo arranca.
use crate::minecraft::{permitido, ruta_version, Argumento, Instalacion, Valor, Version};
use crate::rutas::Rutas;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::SystemTime;

/// Datos de la cuenta con la que se entra al juego.
#[derive(Clone)]
pub struct Sesion {
    pub nombre: String,
    pub uuid: String,
    pub token: String,
}

/// Recolector de basura con los valores del launcher oficial.
pub const JVM: [&str; 6] = ["-XX:+UnlockExperimentalVMOptions", "-XX:+UseG1GC", "-XX:G1NewSizePercent=20", "-XX:G1ReservePercent=20", "-XX:MaxGCPauseMillis=50", "-XX:G1HeapRegionSize=32M"];

/// Proceso sin ventana de consola en Windows.
pub fn orden(programa: &Path) -> tokio::process::Command {
    #[allow(unused_mut)]
    let mut c = tokio::process::Command::new(programa);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    c
}

fn resolver(args: &[Argumento]) -> Vec<String> {
    args.iter().flat_map(|a| match a {
        Argumento::Fijo(s) => vec![s.clone()],
        Argumento::Condicional { rules, value } if permitido(rules) => match value { Valor::Uno(s) => vec![s.clone()], Valor::Varios(v) => v.clone() },
        _ => vec![],
    }).collect()
}

/// `grupo:artefacto[:clasificador]`, sin la versión: si Forge trae otra versión de una librería, gana la suya.
fn sin_version(nombre: &str) -> String {
    let p: Vec<_> = nombre.split(':').collect();
    [&p[..2.min(p.len())], &p[3.min(p.len())..]].concat().join(":")
}

pub fn argumentos(rutas: &Rutas, inst: &Instalacion, ram_mb: u64, sesion: &Sesion) -> Result<Vec<String>> {
    let mc = rutas.minecraft();
    let (base, forge) = (Version::leer(&mc, &inst.base)?, Version::leer(&mc, &inst.id)?);
    let texto = |p: PathBuf| p.to_string_lossy().into_owned();
    let (librerias, nativos) = (mc.join("libraries"), mc.join("nativos"));
    fs::create_dir_all(&nativos)?;
    let separador = if cfg!(windows) { ";" } else { ":" };

    let mut vistas = HashSet::new();
    let mut rutas_clase: Vec<String> = forge.libraries.iter().chain(&base.libraries)
        .filter_map(|l| Some((l, l.artefacto()?)))
        .filter(|(l, _)| vistas.insert(sin_version(&l.name)))
        .map(|(_, d)| texto(d.path.split('/').fold(librerias.clone(), |r, p| r.join(p))))
        .collect();
    rutas_clase.push(texto(ruta_version(&mc, &inst.id, "jar")));

    let valores = [
        ("auth_player_name", sesion.nombre.clone()), ("auth_uuid", sesion.uuid.clone()), ("auth_access_token", sesion.token.clone()),
        ("clientid", String::new()), ("auth_xuid", String::new()), ("user_type", "msa".into()), ("version_type", "release".into()),
        ("version_name", inst.id.clone()), ("game_directory", texto(rutas.instancia())), ("assets_root", texto(mc.join("assets"))),
        ("assets_index_name", base.recursos().context("Faltan los recursos del juego")?.into()),
        ("natives_directory", texto(nativos)), ("launcher_name", "AutistasLauncher".into()), ("launcher_version", env!("CARGO_PKG_VERSION").into()),
        ("library_directory", texto(librerias)), ("classpath_separator", separador.into()), ("classpath", rutas_clase.join(separador)),
    ];
    let cambia = |a: String| valores.iter().fold(a, |a, (k, v)| if a.contains("${") { a.replace(&format!("${{{k}}}"), v) } else { a });

    let mut args = vec![format!("-Xmx{ram_mb}M")];
    args.extend(JVM.map(String::from));
    args.extend([&base, &forge].iter().flat_map(|v| resolver(&v.arguments.jvm)).map(cambia));
    args.push(forge.main_class.clone());
    args.extend([&base, &forge].iter().flat_map(|v| resolver(&v.arguments.game)).map(cambia));
    Ok(args)
}

pub fn arrancar(rutas: &Rutas, inst: &Instalacion, ram_mb: u64, sesion: &Sesion) -> Result<tokio::process::Child> {
    let instancia = rutas.instancia();
    fs::create_dir_all(&instancia)?;
    let salida = fs::File::create(rutas.registro())?;
    orden(&inst.java)
        .args(argumentos(rutas, inst, ram_mb, sesion)?)
        .current_dir(&instancia)
        .stdin(Stdio::null())
        .stdout(salida.try_clone()?)
        .stderr(salida)
        .spawn()
        .context("No se pudo arrancar Java")
}

/// Informe de error que dejó el juego desde `inicio`, con la línea que lo resume.
pub fn informe(rutas: &Rutas, inicio: SystemTime) -> (Option<PathBuf>, String) {
    let reciente = fs::read_dir(rutas.instancia().join("crash-reports")).into_iter().flatten().flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|(t, _)| *t >= inicio)
        .max();
    let Some((_, ruta)) = reciente else { return (None, String::new()) };
    let texto = fs::read_to_string(&ruta).unwrap_or_default();
    let mut lineas = texto.lines().skip_while(|l| !l.starts_with("Description:"));
    let causa = lineas.next().and_then(|l| l.strip_prefix("Description:")).unwrap_or("").trim().to_string();
    let error = lineas.find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    (Some(ruta), [causa.as_str(), error].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(": "))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn resume_el_informe_de_esta_partida() {
        let t = tempfile::tempdir().unwrap();
        let rutas = Rutas { raiz: t.path().into() };
        let ruta = rutas.instancia().join("crash-reports/crash-1-client.txt");
        crate::rutas::escribir(&ruta, b"---- Minecraft Crash Report ----\nTime: hoy\nDescription: Mod loading error\n\njava.lang.Exception: falta algo\n\tat a.b").unwrap();
        assert_eq!(informe(&rutas, SystemTime::UNIX_EPOCH), (Some(ruta), "Mod loading error: java.lang.Exception: falta algo".into()));
        assert_eq!(informe(&rutas, SystemTime::now() + std::time::Duration::from_secs(60)), (None, String::new()), "los viejos no cuentan");
    }

    #[test]
    fn nombre_sin_version() {
        assert_eq!(sin_version("org.ow2.asm:asm:9.9.1"), "org.ow2.asm:asm");
        assert_eq!(sin_version("org.lwjgl:lwjgl:3.3.1:natives-windows"), "org.lwjgl:lwjgl:natives-windows");
    }
}
