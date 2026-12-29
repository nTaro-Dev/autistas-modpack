fn main() {
    println!("cargo:rerun-if-changed=recursos/icono.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("recursos/icono.ico").set("ProductName", "Autistas Launcher").set("FileDescription", "Autistas Launcher");
        r.compile().expect("icono del ejecutable");
    }
}
