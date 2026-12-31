//! Trabajo en segundo plano: red, instalación, cuenta y juego. Avisa a la ventana con eventos.
use nucleo::cuenta::{id_aplicacion, Acceso, Caducada, Cuenta, Entrada, Pendiente, SinActivar};
use nucleo::github::{self, Novedades, NuevoLauncher, Publicacion};
use nucleo::red::Red;
use nucleo::rutas::{escribir, Rutas};
use nucleo::sincronizar::{reponer, sincronizar, Estado, Resumen};
use nucleo::{aviso, lanzar, launcher, minecraft, oficial, Avisar, Progreso};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::task::JoinHandle;
use winit::event_loop::EventLoopProxy;

pub enum Evento {
    Novedades(Result<Novedades, String>),
    Progreso(Progreso),
    Terminado(Result<Option<Resumen>, String>),
    /// Página de Microsoft que hay que abrir para iniciar sesión.
    Pagina(Result<String, String>),
    Acceso(Result<Titular, String>),
    Caducada,
    /// Mojang rechaza el launcher: se pasa al launcher oficial.
    SinActivar(String),
    Cara([u32; 64]),
    OficialAbierto,
    /// Ejecutable nuevo ya instalado: hay que abrirlo y cerrar este.
    LauncherListo(PathBuf),
    JuegoAbierto,
    JuegoEnMarcha,
    JuegoCerrado { bien: bool, causa: String, informe: Option<PathBuf> },
}

/// Quién ha entrado y si puede jugar.
pub enum Titular {
    Listo(String),
    SinJuego(Pendiente),
    SinNombre(Pendiente),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tarea {
    Actualizar,
    Reparar,
    Jugar,
}

struct Base {
    rutas: Rutas,
    red: Red,
    buzon: EventLoopProxy<Evento>,
    /// Modo temporal: sin sesión iniciada, el juego se abre con el launcher oficial.
    temporal: AtomicBool,
}

pub struct Motor {
    hilos: tokio::runtime::Runtime,
    base: Arc<Base>,
    trabajo: Option<JoinHandle<()>>,
    entrada: Option<JoinHandle<()>>,
}

pub fn texto(e: anyhow::Error) -> String {
    // La causa técnica va detrás del mensaje principal, sin repetirla.
    let mut partes: Vec<String> = vec![];
    for c in e.chain().map(|c| c.to_string()) { if !partes.iter().any(|p| p.contains(&c)) { partes.push(c); } }
    partes.join(": ")
}

impl Base {
    fn decir(&self, e: Evento) { let _ = self.buzon.send_event(e); }

    fn entrada(&self) -> anyhow::Result<Entrada<'_>> {
        let cliente = id_aplicacion().ok_or_else(|| anyhow::anyhow!("A este launcher todavía le falta la aplicación de Azure para iniciar sesión. Quien lo publica debe configurarla (ver README)"))?;
        Ok(Entrada { red: &self.red, servicios: Default::default(), cliente: cliente.into() })
    }

    /// Guarda la cuenta si puede jugar y cuenta a la ventana quién es.
    async fn acceso(&self, r: anyhow::Result<Acceso>) {
        if let Some(e) = r.as_ref().err().filter(|e| e.is::<SinActivar>()) {
            self.temporal.store(true, Ordering::SeqCst);
            let _ = escribir(&self.rutas.sin_activar(), e.to_string().as_bytes());
            return self.decir(Evento::SinActivar(e.to_string()));
        }
        if r.is_ok() { let _ = std::fs::remove_file(self.rutas.sin_activar()); }
        let r = r.and_then(|a| Ok(match a {
            Acceso::Listo(c, _) => {
                c.guardar(&self.rutas)?;
                Titular::Listo(c.nombre)
            }
            Acceso::SinJuego(p) => Titular::SinJuego(p),
            Acceso::SinNombre(p) => Titular::SinNombre(p),
        }));
        self.decir(Evento::Acceso(r.map_err(texto)));
        self.cara().await;
    }

