#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Ventana del launcher: conecta la interfaz (`ui/`) con el núcleo.
use nucleo::ajustes::{ram_max, Ajustes, RAM_MIN};
use nucleo::cuenta::{id_aplicacion, Cuenta, Entrada};
use nucleo::github::{self, Novedades};
use nucleo::red::Red;
use nucleo::rutas::Rutas;
use nucleo::sincronizar::{mods_propios, reponer, sincronizar, Estado, Resumen};
use nucleo::{aviso, lanzar, minecraft, oficial, Avisar};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager, State};

struct App {
    rutas: Rutas,
    red: Red,
    novedades: Mutex<Option<Novedades>>,
    /// Trabajo en curso (instalar, reparar, jugar): solo uno a la vez.
    trabajo: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    entrada: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    jugando: AtomicBool,
    informe: Mutex<Option<std::path::PathBuf>>,
}
type Compartida<'a> = State<'a, Arc<App>>;
type Respuesta<T> = Result<T, String>;

fn texto(e: anyhow::Error) -> String {
    // La causa técnica va detrás del mensaje principal, sin repetirla.
    let mut partes: Vec<String> = vec![];
    for c in e.chain().map(|c| c.to_string()) { if !partes.iter().any(|p| p.contains(&c)) { partes.push(c); } }
    partes.join(": ")
}

fn cuenta(app: &App) -> Value { Cuenta::cargar(&app.rutas).map_or(Value::Null, |c| json!({"nombre": c.nombre, "piel": c.piel})) }

impl App {
    fn directo(&self, a: &Ajustes) -> bool { id_aplicacion().is_some() && !a.usar_oficial }

    fn instalado(&self) -> Value {
        Estado::cargar(&self.rutas).map_or(Value::Null, |e| json!({"version": e.version, "etiqueta": e.etiqueta, "huella": e.huella, "propios": mods_propios(&self.rutas, &e)}))
    }

    async fn preparar(&self, e: &Estado, a: &Ajustes, a_fondo: bool, avisar: &Avisar) -> anyhow::Result<minecraft::Instalacion> {
        minecraft::preparar(&self.rutas, &self.red, &e.minecraft, &e.forge, !self.directo(a), a_fondo, avisar).await
    }

    async fn actualizar(&self, reparar: bool, avisar: &Avisar) -> anyhow::Result<Resumen> {
        let pack = self.novedades.lock().unwrap().as_ref().map(|n| n.pack.clone());
        let anterior = Estado::cargar(&self.rutas);
        let resumen = match (&anterior, pack) {
            // Reparar mantiene la versión instalada; si ya no está su .mrpack, se usa la última publicada.
            (Some(e), pack) if reparar => match (reponer(&self.rutas, &self.red, e, avisar).await, pack) {
                (Err(_), Some(p)) => sincronizar(&self.rutas, &self.red, &p, avisar).await?,
                (r, _) => r?,
            },
            (_, Some(p)) => sincronizar(&self.rutas, &self.red, &p, avisar).await?,
            _ => anyhow::bail!("No hay conexión con GitHub. Revisa tu internet y vuelve a intentarlo"),
        };
        let e = Estado::cargar(&self.rutas).ok_or_else(|| anyhow::anyhow!("No se pudo guardar la instalación"))?;
        self.preparar(&e, &Ajustes::cargar(&self.rutas), reparar, avisar).await?;
        Ok(resumen)
    }

