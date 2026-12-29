//! Markdown sencillo de las notas de GitHub: títulos, listas, negrita, cursiva, código y enlaces.
use crate::lienzo::Letra;

#[derive(Clone, Debug, PartialEq)]
pub struct Tramo {
    pub texto: String,
    pub letra: Letra,
    pub cursiva: bool,
    pub codigo: bool,
    pub enlace: Option<String>,
}

impl Tramo {
    pub fn normal(t: impl Into<String>) -> Self { Self { texto: t.into(), letra: Letra::Normal, cursiva: false, codigo: false, enlace: None } }
    pub fn negrita(t: impl Into<String>) -> Self { Self { letra: Letra::Negrita, ..Self::normal(t) } }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bloque {
    Titulo(Vec<Tramo>),
    Parrafo(Vec<Tramo>),
    Punto(Vec<Tramo>),
}

/// Si `t` empieza por `abre`, separa lo que hay hasta `cierra` y lo que sigue.
fn entre<'a>(t: &'a str, abre: &str, cierra: &str) -> Option<(&'a str, &'a str)> {
    t.strip_prefix(abre)?.split_once(cierra).filter(|(d, _)| !d.is_empty() && !d.starts_with(' '))
}

fn en_linea(mut t: &str, base: &Tramo, sale: &mut Vec<Tramo>) {
    let mut suelto = String::new();
    while let Some(c) = t.chars().next() {
        let enlace = entre(t, "[", "](").and_then(|(n, r)| r.split_once(')').map(|(u, r)| (n, u, r))).filter(|(_, u, _)| u.starts_with("https://"));
        let (nuevos, resto) = if let Some((d, r)) = entre(t, "**", "**") {
            let mut v = vec![];
            en_linea(d, &Tramo { letra: Letra::Negrita, ..base.clone() }, &mut v);
            (v, r)
        } else if let Some((d, r)) = entre(t, "`", "`") {
            (vec![Tramo { codigo: true, ..Tramo::negrita(d) }], r)
        } else if let Some((d, r)) = entre(t, "*", "*") {
            let mut v = vec![];
            en_linea(d, &Tramo { cursiva: true, ..base.clone() }, &mut v);
            (v, r)
        } else if let Some((n, u, r)) = enlace {
            (vec![Tramo { texto: n.into(), enlace: Some(u.into()), ..base.clone() }], r)
        } else {
            suelto.push(c);
            t = &t[c.len_utf8()..];
            continue;
        };
        if !suelto.is_empty() { sale.push(Tramo { texto: std::mem::take(&mut suelto), ..base.clone() }); }
        sale.extend(nuevos);
        t = resto;
    }
    if !suelto.is_empty() { sale.push(Tramo { texto: suelto, ..base.clone() }); }
}

pub fn leer(texto: &str) -> Vec<Bloque> {
    texto.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| {
        let mut v = vec![];
        let titulo = l.trim_start_matches('#');
        if titulo.len() < l.len() && titulo.starts_with(' ') {
            en_linea(titulo.trim(), &Tramo { letra: Letra::Titulo, ..Tramo::normal("") }, &mut v);
            Bloque::Titulo(v)
        } else if let Some(p) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            en_linea(p, &Tramo::normal(""), &mut v);
            Bloque::Punto(v)
        } else {
            en_linea(l, &Tramo::normal(""), &mut v);
            Bloque::Parrafo(v)
        }
    }).collect()
}

/// `2026-12-29T18:34:27Z` → `29 de diciembre de 2026`.
pub fn fecha(iso: &str) -> String {
    const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
    let mut p = iso.get(..10).unwrap_or("").split('-').map(|n| n.parse::<usize>().unwrap_or(0));
    let (a, m, d) = (p.next().unwrap_or(0), p.next().unwrap_or(0), p.next().unwrap_or(0));
    MESES.get(m.wrapping_sub(1)).map_or(String::new(), |m| format!("{d} de {m} de {a}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn notas() {
        let b = leer("## Hola\n\n- **Mods:** usa `a*b` y *Blocking*.\nVer [aquí](https://x.y) o [no](javascript:1) 2 * 3");
        assert!(matches!(&b[0], Bloque::Titulo(t) if t[0].texto == "Hola"));
        let Bloque::Punto(p) = &b[1] else { panic!() };
        assert_eq!(p.iter().map(|t| t.texto.as_str()).collect::<Vec<_>>(), ["Mods:", " usa ", "a*b", " y ", "Blocking", "."]);
        assert!(p[0].letra == Letra::Negrita && p[2].codigo && p[4].cursiva);
        let Bloque::Parrafo(p) = &b[2] else { panic!() };
        assert_eq!((p[1].enlace.as_deref(), p[2].texto.as_str()), (Some("https://x.y"), " o [no](javascript:1) 2 * 3"));
    }

    #[test]
    fn fechas() {
        assert_eq!(fecha("2026-12-29T18:34:27Z"), "29 de diciembre de 2026");
        assert_eq!(fecha(""), "");
    }
}
