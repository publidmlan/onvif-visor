// Incrusta el icono y los metadatos de versión en el `.exe` de Windows.
// En otros sistemas (Linux/Android) no hace nada.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/icon.ico");
    res.set("ProductName", "Onvif Visor");
    res.set("FileDescription", "Onvif Visor");
    res.set("ProductVersion", &version);
    res.set("FileVersion", &version);
    res.compile()
        .expect("no se pudo compilar el recurso de Windows (icono)");
}
