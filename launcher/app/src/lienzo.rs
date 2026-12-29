//! Dibujo por software sobre la memoria de la ventana. Todo se mide en píxeles lógicos y se escala al pintar.
use ab_glyph::{Font, FontRef, OutlineCurve, Point};
use ab_glyph_rasterizer::{point, Rasterizer};
use std::sync::OnceLock;

pub const TINTA: u32 = 0x0b0b0e;
pub const PAPEL: u32 = 0xf2efe6;
pub const ROJO: u32 = 0xc3122f;
pub const GRIS: u32 = 0x5d5a55;
/// El corte rojo del menú del juego: 14,8° de inclinación.
pub const INCLINADO: f32 = 0.2642;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Letra {
    Titulo,
    Normal,
    Negrita,
}

fn fuente(l: Letra) -> &'static FontRef<'static> {
    static F: OnceLock<[FontRef<'static>; 3]> = OnceLock::new();
    let f = F.get_or_init(|| {
        [&include_bytes!("../recursos/titulo.ttf")[..], include_bytes!("../recursos/normal.ttf"), include_bytes!("../recursos/negrita.ttf")].map(|b| FontRef::try_from_slice(b).expect("fuente incluida"))
    });
    &f[l as usize]
}

fn por_em(l: Letra) -> f32 { fuente(l).units_per_em().unwrap_or(1000.0) }

pub fn ancho_texto(l: Letra, tam: f32, t: &str) -> f32 {
    let f = fuente(l);
    t.chars().map(|c| f.h_advance_unscaled(f.glyph_id(c))).sum::<f32>() * tam / por_em(l)
}

/// Línea base de un texto centrado en un renglón que empieza en `y` y mide `alto`.
pub fn linea_base(l: Letra, tam: f32, y: f32, alto: f32) -> f32 {
    let (f, k) = (fuente(l), tam / por_em(l));
    let (sube, baja) = (f.ascent_unscaled() * k, -f.descent_unscaled() * k);
    y + (alto - sube - baja) / 2.0 + sube
}

pub struct Lienzo<'a> {
    pub px: &'a mut [u32],
    pub ancho: usize,
    pub alto: usize,
    pub escala: f32,
    /// Zona visible en píxeles reales: x0, y0, x1, y1.
    pub recorte: [i32; 4],
    raster: Rasterizer,
}

fn mezclar(d: &mut u32, color: u32, alfa: f32) {
    let a = (alfa.clamp(0.0, 1.0) * 256.0) as u32;
    if a == 0 { return; }
    let canal = |s: u32| ((((*d >> s) & 255) * (256 - a) + ((color >> s) & 255) * a) >> 8) << s;
    *d = canal(16) | canal(8) | canal(0);
}

impl<'a> Lienzo<'a> {
    pub fn nuevo(px: &'a mut [u32], ancho: usize, alto: usize, escala: f32) -> Self {
        Self { px, ancho, alto, escala, recorte: [0, 0, ancho as i32, alto as i32], raster: Rasterizer::new(0, 0) }
    }

    pub fn recortar(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let e = self.escala;
        self.recorte = [((x0 * e) as i32).max(0), ((y0 * e) as i32).max(0), ((x1 * e).ceil() as i32).min(self.ancho as i32), ((y1 * e).ceil() as i32).min(self.alto as i32)];
    }
    pub fn sin_recorte(&mut self) { self.recorte = [0, 0, self.ancho as i32, self.alto as i32]; }

    pub fn poner(&mut self, x: i32, y: i32, color: u32, alfa: f32) {
        let r = self.recorte;
        if x >= r[0] && x < r[2] && y >= r[1] && y < r[3] { mezclar(&mut self.px[y as usize * self.ancho + x as usize], color, alfa); }
    }

