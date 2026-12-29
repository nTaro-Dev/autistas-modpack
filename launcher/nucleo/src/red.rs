//! Descargas en paralelo, con reintentos y comprobación de hash.
use crate::{Avisar, Progreso};
use anyhow::{anyhow, bail, Context, Result};
use futures_util::{stream, TryStreamExt};
use serde::de::DeserializeOwned;
use sha1::Digest;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;

#[derive(Clone, Debug, PartialEq)]
pub enum Hash {
    Sha1(String),
    Sha256(String),
    Sha512(String),
}

enum Calculo {
    Sha1(sha1::Sha1),
    Sha256(sha2::Sha256),
    Sha512(sha2::Sha512),
}

pub fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

impl Calculo {
    fn nuevo(h: &Hash) -> Self {
        match h {
            Hash::Sha1(_) => Self::Sha1(Default::default()),
            Hash::Sha256(_) => Self::Sha256(Default::default()),
            Hash::Sha512(_) => Self::Sha512(Default::default()),
        }
    }
    fn suma(&mut self, d: &[u8]) {
        match self {
            Self::Sha1(c) => c.update(d),
            Self::Sha256(c) => c.update(d),
            Self::Sha512(c) => c.update(d),
        }
    }
    fn fin(self) -> String {
        match self {
            Self::Sha1(c) => hex(&c.finalize()),
            Self::Sha256(c) => hex(&c.finalize()),
            Self::Sha512(c) => hex(&c.finalize()),
        }
    }
}

impl Hash {
    fn valor(&self) -> &str {
        match self { Self::Sha1(v) | Self::Sha256(v) | Self::Sha512(v) => v }
    }
    pub fn coincide(&self, ruta: &Path) -> bool {
        let Ok(mut f) = std::fs::File::open(ruta) else { return false };
        let (mut c, mut buf) = (Calculo::nuevo(self), vec![0; 1 << 16]);
        loop {
            match f.read(&mut buf) {
                Ok(0) => return c.fin().eq_ignore_ascii_case(self.valor()),
                Ok(n) => c.suma(&buf[..n]),
                Err(_) => return false,
            }
        }
    }
}

pub fn sha1_de(datos: &[u8]) -> String { hex(&sha1::Sha1::digest(datos)) }

