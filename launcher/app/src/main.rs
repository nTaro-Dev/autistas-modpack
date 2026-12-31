#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
//! Launcher del modpack Autistas: ventana nativa, sin navegador, que solo gasta CPU cuando algo cambia.
mod escena;
mod imagen;
mod lienzo;
mod marcado;
mod motor;
mod pantalla;
mod sistema;

use lienzo::Lienzo;
use motor::{Evento, Motor, Titular};
use nucleo::ajustes::{ram_max, Ajustes, RAM_MIN};
use nucleo::cuenta::{rechazado_hace_poco, Cuenta, APROBADA};
use nucleo::rutas::Rutas;
use nucleo::sincronizar::{mods_propios, Estado as Instalacion};
use nucleo::Progreso;
use pantalla::{Accion, Estado, Instalado, Vista, FONDO, H, W};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Window, WindowId};

type Superficie = softbuffer::Surface<Rc<Window>, Rc<Window>>;

struct App {
    rutas: Rutas,
    motor: Motor,
    e: Estado,
    ventana: Option<Rc<Window>>,
    superficie: Option<Superficie>,
    /// Dibujo de la izquierda, su ancho y el tamaño de ventana para el que se hizo.
    fondo: (Vec<u32>, usize, PhysicalSize<u32>),
    raton: (f32, f32),
    apretado: Option<Accion>,
    teclas: ModifiersState,
}

impl App {
    fn leer_instalado(&mut self) {
        self.e.instalado = Instalacion::cargar(&self.rutas).map(|i| Instalado { propios: mods_propios(&self.rutas, &i).len(), version: i.version, huella: i.huella });
    }

    fn repintar(&self) { if let Some(v) = &self.ventana { v.request_redraw(); } }

    /// Suelta la memoria de la ventana mientras no se ve. Al restaurarla se vuelve a dibujar.
    fn liberar(&mut self) {
        self.superficie = None;
        self.fondo = Default::default();
        sistema::soltar_memoria();
    }

    fn pintar(&mut self) -> Option<()> {
        let v = self.ventana.clone()?;
        let t = v.inner_size();
        let (w, h) = (t.width as usize, t.height as usize);
        let (nw, nh) = (NonZeroU32::new(t.width)?, NonZeroU32::new(t.height)?);
        if v.is_minimized() == Some(true) { return None; }
        let escala = w as f32 / W;
        if self.fondo.2 != t {
            let fw = ((FONDO * escala).ceil() as usize).min(w);
            let mut px = vec![0; fw * h];
            escena::pintar(&mut Lienzo::nuevo(&mut px, fw, h, escala), W, H, 395.0);
            self.fondo = (px, fw, t);
        }
        if self.superficie.is_none() { self.superficie = Some(Superficie::new(&softbuffer::Context::new(v.clone()).ok()?, v.clone()).ok()?); }
        let s = self.superficie.as_mut()?;
        s.resize(nw, nh).ok()?;
        let mut b = s.buffer_mut().ok()?;
        pantalla::pintar(&mut self.e, &mut b, w, h, &self.fondo.0, self.fondo.1);
        v.pre_present_notify();
        b.present().ok()
    }

    fn bajo_raton(&self) -> Option<Accion> {
        let (x, y) = self.raton;
        self.e.zonas.iter().rev().find(|z| x >= z.caja[0] && x < z.caja[2] && y >= z.caja[1] && y < z.caja[3]).map(|z| z.accion.clone())
    }

