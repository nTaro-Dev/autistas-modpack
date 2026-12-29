//! Instala Java, Minecraft y Forge con los archivos oficiales de Mojang y el instalador de Forge.
use crate::red::{Archivo, Hash, Red};
use crate::rutas::{escribir, leer_json, Rutas};
use crate::{aviso, Avisar};
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};

const VERSIONES: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const JAVAS: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
const OBJETOS: &str = "https://resources.download.minecraft.net";
const MAVEN_FORGE: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";

pub const SISTEMA: &str = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "osx" } else { "linux" };

fn plataforma_java() -> &'static str {
    match (SISTEMA, cfg!(target_arch = "aarch64")) {
        ("windows", false) => "windows-x64",
        ("windows", true) => "windows-arm64",
        ("osx", false) => "mac-os",
        ("osx", true) => "mac-os-arm64",
        _ => "linux",
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Descarga {
    pub sha1: String,
    pub size: u64,
    pub url: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Regla {
    action: String,
    os: Option<BTreeMap<String, String>>,
    features: Option<serde_json::Value>,
}

/// Última regla que coincide; sin reglas, se permite. Las que dependen de funciones opcionales (demo, resolución...) no se usan.
pub fn permitido(reglas: &[Regla]) -> bool {
    let coincide = |r: &&Regla| {
        r.features.is_none()
            && r.os.as_ref().is_none_or(|o| {
                o.get("name").is_none_or(|n| n == SISTEMA) && o.get("arch").is_none_or(|a| a == std::env::consts::ARCH) && !o.contains_key("version")
            })
    };
    reglas.is_empty() || reglas.iter().rfind(coincide).is_some_and(|r| r.action == "allow")
}

#[derive(Clone, Debug, Deserialize)]
pub struct Libreria {
    pub name: String,
    downloads: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default)]
    rules: Vec<Regla>,
}