    /// Banda horizontal de `y0` a `y1` con los lados inclinados. `x0` y `x1` se miden a la altura `base`.
    pub fn banda(&mut self, x: [f32; 2], y: [f32; 2], base: f32, inclinado: f32, color: u32) {
        let (e, r) = (self.escala, self.recorte);
        for py in ((y[0] * e).round() as i32).max(r[1])..((y[1] * e).round() as i32).min(r[3]) {
            let corre = (base * e - py as f32 - 0.5) * inclinado;
            let (a, b) = ((x[0] * e + corre).max(r[0] as f32), (x[1] * e + corre).min(r[2] as f32));
            for px in a.floor() as i32..b.ceil() as i32 {
                let c = b.min(px as f32 + 1.0) - a.max(px as f32);
                self.poner(px, py, color, c);
            }
        }
    }
    pub fn caja(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: u32) { self.banda([x0, x1], [y0, y1], y1, 0.0, color); }
    pub fn marco(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, g: f32, color: u32) {
        self.caja(x0, y0, x1, y0 + g, color);
        self.caja(x0, y1 - g, x1, y1, color);
        self.caja(x0, y0 + g, x0 + g, y1 - g, color);
        self.caja(x1 - g, y0 + g, x1, y1 - g, color);
    }

    /// Círculo; con `dentro` solo se pinta la parte que cae en otro círculo.
    pub fn circulo(&mut self, x: f32, y: f32, radio: f32, color: u32, dentro: Option<(f32, f32, f32)>) {
        let e = self.escala;
        let (cx, cy, cr) = (x * e, y * e, radio * e);
        for py in (cy - cr - 1.0).floor() as i32..=(cy + cr + 1.0) as i32 {
            for px in (cx - cr - 1.0).floor() as i32..=(cx + cr + 1.0) as i32 {
                let cubre = |x: f32, y: f32, r: f32| (r + 0.5 - (px as f32 + 0.5 - x).hypot(py as f32 + 0.5 - y)).clamp(0.0, 1.0);
                let mut c = cubre(cx, cy, cr);
                if let (true, Some((x, y, r))) = (c > 0.0, dentro) { c *= cubre(x * e, y * e, r * e); }
                if c > 0.0 { self.poner(px, py, color, c); }
            }
        }
    }

