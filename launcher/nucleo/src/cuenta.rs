//! Inicio de sesión con Microsoft (código de dispositivo → Xbox Live → XSTS → Minecraft) y comprobación de que la cuenta tiene el juego.
//! Hace falta el identificador de una aplicación de Azure aprobada por Mojang (ver README).
use crate::lanzar::Sesion;
use crate::red::{sin_conexion, Red};
use crate::rutas::{escribir, Rutas};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::time::{Duration, Instant};

const PERMISOS: &str = "XboxLive.signin offline_access";

/// ¿Aprobó ya Mojang la aplicación? Mientras no, quien no haya iniciado sesión juega a través del launcher oficial, que comprueba la compra por su cuenta.
/// Al ponerlo en `true`, iniciar sesión vuelve a ser obligatorio y el modo temporal desaparece.
pub const APROBADA: bool = false;

/// Identificador público de la aplicación de Azure. No es un secreto.
pub fn id_aplicacion() -> Option<&'static str> { Some(include_str!("../../aplicacion-azure.txt").trim()).filter(|s| !s.is_empty()) }

/// Direcciones de los servicios, para poder probar contra un servidor local.
#[derive(Clone)]
pub struct Servicios {
    pub microsoft: String,
    pub xbox: String,
    pub xsts: String,
    pub minecraft: String,
}

impl Default for Servicios {
    fn default() -> Self {
        Self {
            microsoft: "https://login.microsoftonline.com/consumers/oauth2/v2.0".into(),
            xbox: "https://user.auth.xboxlive.com".into(),
            xsts: "https://xsts.auth.xboxlive.com".into(),
            minecraft: "https://api.minecraftservices.com".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Codigo {
    pub user_code: String,
    pub verification_uri: String,
    device_code: String,
    expires_in: u64,
    interval: u64,
}

impl Codigo {
    /// Página donde se escribe el código. La de Microsoft admite traerlo ya puesto.
    pub fn enlace(&self) -> String {
        if self.verification_uri.ends_with("microsoft.com/link") { format!("{}?otc={}", self.verification_uri, self.user_code) } else { self.verification_uri.clone() }
    }
}

/// Cuenta que aún no puede jugar. Solo vive en memoria, para volver a comprobarla sin repetir el inicio de sesión.
#[derive(Clone)]
pub struct Pendiente(pub String);

pub enum Acceso {
    Listo(Cuenta, Sesion),
    /// No tiene Minecraft: Java Edition.
    SinJuego(Pendiente),
    /// Tiene el juego, pero todavía no eligió nombre de jugador.
    SinNombre(Pendiente),
}

/// Se guarda cifrada. El nombre y el uuid solo se escriben después de comprobar que la cuenta tiene el juego.
#[derive(Clone, Serialize, Deserialize)]
pub struct Cuenta {
    pub nombre: String,
    pub uuid: String,
    pub piel: Option<String>,
    renovar: String,
}

#[derive(Deserialize)]
struct Fichas {
    access_token: String,
    refresh_token: String,
}

/// La cuenta ya no sirve y hay que volver a entrar.
#[derive(Debug)]
pub struct Caducada;
impl std::fmt::Display for Caducada {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("La sesión caducó. Vuelve a iniciar sesión") }
}
impl std::error::Error for Caducada {}

async fn enviar(r: reqwest::RequestBuilder) -> Result<(u16, Value)> {
    let r = r.header("Accept", "application/json").send().await.context("No se pudo conectar con el servicio de cuentas")?;
    let estado = r.status().as_u16();
    if estado >= 500 { bail!("El servicio de cuentas no está disponible ahora ({estado})"); }
    Ok((estado, r.json().await.unwrap_or(Value::Null)))
}

pub struct Entrada<'a> {
    pub red: &'a Red,
    pub servicios: Servicios,
    pub cliente: String,
}

impl Entrada<'_> {
    async fn formulario(&self, ruta: &str, campos: &[(&str, &str)]) -> Result<(u16, Value)> {
        enviar(self.red.cliente().post(format!("{}/{ruta}", self.servicios.microsoft)).form(campos)).await
    }