    async fn jugar(self: &Arc<Self>, ventana: &AppHandle, avisar: &Avisar) -> anyhow::Result<()> {
        let (e, a) = (Estado::cargar(&self.rutas).ok_or_else(|| anyhow::anyhow!("Primero instala el modpack"))?, Ajustes::cargar(&self.rutas));
        let sesion = match (self.directo(&a), id_aplicacion()) {
            (true, Some(cliente)) => {
                aviso(avisar, "Comprobando tu cuenta", "");
                Some(Entrada { red: &self.red, servicios: Default::default(), cliente }.sesion(&self.rutas).await?)
            }
            _ => None,
        };
        if !e.intacto(&self.rutas.instancia()) { reponer(&self.rutas, &self.red, &e, avisar).await?; }
        let inst = self.preparar(&e, &a, false, avisar).await?;
        let Some(sesion) = sesion else {
            aviso(avisar, "Preparando el launcher oficial", "");
            let carpeta = oficial::carpeta().ok_or_else(|| anyhow::anyhow!("No se encontró la carpeta de Minecraft"))?;
            oficial::instalar(&self.rutas, &carpeta, &inst, a.ram_mb, &icono())?;
            oficial::abrir()?;
            let _ = ventana.emit("juego", json!({"estado": "oficial"}));
            return Ok(());
        };
        aviso(avisar, "Abriendo Minecraft", "");
        let inicio = SystemTime::now();
        let mut hijo = lanzar::arrancar(&self.rutas, &inst, a.ram_mb, &sesion)?;
        self.jugando.store(true, Ordering::SeqCst);
        let _ = ventana.emit("juego", json!({"estado": "abierto"}));
        let (app, ventana) = (self.clone(), ventana.clone());
        tauri::async_runtime::spawn(async move {
            // La ventana de carga de Forge tarda unos segundos en salir: hasta entonces, el launcher sigue a la vista.
            let pronto = tokio::time::timeout(Duration::from_secs(8), hijo.wait()).await;
            let v = ventana.get_webview_window("main");
            if let (Err(_), true, Some(v)) = (&pronto, a.ocultar, &v) { let _ = v.hide(); }
            let fin = match pronto { Ok(r) => r, Err(_) => hijo.wait().await };
            app.jugando.store(false, Ordering::SeqCst);
            let bien = fin.as_ref().is_ok_and(|c| c.success());
            let (ruta, causa) = if bien { (None, String::new()) } else { lanzar::informe(&app.rutas, inicio) };
            let hay = ruta.is_some();
            *app.informe.lock().unwrap() = ruta;
            if let Some(v) = v {
                let _ = v.show();
                let _ = v.set_focus();
            }
            let _ = ventana.emit("juego", json!({"estado": "cerrado", "bien": bien, "causa": causa, "informe": hay}));
        });
        Ok(())
    }
}

/// Icono del perfil en el launcher oficial.
fn icono() -> String {
    use base64::Engine;
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(include_bytes!("../icons/128x128.png")))
}

#[derive(Serialize)]
struct Inicio {
    launcher: &'static str,
    instalado: Value,
    ajustes: Ajustes,
    ram_min: u64,
    ram_max: u64,
    cuenta: Value,
    /// Esta compilación permite iniciar sesión sin el launcher oficial.
    permite_entrar: bool,
    jugando: bool,
}

#[tauri::command]
fn inicio(app: Compartida) -> Inicio {
    Inicio {
        launcher: env!("CARGO_PKG_VERSION"), instalado: app.instalado(), ajustes: Ajustes::cargar(&app.rutas), ram_min: RAM_MIN, ram_max: ram_max(),
        cuenta: cuenta(&app), permite_entrar: id_aplicacion().is_some(), jugando: app.jugando.load(Ordering::SeqCst),
    }
}

#[tauri::command]
async fn buscar(app: Compartida<'_>) -> Respuesta<Novedades> {
    let n = github::buscar(&app.red, env!("CARGO_PKG_VERSION")).await.map_err(texto)?;
    *app.novedades.lock().unwrap() = Some(n.clone());
    Ok(n)
}

