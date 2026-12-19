fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/valor-idle-hub.ico");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=ícone não embutido: {error}");
        }
    }
}