    /// Primer paso: el código que el jugador escribe en microsoft.com/link.
    pub async fn pedir_codigo(&self) -> Result<Codigo> {
        let (estado, v) = self.formulario("devicecode", &[("client_id", &self.cliente), ("scope", PERMISOS)]).await?;
        if estado != 200 { bail!("Microsoft rechazó la aplicación del launcher: {}", v["error_description"].as_str().and_then(|d| d.split(" Trace ID").next()).unwrap_or("sin detalles")); }
        Ok(serde_json::from_value(v)?)
    }

    /// Segundo paso: espera a que el jugador acepte en el navegador.
    pub async fn esperar(&self, c: &Codigo) -> Result<Acceso> {
        let (limite, mut pausa) = (Instant::now() + Duration::from_secs(c.expires_in), Duration::from_secs(c.interval));
        while Instant::now() < limite {
            tokio::time::sleep(pausa).await;
            let campos = [("grant_type", "urn:ietf:params:oauth:grant-type:device_code"), ("client_id", &self.cliente), ("device_code", &c.device_code)];
            let (estado, v) = self.formulario("token", &campos).await?;
            if estado == 200 { return self.minecraft(serde_json::from_value(v)?).await; }
            match v["error"].as_str().unwrap_or("") {
                "authorization_pending" => {}
                "slow_down" => pausa += Duration::from_secs(5),
                "authorization_declined" | "access_denied" => bail!("Cancelaste el inicio de sesión"),
                "expired_token" => break,
                otro => bail!("Microsoft no aceptó el inicio de sesión: {otro}"),
            }
        }
        bail!("El código caducó. Vuelve a iniciar sesión")
    }

    /// Repite la comprobación con una cuenta que ya inició sesión.
    pub async fn renovar(&self, p: &Pendiente) -> Result<Acceso> {
        let (estado, v) = self.formulario("token", &[("grant_type", "refresh_token"), ("client_id", &self.cliente), ("refresh_token", &p.0), ("scope", PERMISOS)]).await?;
        if estado != 200 { return Err(Caducada.into()); }
        self.minecraft(serde_json::from_value(v)?).await
    }

