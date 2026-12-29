fn main() {
    println!("cargo:rerun-if-env-changed=AUTISTAS_CLIENT_ID");
    tauri_build::build()
}