    async fn cara(&self) {
        let Some(url) = Cuenta::cargar(&self.rutas).and_then(|c| c.piel).filter(|u| u.starts_with("https://textures.minecraft.net/")) else { return };
        let Ok(r) = self.red.cliente().get(url).send().await else { return };
        if let Some(c) = r.bytes().await.ok().and_then(|b| crate::imagen::cara(&b)) { self.decir(Evento::Cara(c)); }
    }

    async fn actualizar(&self, reparar: bool, pack: Option<Publicacion>, avisar: &Avisar) -> anyhow::Result<Resumen> {
        let resumen = match (Estado::cargar(&self.rutas), pack) {
            // Reparar mantiene la versión instalada; si ya no está su .mrpack, se usa la última publicada.
            (Some(e), pack) if reparar => match (reponer(&self.rutas, &self.red, &e, avisar).await, pack) {
                (Err(_), Some(p)) => sincronizar(&self.rutas, &self.red, &p, avisar).await?,
                (r, _) => r?,
            },
            (_, Some(p)) => sincronizar(&self.rutas, &self.red, &p, avisar).await?,
            _ => anyhow::bail!("No hay conexión con GitHub. Revisa tu internet y vuelve a intentarlo"),
        };
        let e = Estado::cargar(&self.rutas).ok_or_else(|| anyhow::anyhow!("No se pudo guardar la instalación"))?;
        minecraft::preparar(&self.rutas, &self.red, &e.minecraft, &e.forge, self.con_oficial(), reparar, avisar).await?;
        Ok(resumen)
    }

    fn con_oficial(&self) -> bool { self.temporal.load(Ordering::SeqCst) && Cuenta::cargar(&self.rutas).is_none() }

    async fn jugar_con_oficial(&self, ram_mb: u64, avisar: &Avisar) -> anyhow::Result<()> {
        let e = Estado::cargar(&self.rutas).ok_or_else(|| anyhow::anyhow!("Primero instala el modpack"))?;
        if !e.intacto(&self.rutas.instancia()) { reponer(&self.rutas, &self.red, &e, avisar).await?; }
        let inst = minecraft::preparar(&self.rutas, &self.red, &e.minecraft, &e.forge, true, false, avisar).await?;
        aviso(avisar, "Preparando el launcher oficial", "");
        let carpeta = oficial::carpeta().ok_or_else(|| anyhow::anyhow!("No se encontró la carpeta de Minecraft"))?;
        oficial::instalar(&self.rutas, &carpeta, &inst, ram_mb, include_bytes!("../recursos/perfil.png"))?;
        oficial::abrir()?;
        self.decir(Evento::OficialAbierto);
        Ok(())
    }

    async fn jugar(self: &Arc<Self>, ram_mb: u64, avisar: &Avisar) -> anyhow::Result<()> {
        if self.con_oficial() { return self.jugar_con_oficial(ram_mb, avisar).await; }
        aviso(avisar, "Comprobando tu cuenta", "");
        let sesion = match self.entrada()?.sesion(&self.rutas).await {
            Ok(Acceso::Listo(_, s)) => s,
            Err(e) if !e.is::<SinActivar>() => return Err(e),
            // La cuenta perdió la licencia, o Mojang rechaza el launcher: la ventana ofrece lo que toque.
            r => {
                Cuenta::borrar(&self.rutas);
                self.acceso(r).await;
                return Ok(());
            }
        };
        let e = Estado::cargar(&self.rutas).ok_or_else(|| anyhow::anyhow!("Primero instala el modpack"))?;
        if !e.intacto(&self.rutas.instancia()) { reponer(&self.rutas, &self.red, &e, avisar).await?; }
        let inst = minecraft::preparar(&self.rutas, &self.red, &e.minecraft, &e.forge, false, false, avisar).await?;
        aviso(avisar, "Abriendo Minecraft", "");
        let inicio = SystemTime::now();
        let mut hijo = lanzar::arrancar(&self.rutas, &inst, ram_mb, &sesion)?;
        self.decir(Evento::JuegoAbierto);
        let base = self.clone();
        tokio::spawn(async move {
            // La ventana de carga de Forge tarda unos segundos en salir: hasta entonces, el launcher sigue a la vista.
            let fin = match tokio::time::timeout(Duration::from_secs(8), hijo.wait()).await {
                Ok(r) => r,
                Err(_) => {
                    base.decir(Evento::JuegoEnMarcha);
                    hijo.wait().await
                }
            };
            let bien = fin.is_ok_and(|c| c.success());
            let (informe, causa) = if bien { (None, String::new()) } else { lanzar::informe(&base.rutas, inicio) };
            base.decir(Evento::JuegoCerrado { bien, causa, informe });
        });
        Ok(())
    }
}