    async fn minecraft(&self, f: Fichas) -> Result<Acceso> {
        let (http, s) = (self.red.cliente(), &self.servicios);
        let (estado, xbox) = enviar(http.post(format!("{}/user/authenticate", s.xbox)).json(&json!({
            "Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={}", f.access_token)},
            "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT"
        }))).await?;
        let Some(ficha) = xbox["Token"].as_str() else { bail!("Xbox Live no aceptó la cuenta ({estado})") };
        let (estado, xsts) = enviar(http.post(format!("{}/xsts/authorize", s.xsts)).json(&json!({
            "Properties": {"SandboxId": "RETAIL", "UserTokens": [ficha]}, "RelyingParty": "rp://api.minecraftservices.com/", "TokenType": "JWT"
        }))).await?;
        let (Some(ficha), Some(uhs)) = (xsts["Token"].as_str(), xsts["DisplayClaims"]["xui"][0]["uhs"].as_str()) else {
            bail!(match xsts["XErr"].as_u64() {
                Some(2148916233) => "Esta cuenta de Microsoft no tiene perfil de Xbox. Créalo en xbox.com y vuelve a intentarlo".to_string(),
                Some(2148916235) => "Xbox Live no está disponible en el país de esta cuenta".into(),
                Some(2148916236 | 2148916237) => "Xbox pide verificar la edad de esta cuenta en xbox.com".into(),
                Some(2148916238) => "Es una cuenta de menor: un adulto debe añadirla a una familia de Microsoft".into(),
                _ => format!("Xbox Live no autorizó la cuenta ({estado})"),
            })
        };
        let (estado, mc) = enviar(http.post(format!("{}/authentication/login_with_xbox", s.minecraft)).json(&json!({"identityToken": format!("XBL3.0 x={uhs};{ficha}")}))).await?;
        let Some(token) = mc["access_token"].as_str() else {
            if estado == 403 { bail!("Mojang todavía no aprobó la aplicación de este launcher"); }
            bail!("Minecraft no aceptó la cuenta ({estado})")
        };
        let (estado, licencias) = enviar(http.get(format!("{}/entitlements/mcstore", s.minecraft)).bearer_auth(token)).await?;
        let Some(licencias) = licencias["items"].as_array() else { bail!("No se pudo comprobar si la cuenta tiene Minecraft ({estado})") };
        // `game_minecraft` cubre también el Game Pass de PC mientras está activo.
        if !licencias.iter().any(|l| matches!(l["name"].as_str(), Some("product_minecraft" | "game_minecraft"))) { return Ok(Acceso::SinJuego(Pendiente(f.refresh_token))); }
        let (estado, p) = enviar(http.get(format!("{}/minecraft/profile", s.minecraft)).bearer_auth(token)).await?;
        let (Some(nombre), Some(uuid)) = (p["name"].as_str(), p["id"].as_str()) else {
            if estado == 404 { return Ok(Acceso::SinNombre(Pendiente(f.refresh_token))); }
            bail!("No se pudo leer el perfil de Minecraft ({estado})")
        };
        let piel = p["skins"].as_array().and_then(|v| v.iter().find(|s| s["state"] == "ACTIVE")).and_then(|s| s["url"].as_str()).map(|u| u.replacen("http://", "https://", 1));
        let cuenta = Cuenta { nombre: nombre.into(), uuid: uuid.into(), piel, renovar: f.refresh_token };
        Ok(Acceso::Listo(cuenta, Sesion { nombre: nombre.into(), uuid: uuid.into(), token: token.into() }))
    }

    /// Comprueba la cuenta guardada antes de cada partida. Sin internet vale la última comprobación, para jugar en un mundo propio.
    pub async fn sesion(&self, rutas: &Rutas) -> Result<Acceso> {
        let c = Cuenta::cargar(rutas).ok_or(Caducada)?;
        let r = match self.renovar(&Pendiente(c.renovar.clone())).await {
            Err(e) if sin_conexion(&e) => {
                let s = Sesion { nombre: c.nombre.clone(), uuid: c.uuid.clone(), token: "0".into() };
                return Ok(Acceso::Listo(c, s));
            }
            r => r?,
        };
        match &r {
            Acceso::Listo(nueva, _) => nueva.guardar(rutas)?,
            _ => Cuenta::borrar(rutas),
        }
        Ok(r)
    }
}

