//! Actualización de la carpeta de juego: compara por hash, baja solo lo que cambió y conserva lo del jugador.
use crate::github::Publicacion;
use crate::opciones::fusionar;
use crate::paquete::{leer, texto_incluido, Origen, Paquete, Pieza};
use crate::red::{sha1_de, sha1_lector, Archivo, Hash, Red};
use crate::rutas::{escribir, guardar_json, leer_json, renombrar, volcar, Rutas};
use crate::{aviso, Avisar};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const OPCIONES: &str = "options.txt";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Registrado {
    pub sha1: String,
    pub tam: u64,
    /// Identifica al mod entre versiones, para contar «actualizado» y no «uno menos y uno más».
    #[serde(default)]
    pub mod_id: String,
}

/// Lo que el launcher instaló. Lo que no figura aquí es del jugador y no se toca.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Estado {
    pub version: String,
    pub etiqueta: String,
    pub huella: String,
    pub minecraft: String,
    pub forge: String,
    pub archivos: BTreeMap<String, Registrado>,
}

impl Estado {
    pub fn cargar(rutas: &Rutas) -> Option<Self> { leer_json(&rutas.estado()) }

    /// ¿Siguen en su sitio los mods del pack? Solo mira tamaños: se ejecuta en cada partida.
    pub fn intacto(&self, instancia: &Path) -> bool {
        self.archivos.iter().filter(|(r, _)| es_binario(r)).all(|(r, a)| fs::metadata(instancia.join(r)).is_ok_and(|m| m.len() == a.tam))
    }
}

/// Mods y resource packs son siempre los del pack; la configuración, en cambio, puede haberla cambiado el jugador.
fn es_binario(ruta: &str) -> bool { ruta.starts_with("mods/") || ruta.starts_with("resourcepacks/") }