impl Libreria {
    pub fn artefacto(&self) -> Option<Descarga> {
        if !permitido(&self.rules) { return None; }
        serde_json::from_value(self.downloads.as_ref()?.get("artifact")?.clone()).ok()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Argumento {
    Fijo(String),
    Condicional { rules: Vec<Regla>, value: Valor },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Valor {
    Uno(String),
    Varios(Vec<String>),
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Argumentos {
    #[serde(default)]
    pub game: Vec<Argumento>,
    #[serde(default)]
    pub jvm: Vec<Argumento>,
}

#[derive(Clone, Debug, Deserialize)]
struct JavaPedido { component: String }

/// `versions/<id>/<id>.json`, el formato común del launcher oficial y de Forge.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub id: String,
    pub main_class: String,
    #[serde(default)]
    pub arguments: Argumentos,
    pub libraries: Vec<Libreria>,
    #[serde(default)]
    downloads: BTreeMap<String, Descarga>,
    asset_index: Option<IndiceRecursos>,
    java_version: Option<JavaPedido>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct IndiceRecursos {
    pub id: String,
    sha1: String,
    size: u64,
    url: String,
}

impl Version {
    pub fn leer(minecraft: &Path, id: &str) -> Result<Self> {
        let r = ruta_version(minecraft, id, "json");
        serde_json::from_slice(&fs::read(&r).with_context(|| format!("Falta {}", r.display()))?).with_context(|| format!("{} está dañado", r.display()))
    }
    pub fn recursos(&self) -> Option<&str> { self.asset_index.as_ref().map(|a| a.id.as_str()) }
}

pub fn ruta_version(minecraft: &Path, id: &str, ext: &str) -> PathBuf { minecraft.join("versions").join(id).join(format!("{id}.{ext}")) }

#[derive(Clone, Debug)]
pub struct Instalacion {
    /// Vanilla, por ejemplo `1.20.1`.
    pub base: String,
    /// Forge, por ejemplo `1.20.1-forge-47.4.29`.
    pub id: String,
    pub java: PathBuf,
}

struct Obra<'a> {
    red: &'a Red,
    mc: PathBuf,
    java: PathBuf,
    descargas: PathBuf,
    /// `.minecraft` del launcher oficial, si existe: lo que ya esté bajado ahí se copia en vez de descargarlo.
    oficial: Option<PathBuf>,
    a_fondo: bool,
    avisar: &'a Avisar,
}

impl Obra<'_> {
    /// Archivo de la carpeta de Minecraft, por su ruta relativa.
    fn archivo(&self, relativa: &str, d: &Descarga) -> Archivo {
        let mut a = Archivo::nuevo(&d.url, self.mc.join(relativa), Some(Hash::Sha1(d.sha1.clone())), d.size);
        a.copias.extend(self.oficial.iter().map(|o| o.join(relativa)));
        a
    }

    async fn vanilla(&self, version: &str) -> Result<Version> {
        let ruta = ruta_version(&self.mc, version, "json");
        if self.a_fondo || leer_json::<Version>(&ruta).is_none() {
            #[derive(Deserialize)]
            struct Lista { versions: Vec<Item> }
            #[derive(Deserialize)]
            struct Item { id: String, url: String, sha1: String }
            let lista: Lista = self.red.json(VERSIONES).await?;
            let v = lista.versions.into_iter().find(|v| v.id == version).with_context(|| format!("Mojang no ofrece Minecraft {version}"))?;
            self.red.bajar(vec![Archivo::nuevo(v.url, ruta, Some(Hash::Sha1(v.sha1)), 0)], "Descargando Minecraft", 1, true, self.avisar).await?;
        }
        Version::leer(&self.mc, version)
    }

    async fn java(&self, componente: &str) -> Result<PathBuf> {
        #[derive(Deserialize)]
        struct Manifiesto { files: BTreeMap<String, Nodo> }
        #[derive(Deserialize)]
        struct Nodo {
            #[serde(rename = "type")]
            tipo: String,
            #[serde(default)]
            executable: bool,
            downloads: Option<BTreeMap<String, Descarga>>,
            #[cfg_attr(not(unix), allow(dead_code))]
            target: Option<String>,
        }
        let (carpeta, ruta) = (self.java.join(componente), self.java.join(format!("{componente}.json")));
        if self.a_fondo || leer_json::<Manifiesto>(&ruta).is_none() {
            let todos: serde_json::Value = self.red.json(JAVAS).await?;
            let d: Descarga = serde_json::from_value(todos[plataforma_java()][componente][0]["manifest"].clone()).context("Mojang no ofrece Java para este sistema")?;
            self.red.bajar(vec![Archivo::nuevo(d.url, ruta.clone(), Some(Hash::Sha1(d.sha1)), d.size)], "Descargando Java", 1, true, self.avisar).await?;
        }
        let m: Manifiesto = leer_json(&ruta).context("La lista de archivos de Java está dañada")?;
        let mut lista = vec![];
        for (r, n) in &m.files {
            ensure!(!r.split('/').any(|p| p == ".."), "Ruta no permitida en Java: {r}");
            if let ("file", Some(d)) = (n.tipo.as_str(), n.downloads.as_ref().and_then(|d| d.get("raw"))) {
                let mut a = Archivo::nuevo(&d.url, carpeta.join(r), Some(Hash::Sha1(d.sha1.clone())), d.size);
                a.ejecutable = n.executable;
                lista.push(a);
            }
        }
        self.red.bajar(lista, "Descargando Java", 16, self.a_fondo, self.avisar).await?;
        #[cfg(unix)]
        for (r, n) in m.files.iter().filter(|(_, n)| n.tipo == "link") {
            let enlace = carpeta.join(r);
            if let (Some(t), true) = (&n.target, enlace.symlink_metadata().is_err()) {
                fs::create_dir_all(enlace.parent().unwrap())?;
                std::os::unix::fs::symlink(t, &enlace)?;
            }
        }
        // javaw no abre una consola negra detrás del juego.
        let exe = match SISTEMA { "windows" => "bin/javaw.exe", "osx" => "jre.bundle/Contents/Home/bin/java", _ => "bin/java" };
        let exe = carpeta.join(exe);
        ensure!(exe.exists(), "Java quedó incompleto: usa Reparar en los ajustes");
        Ok(exe)
    }

    async fn forge(&self, base: &str, forge: &str, java: &Path) -> Result<String> {
        let (completa, id) = (format!("{base}-{forge}"), format!("{base}-forge-{forge}"));
        let marca = self.mc.join("versions").join(&id).join("instalado");
        if marca.exists() && !self.a_fondo && Version::leer(&self.mc, &id).is_ok() { return Ok(id); }
        let nombre = format!("forge-{completa}-installer.jar");
        let url = format!("{MAVEN_FORGE}/{completa}/{nombre}");
        let sha1 = self.red.texto(&format!("{url}.sha1")).await.context("No se pudo consultar la página de Forge")?;
        let instalador = self.descargas.join(&nombre);
        self.red.bajar(vec![Archivo::nuevo(url, instalador.clone(), Some(Hash::Sha1(sha1.trim().into())), 0)], "Descargando Forge", 1, true, self.avisar).await?;
        // El instalador se niega a trabajar si no ve un perfil del launcher.
        let perfiles = self.mc.join("launcher_profiles.json");
        if !perfiles.exists() { escribir(&perfiles, b"{\"profiles\":{}}")?; }

        aviso(self.avisar, "Instalando Forge", "Tarda uno o dos minutos y solo se hace una vez");
        let mut orden = crate::lanzar::orden(java);
        orden.arg("-Djava.awt.headless=true").arg("-jar").arg(&instalador).arg("--installClient").arg(&self.mc).current_dir(&self.descargas);
        orden.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
        let mut hijo = orden.spawn().context("No se pudo abrir el instalador de Forge")?;
        let (mut salida, mut registro) = (BufReader::new(hijo.stdout.take().unwrap()), String::new());
        let mut linea = vec![];
        while salida.read_until(b'\n', &mut linea).await? > 0 {
            registro.push_str(&String::from_utf8_lossy(&linea));
            linea.clear();
        }
        let fin = hijo.wait().await?;
        let archivo = self.descargas.join("forge-instalador.txt");
        let _ = fs::write(&archivo, &registro);
        if !fin.success() || !ruta_version(&self.mc, &id, "json").exists() {
            let final_ = registro.lines().rev().filter(|l| !l.trim().is_empty()).take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" / ");
            bail!("El instalador de Forge falló: {final_}. El registro completo está en {}", archivo.display());
        }
        let _ = fs::remove_file(&instalador);
        escribir(&marca, b"")?;
        Ok(id)
    }

    fn librerias(&self, v: &Version) -> Result<Vec<Archivo>> {
        let mut lista = vec![];
        for d in v.libraries.iter().filter_map(Libreria::artefacto) {
            let relativa = format!("libraries/{}", d.path);
            if !d.url.is_empty() { lista.push(self.archivo(&relativa, &d)); }
            else if !self.mc.join(&relativa).exists() { bail!("Falta {relativa}: usa Reparar en los ajustes"); }
        }
        Ok(lista)
    }

    async fn recursos(&self, v: &Version) -> Result<()> {
        #[derive(Deserialize)]
        struct Indice { objects: BTreeMap<String, Objeto> }
        #[derive(Deserialize)]
        struct Objeto { hash: String, size: u64 }
        let i = v.asset_index.as_ref().context("La versión no indica sus recursos")?;
        let ruta = format!("assets/indexes/{}.json", i.id);
        let d = Descarga { sha1: i.sha1.clone(), size: i.size, url: i.url.clone(), path: String::new() };
        self.red.bajar(vec![self.archivo(&ruta, &d)], "Descargando recursos", 1, true, self.avisar).await?;
        let indice: Indice = leer_json(&self.mc.join(&ruta)).context("El índice de recursos está dañado")?;
        let lista = indice.objects.into_values().map(|o| {
            let r = format!("{}/{}", &o.hash[..2], o.hash);
            self.archivo(&format!("assets/objects/{r}"), &Descarga { url: format!("{OBJETOS}/{r}"), sha1: o.hash, size: o.size, path: String::new() })
        }).collect();
        self.red.bajar(lista, "Descargando sonidos y texturas", 32, self.a_fondo, self.avisar).await
    }
}

fn carpeta_oficial() -> Option<PathBuf> {
    let r = match SISTEMA { "windows" => dirs::data_dir()?.join(".minecraft"), "osx" => dirs::data_dir()?.join("minecraft"), _ => dirs::home_dir()?.join(".minecraft") };
    r.exists().then_some(r)
}

/// Deja listo Minecraft con Forge. Si ya está todo, no usa la red.
pub async fn preparar(rutas: &Rutas, red: &Red, base: &str, forge: &str, a_fondo: bool, avisar: &Avisar) -> Result<Instalacion> {
    fs::create_dir_all(rutas.descargas())?;
    let mc = rutas.minecraft();
    let o = Obra { red, mc: mc.clone(), java: rutas.java(), descargas: rutas.descargas(), oficial: carpeta_oficial(), a_fondo, avisar };
    aviso(avisar, "Comprobando Minecraft", "");
    let v = o.vanilla(base).await?;
    let java = o.java(v.java_version.as_ref().map_or("java-runtime-gamma", |j| &j.component)).await?;
    let cliente = v.downloads.get("client").context("La versión no trae el cliente")?;
    let mut lista = vec![o.archivo(&format!("versions/{base}/{base}.jar"), cliente)];
    lista.extend(o.librerias(&v)?);
    red.bajar(lista, "Descargando Minecraft", 16, a_fondo, avisar).await?;
    let id = o.forge(base, forge, &java).await?;
    red.bajar(o.librerias(&Version::leer(&mc, &id)?)?, "Descargando Forge", 8, a_fondo, avisar).await?;
    o.recursos(&v).await?;
    // Forge espera el cliente con el nombre de su propia versión, como hace el launcher oficial.
    let (de, a) = (ruta_version(&mc, base, "jar"), ruta_version(&mc, &id, "jar"));
    if fs::metadata(&a).map_or(0, |m| m.len()) != cliente.size {
        let _ = fs::remove_file(&a);
        if fs::hard_link(&de, &a).is_err() { fs::copy(&de, &a)?; }
    }
    Ok(Instalacion { base: base.into(), id, java })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reglas() {
        let r = |j: &str| permitido(&serde_json::from_str::<Vec<Regla>>(j).unwrap());
        let otro = if SISTEMA == "windows" { "osx" } else { "windows" };
        assert!(r("[]"));
        assert!(r(&format!(r#"[{{"action":"allow","os":{{"name":"{SISTEMA}"}}}}]"#)));
        assert!(!r(&format!(r#"[{{"action":"allow","os":{{"name":"{otro}"}}}}]"#)));
        assert!(!r(&format!(r#"[{{"action":"allow"}},{{"action":"disallow","os":{{"name":"{SISTEMA}"}}}}]"#)));
        assert!(!r(r#"[{"action":"allow","features":{"is_demo_user":true}}]"#));
        assert!(!r(r#"[{"action":"allow","os":{"arch":"x86"}}]"#));
    }
}
