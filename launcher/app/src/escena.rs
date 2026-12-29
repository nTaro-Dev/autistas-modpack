//! Fondo manga del menú del juego: luna, montañas, trama de puntos y líneas de velocidad. Se pinta una vez y se guarda.
use crate::lienzo::{Lienzo, PAPEL, TINTA};

/// Trama de puntos: `nivel` (0 a 1) es la cantidad de tinta en cada sitio.
fn trama(l: &mut Lienzo, caja: [f32; 4], paso: f32, color: u32, dentro: Option<(f32, f32, f32)>, nivel: impl Fn(f32, f32) -> f32) {
    let (mut y, mut fila) = (caja[1], 0);
    while y < caja[3] {
        let mut x = caja[0] + (fila % 2) as f32 * paso / 2.0;
        while x < caja[2] {
            let r = nivel(x, y).clamp(0.0, 1.0).sqrt() * paso * 0.52;
            if r > 0.25 { l.circulo(x, y, r, color, dentro); }
            x += paso;
        }
        y += paso / 2.0;
        fila += 1;
    }
}

/// Perfil de montañas: rellena por debajo de la línea y la repasa por encima.
fn montes(l: &mut Lienzo, w: f32, h: f32, puntos: &[(f32, f32)], relleno: u32, linea: u32) {
    let e = l.escala;
    for px in 0..l.ancho as i32 {
        let x = (px as f32 + 0.5) / e / w;
        let Some(t) = puntos.windows(2).find(|t| x < t[1].0) else { break };
        let (a, b) = (t[0], t[1]);
        let y = (a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)) * h * e;
        for py in y as i32..l.alto as i32 { l.poner(px, py, relleno, 1.0); }
        let grueso = 0.8 * e * (1.0 + ((b.1 - a.1) * h / ((b.0 - a.0) * w)).powi(2)).sqrt();
        for py in (y - grueso).floor() as i32..(y + grueso).ceil() as i32 { l.poner(px, py, linea, (y + grueso).min(py as f32 + 1.0) - (y - grueso).max(py as f32)); }
    }
}

pub fn pintar(l: &mut Lienzo, w: f32, h: f32, pie: f32) {
    let mut semilla = 7u32;
    let mut azar = || {
        semilla = semilla.wrapping_mul(1664525).wrapping_add(1013904223);
        semilla as f32 / u32::MAX as f32
    };
    let derecha = l.ancho as f32 / l.escala;
    l.caja(0.0, 0.0, derecha, h, TINTA);
    let (lx, ly, lr) = (pie * 0.78 + h * 0.06, h * 0.445, h * 0.215);
    for i in 0..90 {
        let (a, g) = ((i as f32 + azar()) / 90.0 * std::f32::consts::TAU, 0.002 + azar() * 0.007);
        let (d, alfa) = (lr * (1.25 + azar() * 0.9), 0.05 + azar() * 0.13);
        let p = |ang: f32, r: f32| (lx + ang.cos() * r, ly + ang.sin() * r);
        l.poligono(&[p(a, d), p(a - g, w), p(a + g, w)], PAPEL, alfa);
    }
    trama(l, [0.0, 0.0, derecha, h], 7.0, 0x26262e, None, |x, y| 0.62 - (x - lx).hypot(y - ly) / (h * 1.1));

    l.circulo(lx, ly, lr, PAPEL, None);
    trama(l, [lx - lr, ly - lr, lx + lr, ly + lr], 6.0, 0x8d8a83, Some((lx, ly, lr)), |x, y| ((x - lx) * 0.8 + (y - ly) * 0.62) / lr * 0.95 - 0.05);
    for (dx, dy, t) in [(-0.42, -0.4, 0.17), (0.36, -0.5, 0.1), (0.5, 0.2, 0.2), (-0.2, 0.12, 0.11)] {
        let (x, y, r) = (lx + dx * lr, ly + dy * lr, t * lr);
        l.circulo(x, y, r, 0xc4c1b7, None);
        trama(l, [x - r, y - r, x + r, y + r], 4.5, 0x6f6c66, Some((x, y, r)), |px, py| 0.3 + (px - x + py - y) / r * 0.18);
    }
    montes(l, w, h, &[(0.0, 0.6), (0.03, 0.64), (0.09, 0.5), (0.13, 0.62), (0.19, 0.55), (0.24, 0.66), (0.29, 0.49), (0.355, 0.63), (0.41, 0.52), (0.47, 0.65), (0.6, 0.5)], 0x2b2b34, 0xd8d4ca);
    montes(l, w, h, &[(0.0, 0.7), (0.05, 0.73), (0.12, 0.64), (0.17, 0.74), (0.22, 0.65), (0.3, 0.75), (0.36, 0.63), (0.44, 0.74), (0.6, 0.65)], 0x17171c, 0x8a877f);

    // El logo se descomprime solo aquí: después no queda en memoria.
    if let Some((datos, iw, ih)) = crate::imagen::png(include_bytes!("../recursos/logo.png")) { l.imagen(&datos, iw, ih, 28.0, 44.0, 440.0); }
}