fn mod_id(ruta: &str, p: &Pieza) -> String {
    if let Origen::Descarga { url, .. } = &p.origen {
        if let Some(id) = url.strip_prefix("https://cdn.modrinth.com/data/").and_then(|r| r.split('/').next()) { return id.into(); }
    }
    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_lowercase();
    nombre.split(|c: char| c.is_ascii_digit()).next().unwrap_or("").trim_end_matches(['-', '_', 'v', '.', ' ']).into()
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Resumen {
    pub version: String,
    pub nuevos: Vec<String>,
    pub actualizados: Vec<String>,
    pub quitados: Vec<String>,
    /// Archivos tuyos que se guardaron en `respaldos` porque el pack trae otros.
    pub respaldados: Vec<String>,
    pub descargado: u64,
}

#[derive(Debug, Default)]
struct Plan {
    escribir: Vec<String>,
    borrar: Vec<String>,
    /// Se apartan a `respaldos` antes de escribir o borrar.
    respaldar: Vec<String>,
    opciones: Option<String>,
}

fn sha1_archivo(ruta: &Path) -> Option<String> { sha1_lector(fs::File::open(ruta).ok()?).ok() }

fn planear(instancia: &Path, estado: &Estado, base_opciones: Option<&str>, paquete: &Paquete) -> Result<Plan> {
    let mut plan = Plan::default();
    for (ruta, pieza) in &paquete.piezas {
        let disco = sha1_archivo(&instancia.join(ruta));
        let antes = estado.archivos.get(ruta).map(|a| &a.sha1);
        if disco.as_ref() == Some(&pieza.sha1) { continue; }
        if ruta == OPCIONES && disco.is_some() {
            if let (Origen::Incluido(nuevo), Ok(usuario)) = (&pieza.origen, fs::read_to_string(instancia.join(ruta))) {
                let texto = fusionar(base_opciones, &texto_incluido(&mut paquete.abrir()?, nuevo)?, &usuario);
                if texto != usuario { plan.opciones = Some(texto); }
                continue;
            }
        }
        if disco.is_some() && disco.as_ref() != antes {
            // El jugador (o el mod) cambió este archivo. Si el pack no lo cambió, se queda como está.
            if !es_binario(ruta) && antes == Some(&pieza.sha1) { continue; }
            plan.respaldar.push(ruta.clone());
        }
        plan.escribir.push(ruta.clone());
    }
    for (ruta, a) in estado.archivos.iter().filter(|(r, _)| !paquete.piezas.contains_key(*r)) {
        match sha1_archivo(&instancia.join(ruta)) {
            Some(d) if d == a.sha1 => plan.borrar.push(ruta.clone()),
            Some(_) if es_binario(ruta) => plan.respaldar.push(ruta.clone()),
            _ => {}
        }
    }
    Ok(plan)
}

fn resumir(estado: &Estado, paquete: &Paquete, plan: &Plan) -> Resumen {
    let nombre = |r: &String| r.rsplit('/').next().unwrap_or(r).to_string();
    let entran: Vec<_> = paquete.piezas.iter().filter(|(r, p)| es_binario(r) && estado.archivos.get(*r).is_none_or(|a| a.sha1 != p.sha1)).collect();
    let mut salen: BTreeMap<_, _> = estado.archivos.iter().filter(|(r, _)| es_binario(r) && !paquete.piezas.contains_key(*r)).map(|(r, a)| (a.mod_id.clone(), nombre(r))).collect();
    let mut res = Resumen { version: paquete.version.clone(), respaldados: plan.respaldar.clone(), ..Default::default() };
    for (r, p) in entran {
        let cambio = estado.archivos.contains_key(r) || salen.remove(&mod_id(r, p)).is_some();
        if cambio { &mut res.actualizados } else { &mut res.nuevos }.push(nombre(r));
    }
    res.quitados = salen.into_values().collect();
    res
}

/// En Windows un mod abierto por el juego no se puede reemplazar: mejor saberlo antes de tocar nada.
fn comprobar_libres(instancia: &Path, plan: &Plan) -> Result<()> {
    for r in plan.escribir.iter().chain(&plan.borrar).chain(&plan.respaldar) {
        let ruta = instancia.join(r);
        if ruta.exists() { fs::OpenOptions::new().append(true).open(&ruta).with_context(|| format!("No se puede cambiar {r}. Cierra Minecraft y vuelve a intentarlo"))?; }
    }
    Ok(())
}

fn mover(de: &Path, a: &Path) -> Result<()> {
    if let Some(p) = a.parent() { fs::create_dir_all(p)?; }
    if renombrar(de, a).is_err() {
        fs::copy(de, a)?;
        fs::remove_file(de)?;
    }
    Ok(())
}

fn aplicar(instancia: &Path, respaldo: &Path, bajados: &Path, paquete: &Paquete, plan: &Plan) -> Result<()> {
    comprobar_libres(instancia, plan)?;
    for r in &plan.respaldar { mover(&instancia.join(r), &respaldo.join(r)).with_context(|| format!("No se pudo guardar una copia de {r}"))?; }
    for r in &plan.borrar { fs::remove_file(instancia.join(r)).with_context(|| format!("No se pudo borrar {r}"))?; }
    let mut zip = paquete.abrir()?;
    for r in &plan.escribir {
        let (pieza, destino) = (&paquete.piezas[r], instancia.join(r));
        match &pieza.origen {
            Origen::Incluido(n) => volcar(&destino, &mut zip.by_name(n)?)?,
            Origen::Descarga { .. } => mover(&bajados.join(&pieza.sha1), &destino).with_context(|| format!("No se pudo instalar {r}"))?,
        }
    }
    if let Some(t) = &plan.opciones { escribir(&instancia.join(OPCIONES), t.as_bytes())?; }
    Ok(())
}

/// Cada versión guarda su propio `.mrpack`: una actualización cancelada no reemplaza al de la versión instalada.
fn ruta_mrpack(rutas: &Rutas, huella: &str) -> PathBuf { rutas.descargas().join(format!("pack-{}.mrpack", &sha1_de(huella.as_bytes())[..12])) }

fn borrar_otros_mrpack(actual: &Path) {
    let otros = actual.parent().and_then(|p| fs::read_dir(p).ok()).into_iter().flatten().flatten().map(|e| e.path());
    for r in otros.filter(|r| r != actual && r.extension().is_some_and(|e| e == "mrpack")) { let _ = fs::remove_file(r); }
}

/// Deja la carpeta de juego igual que la release. Se puede cortar en cualquier momento y repetir.
pub async fn sincronizar(rutas: &Rutas, red: &Red, pub_: &Publicacion, avisar: &Avisar) -> Result<Resumen> {
    let mrpack = ruta_mrpack(rutas, &pub_.huella);
    if !pub_.hash().is_some_and(|h| h.coincide(&mrpack)) {
        let _ = fs::remove_file(&mrpack);
        red.bajar(vec![Archivo::nuevo(&pub_.url, mrpack.clone(), pub_.hash(), pub_.tam)], "Descargando la lista de cambios", 1, false, avisar).await?;
    }
    instalar(rutas, red, &pub_.etiqueta, &pub_.huella, avisar).await
}

/// Repone lo que falte de la versión instalada con el `.mrpack` guardado, sin consultar GitHub.
pub async fn reponer(rutas: &Rutas, red: &Red, estado: &Estado, avisar: &Avisar) -> Result<Resumen> {
    instalar(rutas, red, &estado.etiqueta, &estado.huella, avisar).await
}

async fn instalar(rutas: &Rutas, red: &Red, etiqueta: &str, huella: &str, avisar: &Avisar) -> Result<Resumen> {
    aviso(avisar, "Comparando archivos", "");
    let mrpack = ruta_mrpack(rutas, huella);
    let (instancia, estado) = (rutas.instancia(), Estado::cargar(rutas).unwrap_or_default());
    let (paquete, plan) = {
        let (mrpack, instancia, estado, base) = (mrpack.clone(), instancia.clone(), estado.clone(), fs::read_to_string(rutas.opciones_base()).ok());
        tokio::task::spawn_blocking(move || -> Result<_> {
            let p = leer(&mrpack)?;
            let plan = planear(&instancia, &estado, base.as_deref(), &p)?;
            Ok((p, plan))
        }).await??
    };
    // Los descargados esperan en una carpeta aparte: el juego no se toca hasta tenerlos todos.
    let bajados = rutas.descargas().join("mods");
    let lista: Vec<_> = plan.escribir.iter().filter_map(|r| {
        let p = &paquete.piezas[r];
        let Origen::Descarga { url, sha512 } = &p.origen else { return None };
        Some(Archivo::nuevo(url, bajados.join(&p.sha1), Some(Hash::Sha512(sha512.clone())), p.tam))
    }).collect();
    let mut resumen = resumir(&estado, &paquete, &plan);
    resumen.descargado = lista.iter().map(|a| a.tam).sum();
    red.bajar(lista, "Descargando mods", 8, true, avisar).await?;

    aviso(avisar, "Aplicando cambios", "");
    let nuevo = Estado {
        version: paquete.version.clone(), etiqueta: etiqueta.into(), huella: huella.into(), minecraft: paquete.minecraft.clone(), forge: paquete.forge.clone(),
        archivos: paquete.piezas.iter().map(|(r, p)| (r.clone(), Registrado { sha1: p.sha1.clone(), tam: p.tam, mod_id: if es_binario(r) { mod_id(r, p) } else { String::new() } })).collect(),
    };
    let rutas = rutas.clone();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let sello = humantime::format_rfc3339_seconds(std::time::SystemTime::now()).to_string().replace(':', "-");
        aplicar(&instancia, &rutas.respaldos().join(sello), &bajados, &paquete, &plan)?;
        if let Some(Pieza { origen: Origen::Incluido(n), .. }) = paquete.piezas.get(OPCIONES) { volcar(&rutas.opciones_base(), &mut paquete.abrir()?.by_name(n)?)?; }
        guardar_json(&rutas.estado(), &nuevo)?;
        let _ = fs::remove_dir_all(&bajados);
        borrar_otros_mrpack(&mrpack);
        Ok(())
    }).await??;
    Ok(resumen)
}