impl Motor {
    pub fn nuevo(rutas: Rutas, buzon: EventLoopProxy<Evento>, temporal: bool) -> anyhow::Result<Self> {
        let hilos = tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(8).enable_all().build()?;
        let m = Self { base: Arc::new(Base { rutas, red: Red::nueva()?, buzon, temporal: temporal.into() }), hilos, trabajo: None, entrada: None };
        let b = m.base.clone();
        m.hilos.spawn(async move { b.cara().await });
        Ok(m)
    }

    pub fn buscar(&self) {
        let b = self.base.clone();
        self.hilos.spawn(async move { b.decir(Evento::Novedades(github::buscar(&b.red, env!("CARGO_PKG_VERSION")).await.map_err(texto))) });
    }

    pub fn trabajar(&mut self, t: Tarea, pack: Option<Publicacion>, ram_mb: u64) {
        let b = self.base.clone();
        self.trabajo = Some(self.hilos.spawn(async move {
            let b2 = b.clone();
            let avisar: Avisar = Arc::new(move |p| b2.decir(Evento::Progreso(p)));
            let r = match t {
                Tarea::Jugar => b.jugar(ram_mb, &avisar).await.map(|_| None),
                t => b.actualizar(t == Tarea::Reparar, pack, &avisar).await.map(Some),
            };
            if r.as_ref().is_err_and(|e| e.is::<Caducada>()) { b.decir(Evento::Caducada); }
            b.decir(Evento::Terminado(r.map_err(texto)));
        }));
    }
    pub fn actualizar_launcher(&mut self, n: NuevoLauncher) {
        let b = self.base.clone();
        self.trabajo = Some(self.hilos.spawn(async move {
            let b2 = b.clone();
            let avisar: Avisar = Arc::new(move |p| b2.decir(Evento::Progreso(p)));
            b.decir(match launcher::actualizar(&b.rutas, &b.red, &n, &avisar).await { Ok(r) => Evento::LauncherListo(r), Err(e) => Evento::Terminado(Err(texto(e))) });
        }));
    }
    pub fn cancelar(&mut self) { if let Some(t) = self.trabajo.take() { t.abort(); } }

    pub fn entrar(&mut self) {
        let b = self.base.clone();
        self.en_entrada(async move {
            let e = match b.entrada() { Ok(e) => e, Err(e) => return b.decir(Evento::Pagina(Err(texto(e)))) };
            match e.empezar().await {
                Err(x) => b.decir(Evento::Pagina(Err(texto(x)))),
                Ok(c) => {
                    b.decir(Evento::Pagina(Ok(c.enlace.clone())));
                    b.acceso(e.esperar(&c).await).await;
                }
            }
        });
    }
    pub fn comprobar(&mut self, p: Pendiente) {
        let b = self.base.clone();
        self.en_entrada(async move {
            let r = match b.entrada() { Ok(e) => e.renovar(&p).await, Err(e) => Err(e) };
            b.acceso(r).await;
        });
    }
    fn en_entrada(&mut self, f: impl std::future::Future<Output = ()> + Send + 'static) {
        self.cancelar_entrada();
        self.entrada = Some(self.hilos.spawn(f));
    }
    pub fn cancelar_entrada(&mut self) { if let Some(t) = self.entrada.take() { t.abort(); } }

    pub fn cerrar(self) { self.hilos.shutdown_background(); }
}