    /// Polígono sin agujeros (líneas de velocidad, iconos).
    pub fn poligono(&mut self, puntos: &[(f32, f32)], color: u32, alfa: f32) {
        // Se corta contra el lienzo para no reservar memoria fuera de él.
        let (e, w, h) = (self.escala, self.ancho as f32, self.alto as f32);
        let mut p: Vec<(f32, f32)> = puntos.iter().map(|(x, y)| (x * e, y * e)).collect();
        for lado in 0..4 {
            let d = |q: (f32, f32)| match lado { 0 => q.0, 1 => w - q.0, 2 => q.1, _ => h - q.1 };
            let mut s = vec![];
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let (da, db) = (d(a), d(b));
                if da >= 0.0 { s.push(a); }
                if (da >= 0.0) != (db >= 0.0) { let t = da / (da - db); s.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)); }
            }
            p = s;
            if p.is_empty() { return; }
        }
        let (mut a, mut b) = (p[0], p[0]);
        for q in &p { a = (a.0.min(q.0), a.1.min(q.1)); b = (b.0.max(q.0), b.1.max(q.1)); }
        let (x0, y0) = (a.0.floor(), a.1.floor());
        self.raster.reset((b.0.ceil() - x0) as usize + 1, (b.1.ceil() - y0) as usize + 1);
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            self.raster.draw_line(point(a.0 - x0, a.1 - y0), point(b.0 - x0, b.1 - y0));
        }
        self.volcar(x0 as i32, y0 as i32, color, alfa);
    }

    fn volcar(&mut self, x0: i32, y0: i32, color: u32, alfa: f32) {
        let (r, ancho, px) = (self.recorte, self.ancho, &mut *self.px);
        self.raster.for_each_pixel_2d(|x, y, c| {
            let (x, y) = (x as i32 + x0, y as i32 + y0);
            if c > 0.003 && x >= r[0] && x < r[2] && y >= r[1] && y < r[3] { mezclar(&mut px[y as usize * ancho + x as usize], color, c * alfa); }
        });
    }

    /// Texto en una línea. Devuelve el ancho.
    pub fn texto(&mut self, l: Letra, tam: f32, x: f32, base: f32, inclinado: f32, color: u32, t: &str) -> f32 {
        let (f, e) = (fuente(l), self.escala);
        let (k, mut ox, oy) = (tam * e / por_em(l), x * e, base * e);
        let visible = oy - tam * e * 1.3 < self.recorte[3] as f32 && oy + tam * e * 0.5 > self.recorte[1] as f32;
        for c in t.chars() {
            let id = f.glyph_id(c);
            // El glifo 0 es el cuadrado de «no existe»: mejor nada.
            if let (true, Some(o)) = (visible && id.0 != 0, f.outline(id)) {
                let pon = |p: &Point| point(ox + (p.x + p.y * inclinado) * k, oy - p.y * k);
                let curvas: Vec<_> = o.curves.iter().map(|c| match c {
                    OutlineCurve::Line(p, q) => OutlineCurve::Line(pon(p), pon(q)),
                    OutlineCurve::Quad(p, q, r) => OutlineCurve::Quad(pon(p), pon(q), pon(r)),
                    OutlineCurve::Cubic(p, q, r, s) => OutlineCurve::Cubic(pon(p), pon(q), pon(r), pon(s)),
                }).collect();
                let (mut a, mut b) = (point(f32::MAX, f32::MAX), point(f32::MIN, f32::MIN));
                let mut mide = |v: &[Point]| for q in v { a = point(a.x.min(q.x), a.y.min(q.y)); b = point(b.x.max(q.x), b.y.max(q.y)); };
                for c in &curvas {
                    match c {
                        OutlineCurve::Line(p, q) => mide(&[*p, *q]),
                        OutlineCurve::Quad(p, q, r) => mide(&[*p, *q, *r]),
                        OutlineCurve::Cubic(p, q, r, s) => mide(&[*p, *q, *r, *s]),
                    }
                }
                let o = point(a.x.floor(), a.y.floor());
                self.raster.reset((b.x.ceil() - o.x) as usize + 1, (b.y.ceil() - o.y) as usize + 1);
                for c in curvas {
                    match c {
                        OutlineCurve::Line(p, q) => self.raster.draw_line(p - o, q - o),
                        OutlineCurve::Quad(p, q, r) => self.raster.draw_quad(p - o, q - o, r - o),
                        OutlineCurve::Cubic(p, q, r, s) => self.raster.draw_cubic(p - o, q - o, r - o, s - o),
                    }
                }
                self.volcar(o.x as i32, o.y as i32, color, 1.0);
            }
            ox += f.h_advance_unscaled(id) * k;
        }
        ox / e - x
    }

    /// Imagen RGBA reducida al ancho pedido, promediando los píxeles que caen en cada punto.
    pub fn imagen(&mut self, datos: &[u8], w: usize, h: usize, x: f32, y: f32, ancho: f32) {
        let e = self.escala;
        let (dw, dh) = ((ancho * e) as usize, (ancho * e * h as f32 / w as f32) as usize);
        for j in 0..dh {
            for i in 0..dw {
                let (x0, x1, y0, y1) = (i * w / dw, ((i + 1) * w).div_ceil(dw), j * h / dh, ((j + 1) * h).div_ceil(dh));
                let (mut s, mut a, mut n) = ([0u32; 3], 0u32, 0u32);
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let p = &datos[(sy * w + sx) * 4..][..4];
                        for c in 0..3 { s[c] += p[c] as u32 * p[3] as u32; }
                        a += p[3] as u32;
                        n += 1;
                    }
                }
                if a > 0 {
                    let [r, g, b] = s.map(|c| c / a);
                    self.poner((x * e) as i32 + i as i32, (y * e) as i32 + j as i32, (r << 16) | (g << 8) | b, a as f32 / (n * 255) as f32);
                }
            }
        }
    }
}