/// Mods que añadió el jugador por su cuenta.
pub fn mods_propios(rutas: &Rutas, estado: &Estado) -> Vec<String> {
    let del_pack: BTreeSet<_> = estado.archivos.keys().filter_map(|r| r.strip_prefix("mods/")).collect();
    let Ok(d) = fs::read_dir(rutas.instancia().join("mods")) else { return vec![] };
    let mut v: Vec<_> = d.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".jar") && !del_pack.contains(n.as_str())).collect();
    v.sort();
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;

    fn mrpack(ruta: &Path, version: &str, archivos: &[(&str, &str)]) {
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(fs::File::create(ruta).unwrap());
        let op = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", op).unwrap();
        write!(z, r#"{{"formatVersion":1,"versionId":"{version}","files":[],"dependencies":{{"minecraft":"1.20.1","forge":"47"}}}}"#).unwrap();
        for (r, t) in archivos {
            z.start_file(format!("overrides/{r}"), op).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    struct Banco { _t: tempfile::TempDir, rutas: Rutas }
    impl Banco {
        fn nuevo() -> Self {
            let t = tempfile::tempdir().unwrap();
            Self { rutas: Rutas { raiz: t.path().into() }, _t: t }
        }
        async fn instala(&self, version: &str, archivos: &[(&str, &str)]) -> Result<Resumen> {
            mrpack(&ruta_mrpack(&self.rutas, version), version, archivos);
            instalar(&self.rutas, &Red::nueva().unwrap(), version, version, &(std::sync::Arc::new(|_| {}) as Avisar)).await
        }
        fn lee(&self, r: &str) -> Option<String> { fs::read_to_string(self.rutas.instancia().join(r)).ok() }
        fn pon(&self, r: &str, t: &str) { escribir(&self.rutas.instancia().join(r), t.as_bytes()).unwrap() }
        fn respaldos(&self) -> Vec<String> {
            let mut v = vec![];
            for d in fs::read_dir(self.rutas.respaldos()).into_iter().flatten().flatten() {
                let mut pila = vec![d.path()];
                while let Some(p) = pila.pop() {
                    if p.is_dir() { pila.extend(fs::read_dir(&p).unwrap().flatten().map(|e| e.path())) } else { v.push(fs::read_to_string(p).unwrap()) }
                }
            }
            v
        }
    }

    #[tokio::test]
    async fn actualiza_sin_tocar_lo_del_jugador() {
        let b = Banco::nuevo();
        let r = b.instala("1", &[("mods/create-1.0.jar", "c1"), ("mods/viejo-1.jar", "v"), ("mods/igual-1.jar", "i"), ("config/a.toml", "a1"), ("config/b.toml", "b1"), ("config/c.toml", "c1"), ("options.txt", "fov:0\n")]).await.unwrap();
        assert_eq!(r.nuevos.len(), 3);
        b.pon("mods/mio.jar", "mio");
        b.pon("saves/mundo/level.dat", "mundo");
        b.pon("config/a.toml", "a del jugador");
        b.pon("config/b.toml", "b del jugador");
        b.pon("options.txt", "fov:0.7\n");

        let r = b.instala("2", &[("mods/create-1.1.jar", "c2"), ("mods/nuevo-1.jar", "n"), ("mods/igual-1.jar", "i"), ("config/a.toml", "a1"), ("config/b.toml", "b2"), ("config/c.toml", "c2"), ("options.txt", "fov:0\ngamma:1\n")]).await.unwrap();
        assert_eq!((r.nuevos, r.actualizados, r.quitados), (vec!["nuevo-1.jar".into()], vec!["create-1.1.jar".to_string()], vec!["viejo-1.jar".to_string()]));
        assert_eq!(b.lee("mods/create-1.0.jar"), None);
        assert_eq!(b.lee("mods/viejo-1.jar"), None);
        assert_eq!(b.lee("mods/create-1.1.jar").unwrap(), "c2");
        assert_eq!(b.lee("mods/mio.jar").unwrap(), "mio");
        assert_eq!(b.lee("saves/mundo/level.dat").unwrap(), "mundo");
        assert_eq!(b.lee("config/a.toml").unwrap(), "a del jugador", "el pack no lo cambió");
        assert_eq!(b.lee("config/b.toml").unwrap(), "b2", "el pack sí lo cambió");
        assert_eq!(b.lee("config/c.toml").unwrap(), "c2");
        assert_eq!(b.lee("options.txt").unwrap(), "fov:0.7\ngamma:1\n");
        assert_eq!(b.respaldos(), ["b del jugador"]);
        assert_eq!(mods_propios(&b.rutas, &Estado::cargar(&b.rutas).unwrap()), ["mio.jar"]);
    }

    #[tokio::test]
    async fn repone_un_mod_borrado_o_danado() {
        let b = Banco::nuevo();
        b.instala("1", &[("mods/a.jar", "aaaa"), ("mods/b.jar", "bbbb")]).await.unwrap();
        let e = Estado::cargar(&b.rutas).unwrap();
        assert!(e.intacto(&b.rutas.instancia()));
        fs::remove_file(b.rutas.instancia().join("mods/a.jar")).unwrap();
        b.pon("mods/b.jar", "roto");
        assert!(!e.intacto(&b.rutas.instancia()));
        reponer(&b.rutas, &Red::nueva().unwrap(), &e, &(std::sync::Arc::new(|_| {}) as Avisar)).await.unwrap();
        assert_eq!((b.lee("mods/a.jar").unwrap(), b.lee("mods/b.jar").unwrap()), ("aaaa".into(), "bbbb".into()));
    }

    #[tokio::test]
    async fn un_corte_a_medias_se_completa_al_repetir() {
        let b = Banco::nuevo();
        b.instala("1", &[("mods/a-1.jar", "a1"), ("config/x", "x1"), ("options.txt", "k:1\n")]).await.unwrap();
        let viejo = fs::read(b.rutas.estado()).unwrap();
        let v2 = [("mods/a-2.jar", "a2"), ("config/x", "x2"), ("options.txt", "k:2\n")];
        b.instala("2", &v2).await.unwrap();
        // Como si se hubiera apagado la PC justo antes de guardar el estado.
        fs::write(b.rutas.estado(), viejo).unwrap();
        b.pon("mods/a-1.jar", "a1");
        b.instala("2", &v2).await.unwrap();
        assert_eq!((b.lee("mods/a-1.jar"), b.lee("mods/a-2.jar").unwrap(), b.lee("config/x").unwrap(), b.lee("options.txt").unwrap()), (None, "a2".into(), "x2".into(), "k:2\n".into()));
        assert!(b.respaldos().is_empty());
    }
}
