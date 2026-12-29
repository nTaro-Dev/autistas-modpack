//! Fusión de `options.txt`: aplica lo que cambió el pack sin pisar lo que cambió el jugador.
use std::collections::HashMap;

fn lineas(texto: &str) -> Vec<(&str, &str)> { texto.lines().filter_map(|l| l.split_once(':')).collect() }

/// `resourcePacks` es una lista: añade los que trae la versión nueva, quita los que retiró y respeta los del jugador y su orden.
fn fusionar_lista(base: &str, nuevo: &str, usuario: &str) -> Option<String> {
    let lee = |t: &str| serde_json::from_str::<Vec<String>>(t).ok();
    let (base, nuevo, mut usuario) = (lee(base).unwrap_or_default(), lee(nuevo)?, lee(usuario)?);
    usuario.retain(|p| nuevo.contains(p) || !base.contains(p));
    for (i, p) in nuevo.iter().enumerate() {
        if usuario.contains(p) || base.contains(p) { continue; }
        // Justo después del que lo precede en el pack: el orden es la prioridad.
        let lugar = nuevo[..i].iter().rev().find_map(|a| usuario.iter().position(|u| u == a)).map_or(usuario.len(), |x| x + 1);
        usuario.insert(lugar, p.clone());
    }
    serde_json::to_string(&usuario).ok()
}

/// `base` es el `options.txt` del pack instalado antes. Sin él no se sabe qué tocó el jugador: gana lo suyo y solo se añade lo que falte.
pub fn fusionar(base: Option<&str>, nuevo: &str, usuario: &str) -> String {
    let b: Option<HashMap<_, _>> = base.map(|t| lineas(t).into_iter().collect());
    let n = lineas(nuevo);
    let mapa: HashMap<_, _> = n.iter().copied().collect();
    let mut salida = vec![];
    let mut puestas = std::collections::HashSet::new();
    for (k, vu) in lineas(usuario) {
        if !puestas.insert(k) { continue; }
        let vb = b.as_ref().and_then(|b| b.get(k).copied());
        let valor = match mapa.get(k).copied() {
            Some(vn) if k == "resourcePacks" || k == "incompatibleResourcePacks" => fusionar_lista(vb.unwrap_or("[]"), vn, vu).unwrap_or_else(|| vu.into()),
            // El pack cambió o estrenó la opción y el jugador no la había tocado.
            Some(vn) if k != "version" && b.is_some() && vb != Some(vn) && (vb.is_none() || vb == Some(vu)) => vn.into(),
            _ => vu.to_string(),
        };
        salida.push(format!("{k}:{valor}"));
    }
    salida.extend(n.iter().filter(|(k, _)| !puestas.contains(k)).map(|(k, v)| format!("{k}:{v}")));
    salida.join("\n") + "\n"
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn respeta_al_jugador_y_aplica_lo_nuevo() {
        let base = "version:3465\nfov:0.0\nkey_a:key.keyboard.a\nkey_b:key.keyboard.b\n";
        let nuevo = "version:3465\nfov:0.0\nkey_a:key.keyboard.x\nkey_b:key.keyboard.y\nkey_quark.hotbar:key.keyboard.end\n";
        let usuario = "version:3465\nfov:0.5\nkey_a:key.keyboard.a\nkey_b:key.keyboard.z\nkey_quark.hotbar:key.keyboard.unknown\nmia:1\n";
        assert_eq!(fusionar(Some(base), nuevo, usuario), "version:3465\nfov:0.5\nkey_a:key.keyboard.x\nkey_b:key.keyboard.z\nkey_quark.hotbar:key.keyboard.end\nmia:1\n");
    }

    #[test]
    fn repetirla_no_cambia_nada() {
        let (b, n, u) = ("a:1\nb:1\n", "a:2\nb:2\nc:3\n", "a:1\nb:9\n");
        let una = fusionar(Some(b), n, u);
        assert_eq!(fusionar(Some(b), n, &una), una);
    }

    #[test]
    fn sin_base_gana_el_jugador() {
        assert_eq!(fusionar(None, "a:2\nb:2\n", "a:1\n"), "a:1\nb:2\n");
    }

    #[test]
    fn lista_de_resource_packs() {
        let base = r#"resourcePacks:["vanilla", "file/a.zip", "file/viejo.zip", "file/manga.zip"]"#;
        let nuevo = r#"resourcePacks:["vanilla", "file/a.zip", "file/nuevo.zip", "file/manga.zip"]"#;
        let usuario = r#"resourcePacks:["vanilla","mio","file/a.zip","file/viejo.zip","file/manga.zip"]"#;
        assert_eq!(fusionar(Some(base), nuevo, usuario), "resourcePacks:[\"vanilla\",\"mio\",\"file/a.zip\",\"file/nuevo.zip\",\"file/manga.zip\"]\n");
        // Si el jugador quitó uno del pack, no vuelve a aparecer.
        let sin = r#"resourcePacks:["vanilla","file/a.zip"]"#;
        assert_eq!(fusionar(Some(base), base, sin), "resourcePacks:[\"vanilla\",\"file/a.zip\"]\n");
    }
}