impl Cuenta {
    pub fn cargar(rutas: &Rutas) -> Option<Self> { serde_json::from_slice(&descifrar(&fs::read(rutas.cuenta()).ok()?).ok()?).ok() }
    pub fn guardar(&self, rutas: &Rutas) -> Result<()> {
        escribir(&rutas.cuenta(), &cifrar(&serde_json::to_vec(self)?)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(rutas.cuenta(), fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
    pub fn borrar(rutas: &Rutas) { let _ = fs::remove_file(rutas.cuenta()); }
}

/// En Windows se cifra con la sesión del usuario (DPAPI): copiar el archivo a otra PC no sirve.
#[cfg(windows)]
fn dpapi(datos: &[u8], abrir: bool) -> Result<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};
    let entrada = CRYPT_INTEGER_BLOB { cbData: datos.len() as u32, pbData: datos.as_ptr() as *mut u8 };
    let mut salida = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    // SAFETY: `entrada` apunta a `datos`, que vive toda la llamada; `salida` la reserva Windows y se libera tras copiarla.
    unsafe {
        let bien = if abrir { CryptUnprotectData(&entrada, null_mut(), null(), null(), null(), 0, &mut salida) } else { CryptProtectData(&entrada, null(), null(), null(), null(), 0, &mut salida) };
        if bien == 0 { bail!("Windows no pudo proteger la cuenta: {}", std::io::Error::last_os_error()); }
        let v = std::slice::from_raw_parts(salida.pbData, salida.cbData as usize).to_vec();
        LocalFree(salida.pbData as _);
        Ok(v)
    }
}
#[cfg(windows)]
fn cifrar(d: &[u8]) -> Result<Vec<u8>> { dpapi(d, false) }
#[cfg(windows)]
fn descifrar(d: &[u8]) -> Result<Vec<u8>> { dpapi(d, true) }
#[cfg(not(windows))]
fn cifrar(d: &[u8]) -> Result<Vec<u8>> { Ok(d.to_vec()) }
#[cfg(not(windows))]
fn descifrar(d: &[u8]) -> Result<Vec<u8>> { Ok(d.to_vec()) }

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Servidor HTTP mínimo: contesta por orden a cada ruta y guarda lo que recibió.
    async fn servidor(respuestas: Vec<(&'static str, u16, Value)>) -> (Servicios, Arc<Mutex<Vec<String>>>) {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let recibido = Arc::new(Mutex::new(vec![]));
        let (r2, mut quedan) = (recibido.clone(), respuestas);
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let (mut b, mut t) = (vec![0; 1 << 14], String::new());
                loop {
                    let n = s.read(&mut b).await.unwrap();
                    t.push_str(&String::from_utf8_lossy(&b[..n]));
                    let Some((cab, cuerpo)) = t.split_once("\r\n\r\n") else { continue };
                    let largo = cab.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length: ").map(|v| v.parse::<usize>().unwrap())).unwrap_or(0);
                    if n == 0 || cuerpo.len() >= largo { break; }
                }
                let ruta = t.split_whitespace().nth(1).unwrap_or("").to_string();
                let i = quedan.iter().position(|(r, ..)| *r == ruta).unwrap_or_else(|| panic!("ruta inesperada {ruta}"));
                let (_, estado, v) = quedan.remove(i);
                r2.lock().unwrap().push(t);
                let v = v.to_string();
                s.write_all(format!("HTTP/1.1 {estado} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{v}", v.len()).as_bytes()).await.unwrap();
            }
        });
        (Servicios { microsoft: base.clone(), xbox: base.clone(), xsts: base.clone(), minecraft: base }, recibido)
    }

    fn cadena(licencias: &[&str], perfil: (u16, Value)) -> Vec<(&'static str, u16, Value)> {
        vec![
            ("/token", 200, json!({"access_token": "ms", "refresh_token": "renovar2"})),
            ("/user/authenticate", 200, json!({"Token": "xbl"})),
            ("/xsts/authorize", 200, json!({"Token": "xsts", "DisplayClaims": {"xui": [{"uhs": "hash"}]}})),
            ("/authentication/login_with_xbox", 200, json!({"access_token": "mc"})),
            ("/entitlements/mcstore", 200, json!({"items": licencias.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()})),
            ("/minecraft/profile", perfil.0, perfil.1),
        ]
    }

    fn perfil() -> (u16, Value) { (200, json!({"id": "abc", "name": "Taro", "skins": [{"state": "ACTIVE", "url": "http://textures.minecraft.net/texture/1"}]})) }

    #[tokio::test]
    async fn entra_con_codigo_y_luego_renueva() {
        let red = Red::nueva().unwrap();
        let t = tempfile::tempdir().unwrap();
        let rutas = Rutas { raiz: t.path().into() };
        let mut r = vec![
            ("/devicecode", 200, json!({"user_code": "ABCD", "verification_uri": "https://microsoft.com/link", "device_code": "d", "expires_in": 60, "interval": 0})),
            ("/token", 400, json!({"error": "authorization_pending"})),
        ];
        r.extend(cadena(&["product_minecraft", "game_minecraft"], perfil()));
        r.extend(cadena(&["product_minecraft", "game_minecraft"], perfil()));
        let (servicios, recibido) = servidor(r).await;
        let e = Entrada { red: &red, servicios, cliente: "app".into() };
        let c = e.pedir_codigo().await.unwrap();
        assert_eq!(c.user_code, "ABCD");
        let Acceso::Listo(cuenta, s) = e.esperar(&c).await.unwrap() else { panic!("tiene el juego") };
        assert_eq!((s.nombre.as_str(), s.token.as_str(), cuenta.piel.as_deref()), ("Taro", "mc", Some("https://textures.minecraft.net/texture/1")));
        cuenta.guardar(&rutas).unwrap();
        assert!(matches!(e.sesion(&rutas).await.unwrap(), Acceso::Listo(_, s) if s.uuid == "abc"));
        let todo = recibido.lock().unwrap().join("\n");
        assert!(todo.contains(r#""RpsTicket":"d=ms""#) && todo.contains("XBL3.0 x=hash;xsts") && todo.contains("refresh_token=renovar2") && todo.to_lowercase().contains("authorization: bearer mc"));
    }

    #[tokio::test]
    async fn sin_comprar_no_entra_y_al_comprarlo_si() {
        let red = Red::nueva().unwrap();
        // Tuvo Game Pass: conserva el nombre, pero ya no tiene licencia. Luego compra. Y otra cuenta, recién comprada, sin nombre.
        let mut r = cadena(&["game_minecraft_bedrock"], perfil());
        r.pop();
        r.extend(cadena(&["product_minecraft"], perfil()));
        r.extend(cadena(&["product_minecraft"], (404, json!({"error": "NOT_FOUND"}))));
        let (servicios, _) = servidor(r).await;
        let e = Entrada { red: &red, servicios, cliente: "app".into() };
        let c = Codigo { user_code: String::new(), verification_uri: String::new(), device_code: "d".into(), expires_in: 60, interval: 0 };
        let Acceso::SinJuego(p) = e.esperar(&c).await.unwrap() else { panic!("no tiene el juego") };
        assert!(matches!(e.renovar(&p).await.unwrap(), Acceso::Listo(..)));
        assert!(matches!(e.renovar(&p).await.unwrap(), Acceso::SinNombre(_)));
    }

    #[tokio::test]
    async fn si_pierde_la_licencia_se_olvida_la_cuenta() {
        let red = Red::nueva().unwrap();
        let t = tempfile::tempdir().unwrap();
        let rutas = Rutas { raiz: t.path().into() };
        Cuenta { nombre: "Taro".into(), uuid: "abc".into(), piel: None, renovar: "r".into() }.guardar(&rutas).unwrap();
        let (servicios, _) = servidor(cadena(&[], perfil())).await;
        assert!(matches!(Entrada { red: &red, servicios, cliente: "app".into() }.sesion(&rutas).await.unwrap(), Acceso::SinJuego(_)));
        assert!(Cuenta::cargar(&rutas).is_none());
    }

    #[tokio::test]
    async fn sin_internet_usa_la_cuenta_comprobada_y_caducada_avisa() {
        let red = Red::nueva().unwrap();
        let t = tempfile::tempdir().unwrap();
        let rutas = Rutas { raiz: t.path().into() };
        let e = |base: &str| Entrada { red: &red, servicios: Servicios { microsoft: base.into(), ..Default::default() }, cliente: "app".into() };
        assert!(e("http://127.0.0.1:9").sesion(&rutas).await.is_err_and(|e| e.is::<Caducada>()), "sin cuenta no se juega");
        Cuenta { nombre: "Taro".into(), uuid: "abc".into(), piel: None, renovar: "r".into() }.guardar(&rutas).unwrap();
        assert!(matches!(e("http://127.0.0.1:9").sesion(&rutas).await.unwrap(), Acceso::Listo(_, s) if s.nombre == "Taro"));
        let (s, _) = servidor(vec![("/token", 400, json!({"error": "invalid_grant"}))]).await;
        assert!(e(&s.microsoft).sesion(&rutas).await.is_err_and(|e| e.is::<Caducada>()));
    }

    #[test]
    fn cifrado_de_ida_y_vuelta() {
        assert_eq!(descifrar(&cifrar(b"secreto").unwrap()).unwrap(), b"secreto");
    }
}
