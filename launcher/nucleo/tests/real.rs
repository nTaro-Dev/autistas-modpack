//! Pruebas contra GitHub, Modrinth, Mojang y Forge de verdad (bajan más de 1 GB). Se piden a mano y en orden:
//! AUTISTAS_PRUEBA=/carpeta cargo test -p nucleo --test real -- --ignored --nocapture actualiza
//! AUTISTAS_PRUEBA=/carpeta cargo test -p nucleo --test real -- --ignored --nocapture arranca
//! La de `certificados` es rapida y no baja nada.
use nucleo::github::{self, Publicacion};
use nucleo::rutas::{escribir, Rutas};
use nucleo::sincronizar::{sincronizar, Estado};
use nucleo::{lanzar, minecraft, red::Red, Avisar, Progreso};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

fn rutas() -> Rutas { Rutas { raiz: std::env::var("AUTISTAS_PRUEBA").expect("falta AUTISTAS_PRUEBA").into() } }

fn avisar() -> Avisar {
    let ultimo = Mutex::new((String::new(), Instant::now()));
    Arc::new(move |p: Progreso| {
        let mut u = ultimo.lock().unwrap();
        if u.0 != p.fase || u.1.elapsed() > Duration::from_secs(5) {
            println!("  {} {} {}/{} MB", p.fase, p.detalle, p.hecho / 1_000_000, p.total / 1_000_000);
            *u = (p.fase, Instant::now());
        }
    })
}

#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn actualiza() {
    let (rutas, red, avisar) = (rutas(), Red::nueva().unwrap(), avisar());
    let n = github::buscar(&red, "0.0.0").await.unwrap();
    println!("última: {} ({} bytes)", n.pack.etiqueta, n.pack.tam);
    // Una versión anterior, sin huella: como si se hubiera instalado en su día.
    let vieja = Publicacion { etiqueta: "v2.2.0".into(), url: n.pack.url.replace(&n.pack.etiqueta, "v2.2.0"), huella: "vieja".into(), ..Default::default() };
    let t = Instant::now();
    let r = sincronizar(&rutas, &red, &vieja, &avisar).await.unwrap();
    println!("{}: {} mods, {} MB en {:?}", r.version, r.nuevos.len(), r.descargado / 1_000_000, t.elapsed());

    let juego = rutas.instancia();
    let opciones = std::fs::read_to_string(juego.join("options.txt")).unwrap().replace("fov:0.0", "fov:0.6");
    escribir(&juego.join("options.txt"), opciones.as_bytes()).unwrap();
    escribir(&juego.join("saves/Mi mundo/level.dat"), b"mundo").unwrap();
    escribir(&juego.join("mods/mi-mod.jar"), b"propio").unwrap();

    let t = Instant::now();
    let r = sincronizar(&rutas, &red, &n.pack, &avisar).await.unwrap();
    println!("{}: {} MB en {:?}\n  nuevos {:?}\n  actualizados {:?}\n  quitados {:?}\n  respaldados {:?}", r.version, r.descargado / 1_000_000, t.elapsed(), r.nuevos, r.actualizados, r.quitados, r.respaldados);
    let o = std::fs::read_to_string(juego.join("options.txt")).unwrap();
    assert!(o.contains("fov:0.6") && o.contains("key_quark.keybind.change_hotbar:key.keyboard.end"));
    assert_eq!(std::fs::read(juego.join("saves/Mi mundo/level.dat")).unwrap(), b"mundo");
    assert!(juego.join("mods/mi-mod.jar").exists());
    std::fs::remove_file(juego.join("mods/mi-mod.jar")).unwrap();
    std::fs::remove_dir_all(juego.join("saves")).unwrap();
    assert!(Estado::cargar(&rutas).unwrap().intacto(&juego));

    let otra = sincronizar(&rutas, &red, &n.pack, &avisar).await.unwrap();
    assert!(otra.nuevos.is_empty() && otra.actualizados.is_empty() && otra.descargado == 0, "repetir no hace nada");
}

/// Cada servidor se reconoce sin los certificados de la PC: Windows no trae todas las raices hasta que un programa suyo las pide.
#[tokio::test]
#[ignore]
async fn certificados() {
    let c = reqwest::Client::builder().tls_built_in_native_certs(false).connect_timeout(Duration::from_secs(15)).build().unwrap();
    let mut fallos = vec![];
    for s in ["cdn.modrinth.com", "api.github.com", "github.com", "raw.githubusercontent.com", "release-assets.githubusercontent.com", "piston-meta.mojang.com", "piston-data.mojang.com", "libraries.minecraft.net",
        "resources.download.minecraft.net", "maven.minecraftforge.net", "login.microsoftonline.com", "user.auth.xboxlive.com", "xsts.auth.xboxlive.com", "api.minecraftservices.com"] {
        match c.head(format!("https://{s}/")).send().await {
            Ok(r) => println!("{s}: {}", r.status()),
            Err(e) => fallos.push(format!("{s}: {e:?}")),
        }
    }
    assert!(fallos.is_empty(), "{fallos:#?}");
}

/// Abre el juego (necesita pantalla o Xvfb), espera a que Forge termine de cargar y lo cierra.
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn arranca() {
    let (rutas, red, avisar) = (rutas(), Red::nueva().unwrap(), avisar());
    let e = Estado::cargar(&rutas).expect("ejecuta antes la prueba «actualiza»");
    let t = Instant::now();
    let inst = minecraft::preparar(&rutas, &red, &e.minecraft, &e.forge, false, false, &avisar).await.unwrap();
    println!("{} listo en {:?}", inst.id, t.elapsed());
    let t = Instant::now();
    minecraft::preparar(&rutas, &red, &e.minecraft, &e.forge, false, false, &avisar).await.unwrap();
    println!("comprobarlo otra vez: {:?}", t.elapsed());

    let sesion = lanzar::Sesion { nombre: "Prueba".into(), uuid: "0".repeat(32), token: "0".into() };
    let inicio = SystemTime::now();
    let mut juego = lanzar::arrancar(&rutas, &inst, 4096, &sesion).unwrap();
    let registro = rutas.instancia().join("logs/latest.log");
    let limite = Instant::now() + Duration::from_secs(std::env::var("AUTISTAS_ESPERA").map_or(600, |s| s.parse().unwrap()));
    let listo = loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        if let Some(c) = juego.try_wait().unwrap() { panic!("se cerró con {c}: {:?}", lanzar::informe(&rutas, inicio)); }
        let r = String::from_utf8_lossy(&std::fs::read(&registro).unwrap_or_default()).into_owned();
        // Lo último que escribe Minecraft antes del menú.
        if r.contains("Created: ") && r.contains("minecraft:textures/atlas/mob_effects.png-atlas") { break true; }
        if Instant::now() > limite { break false; }
    };
    println!("menú: {listo} en {:?}", inicio.elapsed().unwrap());
    if let Ok(s) = std::env::var("AUTISTAS_MIRAR") { tokio::time::sleep(Duration::from_secs(s.parse().unwrap())).await; }
    juego.kill().await.unwrap();
    assert!(listo);
}