/// SHA-1 de cualquier lector, por partes: un mod de 50 MB no pasa entero por la memoria.
pub fn sha1_lector(mut f: impl Read) -> std::io::Result<String> {
    let (mut c, mut buf) = (sha1::Sha1::default(), vec![0; 1 << 16]);
    loop {
        match f.read(&mut buf)? {
            0 => return Ok(hex(&c.finalize())),
            n => c.update(&buf[..n]),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Archivo {
    pub url: String,
    pub destino: PathBuf,
    pub hash: Option<Hash>,
    pub tam: u64,
    /// Lugares del disco donde puede estar ya (por ejemplo, el `.minecraft` oficial).
    pub copias: Vec<PathBuf>,
    pub ejecutable: bool,
}

impl Archivo {
    pub fn nuevo(url: impl Into<String>, destino: PathBuf, hash: Option<Hash>, tam: u64) -> Self {
        Self { url: url.into(), destino, hash, tam, copias: vec![], ejecutable: false }
    }
    /// Comprobación rápida: existe y mide lo que debe. Con `a_fondo` recalcula el hash.
    fn listo(&self, a_fondo: bool) -> bool {
        let Ok(m) = std::fs::metadata(&self.destino) else { return false };
        if self.tam != 0 && m.len() != self.tam { return false; }
        !a_fondo || self.hash.as_ref().is_none_or(|h| h.coincide(&self.destino))
    }
}

#[derive(Clone)]
pub struct Red(reqwest::Client);

/// Error que no se arregla reintentando (404, 403...).
#[derive(Debug)]
struct Definitivo(String);
impl std::fmt::Display for Definitivo {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for Definitivo {}

/// ¿Falló por no haber conexión (y no porque el servidor contestara que no)?
pub fn sin_conexion(e: &anyhow::Error) -> bool {
    e.chain().any(|c| c.downcast_ref::<reqwest::Error>().is_some_and(|r| r.is_connect() || r.is_timeout()))
}

fn disco_lleno(e: &anyhow::Error) -> bool { e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::StorageFull) }

impl Red {
    pub fn nueva() -> Result<Self> {
        Ok(Self(
            reqwest::Client::builder()
                .user_agent(concat!("AutistasLauncher/", env!("CARGO_PKG_VERSION")))
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(30))
                .build()?,
        ))
    }
    pub fn cliente(&self) -> &reqwest::Client { &self.0 }

    pub async fn json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let mut ultimo = anyhow!("sin intentos");
        for intento in 0..3 {
            if intento > 0 { tokio::time::sleep(Duration::from_millis(600 * intento)).await; }
            match self.0.get(url).send().await {
                Ok(r) if r.status().is_success() => return r.json().await.with_context(|| format!("Respuesta inesperada de {url}")),
                Ok(r) if r.status().is_client_error() => bail!("{url} respondió {}", r.status()),
                Ok(r) => ultimo = anyhow!("{url} respondió {}", r.status()),
                Err(e) => ultimo = anyhow::Error::new(e).context(format!("No se pudo conectar con {url}")),
            }
        }
        Err(ultimo)
    }

    pub async fn texto(&self, url: &str) -> Result<String> { Ok(self.0.get(url).send().await?.error_for_status()?.text().await?) }

    async fn intento(&self, a: &Archivo, contador: &(dyn Fn(i64) + Send + Sync)) -> Result<()> {
        let r = self.0.get(&a.url).send().await?;
        let estado = r.status();
        if estado.is_client_error() && estado != 408 && estado != 429 { return Err(Definitivo(format!("el servidor respondió {estado}")).into()); }
        let mut r = r.error_for_status()?;
        let mut parcial = a.destino.clone().into_os_string();
        parcial.push(".parte");
        let parcial = PathBuf::from(parcial);
        let mut f = tokio::io::BufWriter::new(tokio::fs::File::create(&parcial).await?);
        let mut calculo = a.hash.as_ref().map(Calculo::nuevo);
        let mut sumado = 0i64;
        let res: Result<()> = async {
            while let Some(t) = r.chunk().await? {
                if let Some(c) = &mut calculo { c.suma(&t); }
                f.write_all(&t).await?;
                sumado += t.len() as i64;
                contador(t.len() as i64);
            }
            f.flush().await?;
            if let (Some(c), Some(h)) = (calculo, &a.hash) {
                if !c.fin().eq_ignore_ascii_case(h.valor()) { bail!("el archivo llegó dañado"); }
            }
            Ok(())
        }
        .await;
        drop(f);
        if let Err(e) = res {
            contador(-sumado);
            let _ = tokio::fs::remove_file(&parcial).await;
            return Err(e);
        }
        #[cfg(unix)]
        if a.ejecutable {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&parcial, std::fs::Permissions::from_mode(0o755))?;
        }
        tokio::fs::rename(&parcial, &a.destino).await?;
        Ok(())
    }

    async fn uno(&self, a: &Archivo, contador: &(dyn Fn(i64) + Send + Sync)) -> Result<()> {
        if let Some(p) = a.destino.parent() { tokio::fs::create_dir_all(p).await.with_context(|| format!("No se pudo crear {}", p.display()))?; }
        for c in &a.copias {
            if std::fs::metadata(c).is_ok_and(|m| m.len() == a.tam) && a.hash.as_ref().is_some_and(|h| h.coincide(c)) && tokio::fs::copy(c, &a.destino).await.is_ok() {
                contador(a.tam as i64);
                return Ok(());
            }
        }
        let nombre = a.destino.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let mut espera = Duration::from_millis(500);
        for resto in (0..5).rev() {
            match self.intento(a, contador).await {
                Ok(()) => return Ok(()),
                Err(e) if resto == 0 || e.is::<Definitivo>() || disco_lleno(&e) => return Err(e.context(format!("No se pudo descargar {nombre}"))),
                Err(_) => tokio::time::sleep(espera).await,
            }
            espera *= 2;
        }
        unreachable!()
    }

    /// Descarga lo que falte de la lista. Si se cancela a medias, lo ya bajado se aprovecha la próxima vez.
    pub async fn bajar(&self, archivos: Vec<Archivo>, fase: &str, a_la_vez: usize, a_fondo: bool, avisar: &Avisar) -> Result<()> {
        let faltan = tokio::task::spawn_blocking(move || {
            let mut vistos = std::collections::HashSet::new();
            archivos.into_iter().filter(|a| vistos.insert(a.destino.clone()) && !a.listo(a_fondo)).collect::<Vec<_>>()
        })
        .await?;
        if faltan.is_empty() { return Ok(()); }
        let total: u64 = faltan.iter().map(|a| a.tam).sum();
        let (hecho, hechos, n) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)), faltan.len());
        let reloj = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let contador = {
            let (hecho, hechos, avisar, fase) = (hecho.clone(), hechos.clone(), avisar.clone(), fase.to_string());
            move |d: i64| {
                let h = if d >= 0 { hecho.fetch_add(d as u64, Ordering::Relaxed) + d as u64 } else { hecho.fetch_sub(-d as u64, Ordering::Relaxed) - (-d as u64) };
                let mut r = reloj.lock().unwrap();
                if r.elapsed() < Duration::from_millis(120) && h < total { return; }
                *r = Instant::now();
                avisar(Progreso { fase: fase.clone(), detalle: format!("{} de {n} archivos", hechos.load(Ordering::Relaxed)), hecho: h.min(total), total });
            }
        };
        stream::iter(faltan.into_iter().map(Ok::<_, anyhow::Error>))
            .try_for_each_concurrent(a_la_vez, |a| {
                let (contador, hechos) = (&contador, &hechos);
                async move {
                    self.uno(&a, contador).await?;
                    hechos.fetch_add(1, Ordering::Relaxed);
                    Ok(())
                }
            })
            .await?;
        avisar(Progreso { fase: fase.into(), detalle: format!("{n} de {n} archivos"), hecho: total, total });
        Ok(())
    }
}