    fn gritar(&mut self, t: String, a: Option<(&'static str, Accion)>) { self.e.error = Some((t, a)); }

    fn abrir(&mut self, destino: impl AsRef<std::ffi::OsStr>) { if let Err(e) = open::that_detached(destino) { self.gritar(format!("No se pudo abrir: {e}"), None); } }

    fn hacer(&mut self, bucle: &ActiveEventLoop, a: Accion) {
        match a {
            Accion::Entrar => {
                self.e.error = None;
                self.e.comprobando = true;
                self.motor.entrar();
            }
            Accion::CancelarEntrada => {
                self.motor.cancelar_entrada();
                self.e.esperando = None;
                self.e.ver(Vista::Novedades);
            }
            Accion::Comprobar => if let Some(Titular::SinJuego(p) | Titular::SinNombre(p)) = &self.e.titular {
                self.motor.comprobar(p.clone());
                (self.e.comprobando, self.e.error) = (true, None);
            },
            Accion::Salir => {
                Cuenta::borrar(&self.rutas);
                (self.e.titular, self.e.cara) = (None, None);
                self.e.ver(Vista::Novedades);
            }
            Accion::Hacer(t) => {
                (self.e.error, self.e.medida, self.e.resumen, self.e.oficial_abierto) = (None, None, None, false);
                self.e.ocupado = Some(Progreso { fase: "Preparando".into(), ..Default::default() });
                self.motor.trabajar(t, self.e.nov.as_ref().map(|n| n.pack.clone()), self.e.ajustes.ram_mb);
            }
            Accion::ActualizarLauncher => if let Some(n) = self.e.nov.as_ref().and_then(|n| n.launcher.clone()) {
                (self.e.error, self.e.medida) = (None, None);
                self.e.ocupado = Some(Progreso { fase: "Descargando el launcher nuevo".into(), ..Default::default() });
                self.motor.actualizar_launcher(n);
            },
            Accion::Cancelar => {
                self.motor.cancelar();
                self.e.ocupado = None;
                self.leer_instalado();
            }
            Accion::Buscar => {
                self.e.sin_red = None;
                self.motor.buscar();
            }
            Accion::Ver(v) => self.e.ver(v),
            Accion::Carpeta(c) => {
                let ruta = if c == "respaldos" { self.rutas.respaldos() } else { self.rutas.instancia().join(c) };
                let _ = std::fs::create_dir_all(&ruta);
                self.abrir(ruta);
            }
            Accion::Informe => if let Some(r) = self.e.informe.clone() { self.abrir(r) },
            Accion::Web(u) => self.abrir(u),
            Accion::Ram => {}
            Accion::Minimizar => if let Some(v) = &self.ventana { v.set_minimized(true) },
            Accion::Cerrar => bucle.exit(),
        }
        self.repintar();
    }

    fn mover_raton(&mut self) {
        if self.apretado == Some(Accion::Ram) { self.e.fijar_ram(self.raton.0); }
        let a = self.bajo_raton();
        if a != self.e.encima {
            if let Some(v) = &self.ventana { v.set_cursor(if a.is_some() { CursorIcon::Pointer } else { CursorIcon::Default }); }
            self.e.encima = a;
        } else if self.apretado != Some(Accion::Ram) { return; }
        self.repintar();
    }

    fn tecla(&mut self, bucle: &ActiveEventLoop, k: Key) {
        let n = self.e.zonas.len();
        let con_foco = self.e.foco.and_then(|f| self.e.zonas.get(f)).map(|z| z.accion.clone());
        let mut bajar = |d: f32| self.e.bajado = (self.e.bajado + d).clamp(0.0, self.e.tope_bajado);
        match k.as_ref() {
            Key::Named(NamedKey::Tab) if n > 0 => self.e.foco = Some(match self.e.foco { None => 0, Some(f) if self.teclas.shift_key() => (f + n - 1) % n, Some(f) => (f + 1) % n }),
            Key::Named(NamedKey::Enter | NamedKey::Space) => if let Some(a) = con_foco { self.hacer(bucle, a) },
            Key::Named(t @ (NamedKey::ArrowLeft | NamedKey::ArrowRight)) if con_foco == Some(Accion::Ram) => {
                let r = &mut self.e.ajustes.ram_mb;
                *r = if t == NamedKey::ArrowLeft { *r - 512.min(*r - RAM_MIN) } else { (*r + 512).min(self.e.ram_max) };
                let _ = self.e.ajustes.guardar(&self.rutas);
            }
            Key::Named(NamedKey::ArrowDown) => bajar(48.0),
            Key::Named(NamedKey::ArrowUp) => bajar(-48.0),
            Key::Named(NamedKey::PageDown) => bajar(400.0),
            Key::Named(NamedKey::PageUp) => bajar(-400.0),
            _ => return,
        }
        self.repintar();
    }

    fn al_frente(&self) {
        if let Some(v) = &self.ventana {
            v.set_minimized(false);
            v.focus_window();
        }
    }
}

impl ApplicationHandler<Evento> for App {
    fn resumed(&mut self, bucle: &ActiveEventLoop) {
        if self.ventana.is_some() { return; }
        let monitor = bucle.primary_monitor().or_else(|| bucle.available_monitors().next());
        let escala = monitor.as_ref().map_or(1.0, |m| {
            // En pantallas pequeñas la ventana se encoge para caber.
            let (s, t) = (m.scale_factor(), m.size());
            s.min(t.width as f64 * 0.96 / W as f64).min(t.height as f64 * 0.9 / H as f64).max(0.5)
        });
        let t = PhysicalSize::new((W as f64 * escala) as u32, (H as f64 * escala) as u32);
        let mut a = Window::default_attributes().with_title(sistema::TITULO).with_inner_size(t).with_resizable(false).with_decorations(false);
        if let Some(m) = monitor {
            let (p, s) = (m.position(), m.size());
            a = a.with_position(PhysicalPosition::new(p.x + (s.width.saturating_sub(t.width) / 2) as i32, p.y + (s.height.saturating_sub(t.height) / 2) as i32));
        }
        #[cfg(windows)]
        {
            use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
            let icono = winit::window::Icon::from_resource(1, None).ok();
            a = a.with_undecorated_shadow(true).with_window_icon(icono.clone()).with_taskbar_icon(icono);
        }
        match bucle.create_window(a) {
            Ok(v) => self.ventana = Some(Rc::new(v)),
            Err(e) => {
                eprintln!("No se pudo abrir la ventana: {e}");
                return bucle.exit();
            }
        }
        self.motor.buscar();
        self.repintar();
    }

    fn new_events(&mut self, _: &ActiveEventLoop, causa: StartCause) { if matches!(causa, StartCause::ResumeTimeReached { .. }) { self.repintar(); } }

    fn about_to_wait(&mut self, bucle: &ActiveEventLoop) {
        let visible = self.superficie.is_some();
        bucle.set_control_flow(if visible && self.e.late() { ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(50)) } else { ControlFlow::Wait });
    }

    fn user_event(&mut self, bucle: &ActiveEventLoop, ev: Evento) {
        match ev {
            Evento::Novedades(Ok(n)) => {
                self.e.notas = marcado::leer(&n.pack.notas);
                self.e.nov = Some(n);
            }
            Evento::Novedades(Err(t)) => self.e.sin_red = Some(t),
            // Un aviso que llega después de cancelar no debe reabrir la barra.
            Evento::Progreso(p) => if self.e.ocupado.is_some() { self.e.avanzar(p) },
            Evento::Terminado(r) => {
                self.e.ocupado = None;
                let primera = self.e.instalado.is_none();
                let antes = self.e.instalado.as_ref().map(|i| i.huella.clone());
                self.leer_instalado();
                match r {
                    Ok(Some(r)) => {
                        let igual = antes == self.e.instalado.as_ref().map(|i| i.huella.clone());
                        self.e.resumen = Some((r, if primera { "Modpack instalado" } else if igual { "Instalación reparada" } else { "Modpack actualizado" }));
                        self.e.ver(Vista::Novedades);
                    }
                    Ok(None) => {}
                    Err(t) => self.gritar(t, None),
                }
            }
            Evento::Pagina(Ok(pagina)) => {
                self.e.comprobando = false;
                self.e.esperando = Some(pagina.clone());
                self.e.ver(Vista::Cuenta);
                self.abrir(pagina);
            }
            Evento::Pagina(Err(t)) => {
                self.e.comprobando = false;
                self.gritar(t, None);
            }
            Evento::Acceso(r) => {
                (self.e.comprobando, self.e.esperando) = (false, None);
                match r {
                    Ok(t) => {
                        self.e.ver(if matches!(t, Titular::Listo(_)) { Vista::Novedades } else { Vista::Cuenta });
                        self.e.titular = Some(t);
                    }
                    Err(t) => {
                        if self.e.titular.is_none() { self.e.ver(Vista::Novedades); }
                        self.gritar(t, None);
                    }
                }
                self.al_frente();
            }
            Evento::SinActivar(motivo) => {
                (self.e.comprobando, self.e.esperando, self.e.temporal) = (false, None, true);
                (self.e.titular, self.e.cara) = (None, None);
                self.e.ver(Vista::Novedades);
                self.gritar(format!("{motivo}. Mientras tanto, el juego se abre con el launcher oficial"), None);
                self.al_frente();
            }
            Evento::Caducada => {
                Cuenta::borrar(&self.rutas);
                (self.e.titular, self.e.cara) = (None, None);
            }
            Evento::Cara(c) => self.e.cara = Some(c),
            Evento::OficialAbierto => self.e.oficial_abierto = true,
            Evento::LauncherListo(exe) => match std::process::Command::new(exe).arg(sistema::RELEVO).spawn() {
                Ok(_) => return bucle.exit(),
                Err(e) => {
                    self.e.ocupado = None;
                    self.gritar(format!("El launcher nuevo está instalado, pero no se pudo abrir: {e}. Ciérralo y ábrelo tú"), None);
                }
            },
            Evento::JuegoAbierto => self.e.jugando = true,
            Evento::JuegoEnMarcha => {
                if let Some(v) = &self.ventana { v.set_minimized(true); }
                self.liberar();
                return;
            }
            Evento::JuegoCerrado { bien, causa, informe } => {
                self.e.jugando = false;
                if !bien {
                    let ver = if informe.is_some() { ("Ver el informe", Accion::Informe) } else { ("Ver los registros", Accion::Carpeta("logs")) };
                    self.e.informe = informe;
                    self.gritar(format!("El juego se cerró con un error. {causa}").trim().into(), Some(ver));
                }
                self.al_frente();
            }
        }
        self.repintar();
    }

    fn window_event(&mut self, bucle: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => bucle.exit(),
            WindowEvent::RedrawRequested => { self.pintar(); }
            // Una ventana sin bordes minimizada no siempre mide 0×0 en Windows: hay que preguntarlo.
            WindowEvent::Resized(t) if t.width == 0 || t.height == 0 || self.ventana.as_ref().is_some_and(|v| v.is_minimized() == Some(true)) => self.liberar(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Occluded(false) => self.repintar(),
            WindowEvent::CursorMoved { position: p, .. } => {
                let ancho = self.ventana.as_ref().map_or(W, |v| v.inner_size().width.max(1) as f32);
                self.raton = (p.x as f32 * W / ancho, p.y as f32 * W / ancho);
                self.mover_raton();
            }
            WindowEvent::CursorLeft { .. } if self.apretado.is_none() => {
                self.raton = (-1.0, -1.0);
                self.mover_raton();
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                self.e.foco = None;
                self.apretado = self.bajo_raton();
                if self.apretado == Some(Accion::Ram) { self.mover_raton(); }
                // La ventana no tiene barra de título: se arrastra desde el dibujo o la franja de arriba.
                if let (None, true, Some(v)) = (&self.apretado, self.raton.1 < 56.0 || self.raton.0 < 395.0, &self.ventana) { let _ = v.drag_window(); }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                let a = self.apretado.take();
                if a == Some(Accion::Ram) { let _ = self.e.ajustes.guardar(&self.rutas); }
                if let Some(a) = a.filter(|a| Some(a) == self.bajo_raton().as_ref()) { self.hacer(bucle, a); }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta { MouseScrollDelta::LineDelta(_, y) => y * 48.0, MouseScrollDelta::PixelDelta(p) => p.y as f32 };
                self.e.bajado = (self.e.bajado - d).clamp(0.0, self.e.tope_bajado);
                self.repintar();
            }
            WindowEvent::ModifiersChanged(m) => self.teclas = m.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => self.tecla(bucle, event.logical_key),
            _ => {}
        }
    }
}

fn main() -> anyhow::Result<()> {
    let rutas = Rutas::del_usuario()?;
    let Some(_cerrojo) = sistema::unico(&rutas.raiz) else { return Ok(()) };
    std::thread::spawn(nucleo::launcher::limpiar);
    let bucle = EventLoop::<Evento>::with_user_event().build()?;
    let mut e = Estado::nuevo(Ajustes::cargar(&rutas), ram_max());
    e.temporal = !APROBADA || rechazado_hace_poco(&rutas);
    e.titular = Cuenta::cargar(&rutas).map(|c| Titular::Listo(c.nombre));
    let mut app = App {
        motor: Motor::nuevo(rutas.clone(), bucle.create_proxy(), e.temporal)?,
        rutas, e, ventana: None, superficie: None, fondo: Default::default(), raton: (-1.0, -1.0), apretado: None, teclas: Default::default(),
    };
    app.leer_instalado();
    bucle.run_app(&mut app)?;
    app.motor.cerrar();
    Ok(())
}
