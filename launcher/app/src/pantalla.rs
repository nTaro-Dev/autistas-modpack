//! Estado de la ventana y cómo se dibuja.
use crate::lienzo::{ancho_texto, linea_base, Letra, Lienzo, GRIS, INCLINADO, PAPEL, ROJO, TINTA};
use crate::marcado::{Bloque, Tramo};
use crate::motor::{Tarea, Titular};
use nucleo::ajustes::{Ajustes, RAM_MIN};
use nucleo::github::Novedades;
use nucleo::sincronizar::Resumen;
use nucleo::Progreso;
use std::path::PathBuf;
use std::time::Instant;

pub const W: f32 = 1040.0;
pub const H: f32 = 640.0;
/// Borde izquierdo de la hoja de papel abajo; arriba se desplaza por la inclinación.
const PIE: f32 = 395.0;
/// Hasta dónde llega el dibujo del fondo.
pub const FONDO: f32 = PIE + H * INCLINADO + 4.0;
const X: f32 = 588.0;
const ANCHO: f32 = W - X - 30.0;
const TOPE: f32 = 60.0;
const RAM_X: [f32; 2] = [X, X + 330.0];

pub const COMPRAR: &str = "https://www.minecraft.net/store/minecraft-java-edition";
const NOMBRE: &str = "https://www.minecraft.net/msaprofile";