/// `accion`: actualizar, reparar o jugar. Devuelve el resumen de cambios, o `null` si se canceló.
#[tauri::command]
async fn trabajar(app: Compartida<'_>, ventana: AppHandle, accion: String) -> Respuesta<Value> {
    let (aviso_fin, fin) = tokio::sync::oneshot::channel();
    {
        let mut t = app.trabajo.lock().unwrap();
        if t.as_ref().is_some_and(|t| !t.inner().is_finished()) { return Err("Ya hay un trabajo en curso".into()); }
        if app.jugando.load(Ordering::SeqCst) { return Err("Cierra Minecraft antes de cambiar los archivos".into()); }
        let (app, v) = (app.inner().clone(), ventana.clone());
        *t = Some(tauri::async_runtime::spawn(async move {
            let avisar: Avisar = Arc::new(move |p| { let _ = v.emit("progreso", p); });
            let r = match accion.as_str() {
                "jugar" => app.jugar(&ventana, &avisar).await.map(|_| Value::Null),
                a => app.actualizar(a == "reparar", &avisar).await.map(|r| json!({"resumen": r, "instalado": app.instalado()})),
            };
            let _ = aviso_fin.send(r.map_err(texto));
        }));
    }
    fin.await.unwrap_or(Ok(Value::Null))
}

#[tauri::command]
fn cancelar(app: Compartida) {
    if let Some(t) = app.trabajo.lock().unwrap().take() { t.abort(); }
}

#[tauri::command]
fn guardar_ajustes(app: Compartida, ajustes: Ajustes) -> Respuesta<()> { ajustes.guardar(&app.rutas).map_err(texto) }

/// Pide el código y queda esperando: el resultado llega con el evento `cuenta`.
#[tauri::command]
async fn entrar(app: Compartida<'_>, ventana: AppHandle) -> Respuesta<Value> {
    let cliente = id_aplicacion().ok_or("Este launcher no permite iniciar sesión")?;
    let app = app.inner().clone();
    let codigo = Entrada { red: &app.red, servicios: Default::default(), cliente: cliente.clone() }.pedir_codigo().await.map_err(texto)?;
    let datos = json!({"codigo": codigo.user_code, "pagina": codigo.verification_uri});
    let a2 = app.clone();
    let tarea = tauri::async_runtime::spawn(async move {
        let e = Entrada { red: &a2.red, servicios: Default::default(), cliente };
        let r = e.esperar(&codigo).await.and_then(|(c, _)| c.guardar(&a2.rutas));
        let _ = ventana.emit("cuenta", match r { Ok(()) => json!({"cuenta": cuenta(&a2)}), Err(e) => json!({"error": texto(e)}) });
        if let Some(v) = ventana.get_webview_window("main") { let _ = v.set_focus(); }
    });
    if let Some(t) = app.entrada.lock().unwrap().replace(tarea) { t.abort(); }
    Ok(datos)
}

#[tauri::command]
fn salir(app: Compartida) {
    if let Some(t) = app.entrada.lock().unwrap().take() { t.abort(); }
    Cuenta::borrar(&app.rutas);
}

#[tauri::command]
fn abrir(app: Compartida, que: String) -> Respuesta<()> {
    let juego = app.rutas.instancia();
    let ruta = match que.as_str() {
        "juego" => juego,
        "mods" => juego.join("mods"),
        "capturas" => juego.join("screenshots"),
        "respaldos" => app.rutas.respaldos(),
        "registros" => juego.join("logs"),
        "informe" => app.informe.lock().unwrap().clone().ok_or("No hay informe")?,
        url if url.starts_with("https://") => return open::that_detached(url).map_err(|e| e.to_string()),
        _ => return Err("Destino desconocido".into()),
    };
    if que != "informe" { std::fs::create_dir_all(&ruta).map_err(|e| e.to_string())?; }
    open::that_detached(ruta).map_err(|e| format!("No se pudo abrir: {e}"))
}

fn main() {
    let app = Arc::new(App {
        rutas: Rutas::del_usuario().expect("carpeta de datos"),
        red: Red::nueva().expect("cliente de red"),
        novedades: Default::default(), trabajo: Default::default(), entrada: Default::default(), jugando: Default::default(), informe: Default::default(),
    });
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|a, _, _| {
            if let Some(v) = a.get_webview_window("main") {
                let _ = v.show();
                let _ = v.unminimize();
                let _ = v.set_focus();
            }
        }))
        .manage(app)
        .invoke_handler(tauri::generate_handler![inicio, buscar, trabajar, cancelar, guardar_ajustes, entrar, salir, abrir])
        .run(tauri::generate_context!())
        .expect("no se pudo abrir la ventana");
}
