//! El launcher se actualiza a sí mismo: baja el ejecutable de su release, comprueba el hash y ocupa el lugar del actual.
use crate::github::{NuevoLauncher, ETIQUETA_LAUNCHER, REPO};
use crate::red::{Archivo, Hash, Red};
use crate::rutas::{renombrar, Rutas};
use crate::Avisar;
use anyhow::{ensure, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

fn apartado(exe: &Path) -> PathBuf {
    let mut n = exe.as_os_str().to_os_string();
    n.push(".viejo");
    n.into()
}

/// Windows no deja borrar un programa abierto, pero sí cambiarle el nombre. Si algo falla, el de antes vuelve a su sitio.
fn reemplazar(actual: &Path, nuevo: &Path) -> Result<()> {
    let viejo = apartado(actual);
    let _ = fs::remove_file(&viejo);
    renombrar(actual, &viejo).with_context(|| format!("No se puede escribir en {}. Mueve el launcher a otra carpeta, como el Escritorio", actual.parent().unwrap_or(actual).display()))?;
    if let Err(e) = fs::copy(nuevo, actual) {
        let _ = fs::remove_file(actual);
        renombrar(&viejo, actual)?;
        return Err(e).context("No se pudo instalar el launcher nuevo");
    }
    Ok(())
}

/// Borra el ejecutable anterior. Se llama al arrancar, cuando el de antes ya se cerró.
pub fn limpiar() {
    let Ok(viejo) = std::env::current_exe().map(|e| apartado(&e)) else { return };
    for _ in 0..20 {
        if !viejo.exists() || fs::remove_file(&viejo).is_ok() { return; }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// Deja instalada la versión nueva y devuelve el ejecutable que hay que abrir.
pub async fn actualizar(rutas: &Rutas, red: &Red, n: &NuevoLauncher, avisar: &Avisar) -> Result<PathBuf> {
    let (url, tam, sha256) = n.exe.as_ref().context("Esta versión hay que descargarla a mano")?;
    ensure!(url.starts_with(&format!("https://github.com/{REPO}/releases/download/{ETIQUETA_LAUNCHER}")), "El enlace del launcher nuevo no es de su repositorio");
    let actual = std::env::current_exe()?;
    let nuevo = rutas.descargas().join("launcher-nuevo.exe");
    let mut a = Archivo::nuevo(url, nuevo.clone(), Some(Hash::Sha256(sha256.clone())), *tam);
    a.ejecutable = true;
    red.bajar(vec![a], "Descargando el launcher nuevo", 1, true, avisar).await?;
    reemplazar(&actual, &nuevo)?;
    let _ = fs::remove_file(&nuevo);
    Ok(actual)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reemplaza_o_deja_el_de_antes() {
        let t = tempfile::tempdir().unwrap();
        let (exe, nuevo) = (t.path().join("Launcher.exe"), t.path().join("nuevo"));
        fs::write(&exe, "1").unwrap();
        assert!(reemplazar(&exe, &nuevo).is_err(), "no hay nada que instalar");
        assert_eq!(fs::read(&exe).unwrap(), b"1");
        fs::write(&nuevo, "2").unwrap();
        reemplazar(&exe, &nuevo).unwrap();
        assert_eq!((fs::read(&exe).unwrap(), fs::read(apartado(&exe)).unwrap()), (b"2".to_vec(), b"1".to_vec()));
    }

    #[tokio::test]
    async fn no_acepta_enlaces_ajenos() {
        let t = tempfile::tempdir().unwrap();
        let n = NuevoLauncher { exe: Some(("https://github.com/otro/repo/releases/download/launcher-v9/a.exe".into(), 1, "00".into())), ..Default::default() };
        let r = actualizar(&Rutas { raiz: t.path().into() }, &Red::nueva().unwrap(), &n, &(std::sync::Arc::new(|_| {}) as Avisar)).await;
        assert!(r.unwrap_err().to_string().contains("no es de su repositorio"));
    }
}