#[derive(Clone, Debug, PartialEq)]
pub enum Accion {
    Entrar,
    CancelarEntrada,
    Comprobar,
    Salir,
    Hacer(Tarea),
    ActualizarLauncher,
    Cancelar,
    Buscar,
    Ver(Vista),
    Carpeta(&'static str),
    Informe,
    Web(String),
    Ram,
    Minimizar,
    Cerrar,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Vista {
    Novedades,
    Ajustes,
    Cuenta,
}

pub struct Zona {
    pub caja: [f32; 4],
    pub accion: Accion,
}

pub struct Instalado {
    pub version: String,
    pub huella: String,
    pub propios: usize,
}

pub struct Estado {
    pub instalado: Option<Instalado>,
    pub nov: Option<Novedades>,
    pub notas: Vec<Bloque>,
    pub sin_red: Option<String>,
    pub titular: Option<Titular>,
    pub esperando: Option<(String, String)>,
    pub comprobando: bool,
    pub cara: Option<[u32; 64]>,
    pub ocupado: Option<Progreso>,
    /// Fase, momento y bytes de la última medida, y velocidad en bytes por segundo.
    pub medida: Option<(String, Instant, u64, f64)>,
    pub jugando: bool,
    /// Mojang aún no aprobó la aplicación: sin sesión se juega con el launcher oficial.
    pub temporal: bool,
    pub oficial_abierto: bool,
    pub error: Option<(String, Option<(&'static str, Accion)>)>,
    pub resumen: Option<(Resumen, &'static str)>,
    pub informe: Option<PathBuf>,
    pub ajustes: Ajustes,
    pub ram_max: u64,
    pub vista: Vista,
    pub bajado: f32,
    pub tope_bajado: f32,
    pub zonas: Vec<Zona>,
    pub encima: Option<Accion>,
    pub foco: Option<usize>,
    pub nacido: Instant,
}

/// El botón grande: una sola acción posible en cada momento.
pub struct Principal {
    pub texto: &'static str,
    pub accion: Option<Accion>,
    pub estado: String,
    pub detalle: String,
    pub extra: Option<(String, Accion)>,
}

fn mb(b: u64) -> String { if b >= 1_000_000_000 { format!("{:.1} GB", b as f64 / 1e9).replace('.', ",") } else { format!("{} MB", (b as f64 / 1e6).round()) } }

impl Estado {
    pub fn nuevo(ajustes: Ajustes, ram_max: u64) -> Self {
        Self {
            instalado: None, nov: None, notas: vec![], sin_red: None, titular: None, esperando: None, comprobando: false, cara: None, ocupado: None, medida: None, jugando: false, temporal: !nucleo::cuenta::APROBADA, oficial_abierto: false,
            error: None, resumen: None, informe: None, ajustes, ram_max, vista: Vista::Novedades, bajado: 0.0, tope_bajado: 0.0, zonas: vec![], encima: None, foco: None, nacido: Instant::now(),
        }
    }

    pub fn ver(&mut self, v: Vista) {
        self.vista = v;
        self.bajado = 0.0;
    }

    pub fn avanzar(&mut self, p: Progreso) {
        let ahora = Instant::now();
        match &mut self.medida {
            Some((fase, t, hecho, v)) if *fase == p.fase => {
                let s = (ahora - *t).as_secs_f64();
                if s > 1.0 {
                    let nueva = p.hecho.saturating_sub(*hecho) as f64 / s;
                    *v = if *v > 0.0 { *v * 0.6 + nueva * 0.4 } else { nueva };
                    (*t, *hecho) = (ahora, p.hecho);
                }
            }
            m => *m = Some((p.fase.clone(), ahora, p.hecho, 0.0)),
        }
        self.ocupado = Some(p);
    }

    /// Hay que redibujar aunque no pase nada: el corte rojo late mientras no se puede medir el avance.
    pub fn late(&self) -> bool { self.ocupado.as_ref().is_some_and(|p| p.total == 0) }

    pub fn fijar_ram(&mut self, x: f32) {
        let t = ((x - RAM_X[0]) / (RAM_X[1] - RAM_X[0])).clamp(0.0, 1.0);
        let pasos = ((self.ram_max - RAM_MIN) as f32 / 512.0 * t).round() as u64;
        self.ajustes.ram_mb = RAM_MIN + pasos * 512;
    }

    fn con_oficial(&self) -> bool { self.temporal && self.titular.is_none() }

    pub fn principal(&self) -> Principal {
        let p = |texto, accion, estado: &str, detalle: &str| Principal { texto, accion, estado: estado.into(), detalle: detalle.into(), extra: None };
        if self.jugando { return p("Jugando", None, "Minecraft está abierto.", ""); }
        if let Some(o) = &self.ocupado {
            let v = self.medida.as_ref().map_or(0.0, |m| m.3);
            let detalle = if o.total == 0 { o.detalle.clone() } else {
                format!("{} de {}", mb(o.hecho), mb(o.total)) + &if v > 1e5 { format!(", {:.1} MB/s", v / 1e6).replace('.', ",") } else { String::new() }
            };
            // Mientras se reemplazan archivos no se puede parar.
            if o.fase == "Aplicando cambios" { return p("Un momento", None, &o.fase, &detalle); }
            return p("Cancelar", Some(Accion::Cancelar), &o.fase, &detalle);
        }
        if self.comprobando { return p("Un momento", None, "Comprobando tu cuenta", ""); }
        // Primero la cuenta: sin Minecraft comprado no se instala ni se juega. En el modo temporal lo comprueba el launcher oficial.
        let oficial = self.con_oficial();
        match &self.titular {
            None if self.esperando.is_some() => return p("Cancelar", Some(Accion::CancelarEntrada), "Esperando a que inicies sesión", "Sigue los pasos en la página de Microsoft."),
            None if oficial => {}
            None => return p("Entrar", Some(Accion::Entrar), "Inicia sesión con Microsoft", "Hace falta una cuenta que tenga Minecraft: Java Edition."),
            Some(Titular::SinJuego(_)) => return Principal { extra: Some(("Ya lo compré, comprobar otra vez".into(), Accion::Comprobar)), ..p("Comprar", Some(Accion::Web(COMPRAR.into())), "Esta cuenta no tiene Minecraft", "Se abre la página oficial de Minecraft.") },
            Some(Titular::SinNombre(_)) => return Principal { extra: Some(("Ya lo elegí, comprobar otra vez".into(), Accion::Comprobar)), ..p("Elegir nombre", Some(Accion::Web(NOMBRE.into())), "Falta tu nombre de jugador", "Se elige una vez en la página oficial de Minecraft.") },
            Some(Titular::Listo(_)) => {}
        }
        let nueva = self.nov.as_ref().map(|n| n.pack.etiqueta.trim_start_matches('v'));
        let actualizar = Some(Accion::Hacer(Tarea::Actualizar));
        let jugar = Accion::Hacer(Tarea::Jugar);
        match (&self.instalado, &self.nov) {
            (None, Some(_)) => p("Instalar", actualizar, &format!("Versión {}", nueva.unwrap_or("")), if oficial { "La primera vez baja alrededor de 600 MB. Después, solo lo que cambie." } else { "La primera vez baja alrededor de 1,2 GB. Después, solo lo que cambie." }),
            (None, None) => match &self.sin_red {
                Some(e) => p("Reintentar", Some(Accion::Buscar), "No se pudo consultar GitHub", e),
                None => p("Un momento", None, "Buscando el modpack", ""),
            },
            (Some(i), Some(n)) if n.pack.huella != i.huella => Principal {
                extra: Some((format!("Jugar con la {}", i.version), jugar)),
                ..p("Actualizar", actualizar, &format!("De la {} a la {}", i.version, nueva.unwrap_or("")), "Solo se baja lo que cambió. Tus mundos y ajustes se quedan.")
            },
            _ if oficial && self.oficial_abierto => p("Jugar", Some(jugar), "Launcher oficial abierto", "Elige allí la instalación «Autistas» y pulsa Jugar. Si no aparece, cierra ese launcher y prueba otra vez."),
            (Some(i), n) => {
                let detalle = if self.sin_red.is_some() { "Sin conexión con GitHub: no se sabe si hay una versión nueva." } else if oficial { "Se abre con el launcher oficial de Minecraft." } else { "" };
                let extra = oficial.then(|| ("¿No tienes Minecraft? Cómpralo aquí".into(), Accion::Web(COMPRAR.into())));
                Principal { extra, ..p("Jugar", Some(jugar), &format!("Versión {}{}", i.version, if n.is_some() { ", al día" } else { "" }), detalle) }
            }
        }
    }
}

struct Pintor<'a, 'b> {
    l: Lienzo<'a>,
    e: &'b Estado,
    zonas: Vec<Zona>,
}

impl Pintor<'_, '_> {
    /// Registra una zona que se puede pulsar. Devuelve si el ratón está encima.
    fn zona(&mut self, c: [f32; 4], accion: Accion) -> bool {
        let (r, e) = (self.l.recorte.map(|v| v as f32), self.l.escala);
        let caja = [c[0].max(r[0] / e), c[1].max(r[1] / e), c[2].min(r[2] / e), c[3].min(r[3] / e)];
        let encima = self.e.encima.as_ref() == Some(&accion);
        if caja[0] < caja[2] && caja[1] < caja[3] { self.zonas.push(Zona { caja, accion }); }
        encima
    }

    /// Texto con saltos de línea y estilos mezclados. Devuelve la altura siguiente; con `pintar` falso solo mide.
    fn parrafo(&mut self, x: f32, mut y: f32, ancho: f32, tam: f32, alto: f32, color: u32, tramos: &[Tramo], pintar: bool) -> f32 {
        #[derive(PartialEq)]
        enum Antes { Nada, Espacio, Corte }
        // Palabras: los trozos pegados de estilos distintos («**Mods**:») no se separan.
        let mut palabras: Vec<(Antes, Vec<(usize, String, f32)>)> = vec![];
        let mut espacio = false;
        for (i, t) in tramos.iter().enumerate() {
            let margen = if t.codigo { 10.0 } else { 0.0 };
            for (n, trozo) in t.texto.split(' ').enumerate() {
                espacio |= n > 0;
                if trozo.is_empty() { continue; }
                let mide = |s: &str| ancho_texto(t.letra, tam, s) + margen;
                // Una ruta más larga que el renglón se parte por donde haga falta.
                let mut resto = trozo;
                let mut antes = if espacio { Antes::Espacio } else { Antes::Nada };
                while !resto.is_empty() {
                    let mut fin = resto.len();
                    while mide(&resto[..fin]) > ancho { fin = resto[..fin].char_indices().next_back().map_or(0, |(i, _)| i); }
                    if fin == 0 { fin = resto.chars().next().map_or(1, char::len_utf8); }
                    let pieza = (i, resto[..fin].to_string(), mide(&resto[..fin]));
                    match palabras.last_mut() {
                        Some(p) if antes == Antes::Nada => p.1.push(pieza),
                        _ => palabras.push((antes, vec![pieza])),
                    }
                    resto = &resto[fin..];
                    antes = Antes::Corte;
                }
                espacio = false;
            }
        }
        let hueco = ancho_texto(Letra::Normal, tam, " ").max(tam * 0.25);
        let (mut cx, mut anterior) = (x, usize::MAX);
        for (antes, piezas) in palabras {
            let mide: f32 = piezas.iter().map(|p| p.2).sum();
            let sep = if antes == Antes::Espacio { hueco } else { 0.0 };
            if cx > x && cx + sep + mide > x + ancho + 0.5 {
                cx = x;
                y += alto;
                anterior = usize::MAX;
            } else if cx > x {
                if pintar && sep > 0.0 && anterior == piezas[0].0 && tramos[anterior].enlace.is_some() {
                    let base = linea_base(tramos[anterior].letra, tam, y, alto);
                    let c = if self.e.encima == tramos[anterior].enlace.clone().map(Accion::Web) { ROJO } else { color };
                    self.l.caja(cx, base + 3.0, cx + sep, base + 4.0, c);
                }
                cx += sep;
            }
            for (i, texto, w) in piezas {
                let t = &tramos[i];
                if pintar {
                    let base = linea_base(t.letra, tam, y, alto);
                    let mut c = color;
                    if let Some(u) = &t.enlace {
                        if self.zona([cx, y, cx + w, y + alto], Accion::Web(u.clone())) { c = ROJO; }
                        self.l.caja(cx, base + 3.0, cx + w, base + 4.0, c);
                    }
                    if t.codigo { self.l.caja(cx, y + 2.0, cx + w, y + alto - 3.0, 0xdedacd); }
                    self.l.texto(t.letra, tam, cx + if t.codigo { 5.0 } else { 0.0 }, base, if t.cursiva { 0.2 } else { 0.0 }, c, &texto);
                }
                cx += w;
                anterior = i;
            }
        }
        y + alto
    }
    fn normal(&mut self, x: f32, y: f32, ancho: f32, tam: f32, color: u32, t: &str) -> f32 { self.parrafo(x, y, ancho, tam, (tam * 1.6).round(), color, &[Tramo::normal(t)], true) }

    fn enlace(&mut self, x: f32, y: f32, tam: f32, letra: Letra, colores: [u32; 2], t: &str, a: Accion) -> f32 {
        let (alto, w) = ((tam * 1.6).round(), ancho_texto(letra, tam, t));
        let c = colores[self.zona([x, y, x + w, y + alto], a) as usize];
        let base = linea_base(letra, tam, y, alto);
        self.l.texto(letra, tam, x, base, 0.0, c, t);
        self.l.caja(x, base + 3.0, x + w, base + 4.0, c);
        y + alto
    }

    /// Botón de borde grueso. Devuelve dónde termina a la derecha.
    fn boton(&mut self, x: f32, y: f32, t: &str, a: Option<Accion>) -> f32 {
        let w = ancho_texto(Letra::Negrita, 14.0, t) + 34.0;
        let tinta = if a.is_some() { TINTA } else { 0x9b9891 };
        let encima = a.is_some_and(|a| self.zona([x, y, x + w, y + 38.0], a));
        self.l.marco(x, y, x + w, y + 38.0, 3.0, tinta);
        if encima { self.l.caja(x, y, x + w, y + 38.0, TINTA); }
        self.l.texto(Letra::Negrita, 14.0, x + 17.0, linea_base(Letra::Negrita, 14.0, y, 38.0), 0.0, if encima { PAPEL } else { tinta }, t);
        x + w
    }

    fn titulo(&mut self, y: f32, t: &str) -> f32 {
        self.l.texto(Letra::Titulo, 19.0, X, linea_base(Letra::Titulo, 19.0, y, 25.0), 0.0, TINTA, t);
        y + 33.0
    }
    fn grande(&mut self, y: f32, t: &str) -> f32 { self.parrafo(X, y, ANCHO, 38.0, 43.0, TINTA, &[Tramo { letra: Letra::Titulo, ..Tramo::normal(t) }], true) }

    fn mando(&mut self) {
        let p = self.e.principal();
        let (x0, x1, y0, y1) = (52.0, 52.0 + PIE - 74.0, H - 248.0, H - 160.0);
        let activo = p.accion.is_some();
        let cancela = matches!(p.accion, Some(Accion::Cancelar | Accion::CancelarEntrada));
        let encima = p.accion.is_some_and(|a| self.zona([x0, y0, x1 + 23.0, y1], a));
        let (fondo, letra) = match (activo, cancela, encima) {
            (false, ..) => (0x2b2b33, PAPEL),
            (_, true, false) => (TINTA, PAPEL),
            (_, true, true) => (0x7a0b1d, PAPEL),
            (.., false) => (PAPEL, TINTA),
            _ => (0xffffff, TINTA),
        };
        // Al pasar el ratón, el botón se acerca a su sombra roja.
        let d = if encima && !cancela { 5.0 } else { 0.0 };
        let (x0, x1, y0, y1) = (x0 + d, x1 + d, y0 + d, y1 + d);
        let mut capa = |g: f32, dx: f32, c: u32| self.l.banda([x0 - g + dx, x1 + g + dx], [y0 - g + dx, y1 + g + dx], y1 + dx, INCLINADO, c);
        if activo && !cancela { capa(3.0, 10.0 - d, ROJO); }
        capa(3.0, 0.0, if activo { PAPEL } else { 0x55555e });
        capa(0.0, 0.0, if activo { TINTA } else { fondo });
        capa(-4.0, 0.0, fondo);
        let t = p.texto.to_uppercase();
        let tam = if t.len() > 11 { 30.0 } else if cancela || t.len() > 8 { 34.0 } else { 46.0 };
        let centro = (x0 + x1) / 2.0 + (y1 - y0) / 2.0 * INCLINADO;
        let base = linea_base(Letra::Titulo, tam, y0, y1 - y0);
        self.l.texto(Letra::Titulo, tam, centro - ancho_texto(Letra::Titulo, tam, &t) / 2.0 - tam * 0.1, base, INCLINADO, letra, &t);

        let mut y = H - 134.0;
        y = self.parrafo(40.0, y, 310.0, 15.0, 24.0, PAPEL, &[Tramo::negrita(p.estado)], true);
        if !p.detalle.is_empty() { y = self.normal(40.0, y, 300.0, 14.0, 0xc9c5bb, &p.detalle); }
        if let Some((t, a)) = p.extra { self.enlace(40.0, y + 4.0, 15.0, Letra::Normal, [PAPEL, 0xff6b80], &t, a); }

        if let Some((t, a)) = &self.e.error {
            let (x0, x1, t) = (40.0, 356.0, [Tramo::normal(t.clone())]);
            let alto = self.parrafo(x0 + 18.0, 0.0, x1 - x0 - 36.0, 14.0, 20.0, TINTA, &t, false) + if a.is_some() { 28.0 } else { 0.0 } + 28.0;
            let y1 = H - 274.0;
            let y0 = (y1 - alto).max(12.0);
            self.l.caja(x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0, ROJO);
            self.l.caja(x0, y0, x1, y1, TINTA);
            self.l.caja(x0 + 3.0, y0 + 3.0, x1 - 3.0, y1 - 3.0, PAPEL);
            let y = self.parrafo(x0 + 18.0, y0 + 14.0, x1 - x0 - 36.0, 14.0, 20.0, TINTA, &t, true);
            if let Some((t, a)) = a { self.enlace(x0 + 18.0, y + 5.0, 14.0, Letra::Negrita, [TINTA, ROJO], t, a.clone()); }
        }
    }

    fn corte(&mut self) {
        let (x, llena) = ([PIE - 40.0, PIE - 12.0], self.e.ocupado.as_ref());
        self.l.banda(x, [0.0, H], H, INCLINADO, if llena.is_some() { 0x38101a } else { ROJO });
        match llena {
            Some(p) if p.total > 0 => self.l.banda(x, [H * (1.0 - p.hecho as f32 / p.total as f32), H], H, INCLINADO, ROJO),
            Some(_) => {
                // Sin medida posible, un tramo rojo sube una y otra vez.
                let t = (self.e.nacido.elapsed().as_secs_f32() / 1.6).fract() * (H + 220.0);
                self.l.banda(x, [(H - t).max(0.0), (H - t + 220.0).clamp(0.0, H)], H, INCLINADO, ROJO);
            }
            None => {}
        }
        self.l.banda([PIE - 4.0, W * 2.0], [0.0, H], H, INCLINADO, PAPEL);
    }

    fn barra(&mut self) {
        let mut x = X;
        for (t, v) in [("Novedades", Vista::Novedades), ("Ajustes", Vista::Ajustes)] {
            let w = ancho_texto(Letra::Titulo, 21.0, t);
            let activa = self.e.vista == v;
            let encima = self.zona([x, 14.0, x + w, 50.0], Accion::Ver(v));
            self.l.texto(Letra::Titulo, 21.0, x, linea_base(Letra::Titulo, 21.0, 16.0, 28.0), 0.0, if activa || encima { TINTA } else { GRIS }, t);
            if activa { self.l.caja(x, 46.0, x + w, 50.0, ROJO); }
            x += w + 22.0;
        }
        for (x, a) in [(W - 80.0, Accion::Minimizar), (W - 46.0, Accion::Cerrar)] {
            let cerrar = a == Accion::Cerrar;
            let encima = self.zona([x, 14.0, x + 32.0, 46.0], a);
            if encima { self.l.caja(x, 14.0, x + 32.0, 46.0, if cerrar { ROJO } else { TINTA }); }
            let (c, m, n) = (if encima { PAPEL } else { TINTA }, x + 16.0, 30.0);
            if cerrar {
                for s in [1.0, -1.0] { self.l.poligono(&[(m - 5.6 * s, n - 4.4), (m - 4.4 * s, n - 5.6), (m + 5.6 * s, n + 4.4), (m + 4.4 * s, n + 5.6)], c, 1.0); }
            } else { self.l.caja(m - 6.0, n + 3.0, m + 6.0, n + 5.0, c); }
        }
    }

    fn novedades(&mut self, mut y: f32) -> f32 {
        let e = self.e;
        if let Some(n) = e.nov.as_ref().and_then(|n| n.launcher.as_ref()).filter(|_| e.ocupado.is_none() && !e.jugando) {
            // Fuera de Windows no se publica ejecutable: se abre la página.
            let (accion, t) = if cfg!(windows) && n.exe.is_some() { (Accion::ActualizarLauncher, "Actualizar ahora") } else { (Accion::Web(n.pagina.clone()), "Descargarlo") };
            let encima = self.zona([X, y, X + ANCHO, y + 40.0], accion);
            self.l.caja(X, y, X + ANCHO, y + 40.0, if encima { ROJO } else { TINTA });
            self.l.texto(Letra::Negrita, 14.0, X + 14.0, linea_base(Letra::Negrita, 14.0, y, 40.0), 0.0, PAPEL, &format!("Hay un launcher nuevo, el {}. {t}", n.version));
            y += 58.0;
        }
        if let Some((r, titulo)) = &e.resumen { y = self.resumen(y, r, titulo); }
        let Some(n) = &e.nov else {
            y = self.grande(y, "Autistas");
            let t = if e.sin_red.is_some() { "No se pudieron cargar las novedades. Revisa tu conexión." } else { "Buscando novedades" };
            return self.normal(X, y + 8.0, ANCHO, 15.0, GRIS, t);
        };
        y = self.grande(y, &n.pack.nombre);
        y = self.normal(X, y, ANCHO, 14.0, GRIS, &crate::marcado::fecha(&n.pack.fecha)) + 8.0;
        for b in &e.notas {
            y = match b {
                Bloque::Titulo(t) => self.parrafo(X, y + 12.0, ANCHO, 19.0, 26.0, TINTA, t, true),
                Bloque::Parrafo(t) => self.parrafo(X, y + 9.0, ANCHO, 15.0, 24.0, TINTA, t, true),
                Bloque::Punto(t) => {
                    self.l.caja(X + 5.0, y + 18.0, X + 11.0, y + 24.0, ROJO);
                    self.parrafo(X + 18.0, y + 8.0, ANCHO - 18.0, 15.0, 24.0, TINTA, t, true)
                }
            };
        }
        y
    }

    fn resumen(&mut self, y: f32, r: &Resumen, titulo: &str) -> f32 {
        let limpio = |v: &[String]| v.iter().map(|n| n.trim_end_matches(".jar").trim_end_matches(".zip")).collect::<Vec<_>>().join(", ");
        let mut lineas = vec![];
        if titulo == "Modpack instalado" { lineas.push(vec![Tramo::normal(format!("{} mods y resource packs. La próxima actualización solo bajará lo que cambie.", r.nuevos.len()))]); }
        else {
            for (n, v) in [("Nuevos:", &r.nuevos), ("Actualizados:", &r.actualizados), ("Quitados:", &r.quitados)] {
                if !v.is_empty() { lineas.push(vec![Tramo::negrita(n), Tramo::normal(format!(" {}", limpio(v)))]); }
            }
            if lineas.is_empty() { lineas.push(vec![Tramo::normal(if titulo == "Instalación reparada" { "Todos los archivos están completos." } else { "Cambiaron solo ajustes del pack." })]); }
        }
        if !r.respaldados.is_empty() { lineas.push(vec![Tramo::normal("El pack cambió archivos que tú habías modificado: tus copias están en Ajustes, Respaldos.")]); }
        let mut fin = y;
        for pintar in [false, true] {
            if pintar {
                self.l.marco(X, y, X + ANCHO, fin + 14.0, 3.0, TINTA);
                self.l.texto(Letra::Titulo, 19.0, X + 18.0, linea_base(Letra::Titulo, 19.0, y + 14.0, 25.0), 0.0, TINTA, titulo);
            }
            fin = y + 38.0;
            for t in &lineas { fin = self.parrafo(X + 18.0, fin + 5.0, ANCHO - 36.0, 14.0, 21.0, TINTA, t, pintar); }
        }
        fin + 34.0
    }

    fn ajustes(&mut self, mut y: f32) -> f32 {
        let e = self.e;
        y = self.titulo(y, "Cuenta");
        if let Some(Titular::Listo(nombre)) = &e.titular {
            let mut x = X;
            if let Some(c) = &e.cara {
                self.l.caja(x, y, x + 38.0, y + 38.0, TINTA);
                for (i, c) in c.iter().enumerate() {
                    let (cx, cy) = (x + 3.0 + (i % 8) as f32 * 4.0, y + 3.0 + (i / 8) as f32 * 4.0);
                    self.l.caja(cx, cy, cx + 4.0, cy + 4.0, *c);
                }
                x += 50.0;
            }
            x += self.l.texto(Letra::Negrita, 17.0, x, linea_base(Letra::Negrita, 17.0, y, 38.0), 0.0, TINTA, nombre) + 14.0;
            self.enlace(x, y + 7.0, 15.0, Letra::Normal, [TINTA, ROJO], "Cerrar sesión", Accion::Salir);
        } else {
            self.boton(X, y, "Iniciar sesión con Microsoft", Some(Accion::Entrar));
            if e.temporal { y = self.normal(X, y + 46.0, ANCHO, 14.0, GRIS, "Opcional por ahora: Mojang aún no aprobó este launcher y puede dar error. Mientras tanto se juega con el launcher oficial.") - 40.0; }
        }
        y = self.titulo(y + 62.0, "Memoria para el juego");
        let gb = e.ajustes.ram_mb as f32 / 1024.0;
        let px = RAM_X[0] + (e.ajustes.ram_mb - RAM_MIN) as f32 / (e.ram_max - RAM_MIN).max(1) as f32 * (RAM_X[1] - RAM_X[0]);
        self.zona([RAM_X[0] - 8.0, y, RAM_X[1] + 12.0, y + 28.0], Accion::Ram);
        self.l.caja(RAM_X[0], y + 12.0, RAM_X[1], y + 16.0, TINTA);
        self.l.banda([px - 11.0, px + 5.0], [y, y + 28.0], y + 28.0, INCLINADO, TINTA);
        self.l.banda([px - 8.0, px + 2.0], [y + 3.0, y + 25.0], y + 28.0, INCLINADO, ROJO);
        let t = format!("{gb:.1} GB").replace(".0", "").replace('.', ",");
        self.l.texto(Letra::Titulo, 24.0, RAM_X[1] + 22.0, linea_base(Letra::Titulo, 24.0, y, 28.0), 0.0, TINTA, &t);
        let nota = if gb < 4.0 { "Con menos de 4 GB el pack puede cerrarse." } else if gb > 8.0 { "Más de 8 GB rara vez ayuda." } else { "4 GB bastan. Sube a 6 si juegas con shaders." };
        y = self.normal(X, y + 32.0, ANCHO, 14.0, GRIS, nota);
        y = self.titulo(y + 22.0, "Carpetas");
        let mut x = X;
        for (t, c) in [("Juego", ""), ("Mods", "mods"), ("Capturas", "screenshots"), ("Registros", "logs"), ("Respaldos", "respaldos")] {
            let w = ancho_texto(Letra::Negrita, 14.0, t) + 34.0;
            if x + w > X + ANCHO { (x, y) = (X, y + 46.0); }
            x = self.boton(x, y, t, Some(Accion::Carpeta(c))) + 8.0;
        }
        let propios = match e.instalado.as_ref().map_or(0, |i| i.propios) {
            0 => "Los mods que añadas tú se conservan al actualizar.".into(),
            1 => "Añadiste un mod tuyo: las actualizaciones no lo tocan.".into(),
            n => format!("Añadiste {n} mods tuyos: las actualizaciones no los tocan."),
        };
        y = self.normal(X, y + 44.0, ANCHO, 14.0, GRIS, &propios);
        y = self.titulo(y + 22.0, "Si algo falla");
        let puede = e.instalado.is_some() && e.ocupado.is_none() && !e.jugando && (e.con_oficial() || matches!(e.titular, Some(Titular::Listo(_))));
        self.boton(X, y, "Reparar la instalación", puede.then_some(Accion::Hacer(Tarea::Reparar)));
        y = self.normal(X, y + 46.0, ANCHO, 14.0, GRIS, "Comprueba todos los archivos y repone los dañados. Tus mundos y ajustes se quedan como están.");
        self.l.caja(X, y + 18.0, X + ANCHO, y + 21.0, TINTA);
        let web = |t: &str, u: &str| Tramo { enlace: Some(u.into()), ..Tramo::normal(t) };
        self.parrafo(X, y + 30.0, ANCHO, 14.0, 22.0, GRIS, &[
            Tramo::normal(format!("Launcher {}. Usa ", env!("CARGO_PKG_VERSION"))), web("Forge", "https://files.minecraftforge.net"), Tramo::normal(", que se mantiene con "),
            web("donaciones", "https://www.patreon.com/LexManos"), Tramo::normal(". No es un producto de Mojang ni de Microsoft."),
        ], true)
    }

    fn cuenta(&mut self, mut y: f32) -> f32 {
        let e = self.e;
        match (&e.titular, &e.esperando) {
            (None, Some((codigo, pagina))) => {
                y = self.grande(y, "Inicia sesión");
                y = self.normal(X, y + 12.0, ANCHO, 15.0, TINTA, "Sigue los pasos en la página de Microsoft que se abrió en tu navegador. Si te pide un código, es este:");
                self.l.texto(Letra::Titulo, 58.0, X, linea_base(Letra::Titulo, 58.0, y + 14.0, 70.0), 0.0, TINTA, codigo);
                self.boton(X, y + 100.0, "Abrir la página otra vez", Some(Accion::Web(pagina.clone())));
                self.normal(X, y + 152.0, ANCHO, 14.0, GRIS, "Esta ventana seguirá sola cuando termines. Tu contraseña nunca pasa por el launcher.")
            }
            (Some(Titular::SinJuego(_)), _) => {
                y = self.grande(y, "Esta cuenta no tiene Minecraft");
                y = self.normal(X, y + 12.0, ANCHO, 15.0, TINTA, "Para jugar necesitas Minecraft: Java Edition. Cómpralo en la página oficial con esta misma cuenta de Microsoft y vuelve aquí.");
                y = self.normal(X, y + 10.0, ANCHO, 15.0, TINTA, "¿Lo tienes en otra cuenta? Entra con esa.");
                self.boton(X, y + 14.0, "Entrar con otra cuenta", Some(Accion::Salir));
                y + 52.0
            }
            (Some(Titular::SinNombre(_)), _) => {
                y = self.grande(y, "Elige tu nombre de jugador");
                y = self.normal(X, y + 12.0, ANCHO, 15.0, TINTA, "Tu cuenta ya tiene Minecraft, pero todavía no elegiste el nombre que verán los demás. Se hace una vez en la página oficial.");
                self.boton(X, y + 14.0, "Entrar con otra cuenta", Some(Accion::Salir));
                y + 52.0
            }
            _ => self.novedades(y),
        }
    }
}

/// Dibuja la ventana entera. `fondo` es el dibujo guardado de la izquierda, de `fondo_w` píxeles de ancho.
pub fn pintar(e: &mut Estado, px: &mut [u32], w: usize, h: usize, fondo: &[u32], fondo_w: usize) {
    for (fila, f) in px.chunks_exact_mut(w).zip(fondo.chunks_exact(fondo_w)) {
        let n = fondo_w.min(w);
        fila[..n].copy_from_slice(&f[..n]);
        fila[n..].fill(PAPEL);
    }
    let mut p = Pintor { l: Lienzo::nuevo(px, w, h, w as f32 / W), e, zonas: vec![] };
    p.corte();
    p.mando();
    p.barra();
    p.l.recortar(X - 6.0, TOPE, W, H);
    let y = 72.0 - e.bajado;
    let fin = match e.vista { Vista::Novedades => p.novedades(y), Vista::Ajustes => p.ajustes(y), Vista::Cuenta => p.cuenta(y) };
    let total = fin - y + 36.0;
    let hueco = H - TOPE;
    if total > hueco {
        let largo = hueco * hueco / total;
        let arriba = TOPE + (hueco - largo) * (e.bajado / (total - hueco)).min(1.0);
        p.l.caja(W - 8.0, arriba + 2.0, W - 4.0, arriba + largo - 2.0, 0xb9b5aa);
    }
    p.l.sin_recorte();
    if let Some(z) = e.foco.and_then(|f| p.zonas.get(f)) {
        let [x0, y0, x1, y1] = z.caja;
        p.l.marco(x0 - 5.0, y0 - 5.0, x1 + 5.0, y1 + 5.0, 3.0, ROJO);
    }
    let zonas = p.zonas;
    (e.zonas, e.tope_bajado) = (zonas, (total - hueco).max(0.0));
    e.bajado = e.bajado.min(e.tope_bajado);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use nucleo::cuenta::Pendiente;
    use nucleo::github::Publicacion;

    const NOTAS: &str = "- **Mods nuevos:** cofres de hierro, simples y dobles (Iron Chests y Double Iron Chests), hornos mejorados (Iron Furnaces), Quark y Carry On, que levanta cofres y animales: agáchate y haz clic derecho con las manos vacías.\n- **Bloquear con Tinkers:** la espada, la cuchilla y la guadaña ya usan la guardia de Epic Fight. Antes hacía falta ponerles la mejora *Blocking*.\n- **Teclas de Quark** sin choques con el resto.\n\n**Si traes un mundo de la 2.2, haz una copia** y pon su contenido dentro de `world`, sin borrar `world/datapacks`. Mira [la guía](https://github.com).\n**Cliente:** `Autistas-Cliente.zip` trae todo.\n## Otro título\nY más texto para que haya que bajar con la rueda del ratón hasta llegar al final de las novedades de esta versión.";

    fn estado(titular: Option<Titular>, instalada: Option<&str>) -> Estado {
        let mut e = Estado::nuevo(Ajustes::default(), 12288);
        let pack = Publicacion { etiqueta: "v2.3.0".into(), nombre: "Autistas 2.3".into(), fecha: "2026-12-29T18:34:27Z".into(), huella: "2.3.0".into(), ..Default::default() };
        e.nov = Some(Novedades { pack, launcher: None });
        e.notas = crate::marcado::leer(NOTAS);
        e.titular = titular;
        e.instalado = instalada.map(|v| Instalado { version: v.into(), huella: v.into(), propios: 1 });
        e
    }
    fn aprobado(titular: Option<Titular>, instalada: Option<&str>) -> Estado { Estado { temporal: false, ..estado(titular, instalada) } }
    fn listo() -> Option<Titular> { Some(Titular::Listo("Taro".into())) }

    #[test]
    fn sin_minecraft_comprado_no_se_instala_ni_se_juega() {
        for instalada in [None, Some("2.2.0"), Some("2.3.0")] {
            for (t, texto) in [(None, "Entrar"), (Some(Titular::SinJuego(Pendiente("".into()))), "Comprar"), (Some(Titular::SinNombre(Pendiente("".into()))), "Elegir nombre")] {
                let mut e = aprobado(t, instalada);
                assert_eq!(e.principal().texto, texto);
                // Tampoco por ninguna otra parte de la ventana.
                for v in [Vista::Novedades, Vista::Ajustes, Vista::Cuenta] {
                    e.ver(v);
                    dibuja(&mut e, 1.0);
                    assert!(!e.zonas.iter().any(|z| matches!(z.accion, Accion::Hacer(_))), "{texto} {v:?}");
                }
            }
        }
        assert_eq!(estado(Some(Titular::SinJuego(Pendiente("".into()))), None).principal().accion, Some(Accion::Web(COMPRAR.into())));
    }

    #[test]
    fn mientras_mojang_no_aprueba_se_juega_con_el_oficial() {
        for (instalada, texto) in [(None, "Instalar"), (Some("2.2.0"), "Actualizar"), (Some("2.3.0"), "Jugar")] {
            let e = Estado { temporal: true, ..estado(None, instalada) };
            assert_eq!(e.principal().texto, texto);
        }
        // Si alguien entra con una cuenta sin el juego, se le sigue pidiendo comprarlo.
        assert_eq!(Estado { temporal: true, ..estado(Some(Titular::SinJuego(Pendiente("".into()))), Some("2.3.0")) }.principal().texto, "Comprar");
    }

    #[test]
    fn con_cuenta_ofrece_lo_que_toca() {
        for (instalada, texto) in [(None, "Instalar"), (Some("2.2.0"), "Actualizar"), (Some("2.3.0"), "Jugar")] { assert_eq!(estado(listo(), instalada).principal().texto, texto); }
    }

    fn dibuja(e: &mut Estado, escala: f32) -> (Vec<u32>, usize, usize) {
        let (w, h) = ((W * escala) as usize, (H * escala) as usize);
        let fw = (FONDO * escala).ceil() as usize;
        let mut fondo = vec![0; fw * h];
        crate::escena::pintar(&mut Lienzo::nuevo(&mut fondo, fw, h, escala), W, H, PIE);
        let mut px = vec![0; w * h];
        pintar(e, &mut px, w, h, &fondo, fw);
        (px, w, h)
    }

    /// AUTISTAS_CAPTURAS=/carpeta cargo test -p autistas-launcher capturas
    #[test]
    fn capturas() {
        let Ok(carpeta) = std::env::var("AUTISTAS_CAPTURAS") else { return };
        let escala: f32 = std::env::var("AUTISTAS_ESCALA").map_or(1.0, |s| s.parse().unwrap());
        let mut casos = vec![];
        let mut pon = |n: &'static str, e: Estado| casos.push((n, e));
        pon("1-entrar", aprobado(None, None));
        pon("11-oficial", Estado { temporal: true, ..estado(None, Some("2.3.0")) });
        pon("12-oficial-abierto", Estado { temporal: true, oficial_abierto: true, ..estado(None, Some("2.3.0")) });
        pon("13-oficial-ajustes", Estado { temporal: true, vista: Vista::Ajustes, ..estado(None, Some("2.3.0")) });
        let mut e = estado(None, None);
        (e.esperando, e.vista) = (Some(("HK7PQ2XM".into(), "https://www.microsoft.com/link".into())), Vista::Cuenta);
        pon("2-codigo", e);
        let mut e = estado(Some(Titular::SinJuego(Pendiente("".into()))), None);
        e.vista = Vista::Cuenta;
        pon("3-comprar", e);
        let mut e = estado(Some(Titular::SinNombre(Pendiente("".into()))), None);
        e.vista = Vista::Cuenta;
        pon("4-nombre", e);
        pon("5-instalar", estado(listo(), None));
        pon("6-actualizar", estado(listo(), Some("2.2.0")));
        let mut e = estado(listo(), Some("2.2.0"));
        e.ocupado = Some(Progreso { fase: "Descargando mods".into(), hecho: 143_000_000, total: 361_000_000, ..Default::default() });
        e.medida = Some(("Descargando mods".into(), Instant::now(), 0, 12.7e6));
        pon("7-descarga", e);
        let mut e = estado(listo(), Some("2.3.0"));
        e.resumen = Some((Resumen { version: "2.3.0".into(), nuevos: vec!["Quark-4.0-462.jar".into(), "Zeta-1.0-31.jar".into()], actualizados: vec!["create-1.20.1-6.0.8.jar".into()], respaldados: vec!["a".into()], ..Default::default() }, "Modpack actualizado"));
        pon("8-jugar", e);
        let mut e = estado(listo(), Some("2.3.0"));
        (e.vista, e.cara) = (Vista::Ajustes, Some(std::array::from_fn(|i| if i < 24 { 0x5a3a22 } else { 0xd9a780 })));
        pon("9-ajustes", e);
        let mut e = estado(listo(), Some("2.3.0"));
        e.error = Some((r"El instalador de Forge falló. El registro completo está en C:\Users\Taro\AppData\Roaming\AutistasLauncher\descargas\forge-instalador.txt".into(), Some(("Ver los registros", Accion::Carpeta("logs")))));
        (e.encima, e.foco) = (Some(Accion::Hacer(Tarea::Jugar)), Some(2));
        pon("10-error", e);
        for (n, mut e) in casos {
            let (px, w, h) = dibuja(&mut e, escala);
            let f = std::fs::File::create(format!("{carpeta}/{n}.png")).unwrap();
            let mut c = png::Encoder::new(f, w as u32, h as u32);
            c.set_color(png::ColorType::Rgb);
            c.write_header().unwrap().write_image_data(&px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect::<Vec<_>>()).unwrap();
        }
    }
}
