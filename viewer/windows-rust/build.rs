fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
            let p2p_dir = std::path::Path::new(&manifest_dir)
                .parent()
                .map(|p| p.join("p2plib"));
            if let Some(dir) = p2p_dir {
                if dir.is_dir() {
                    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", dir.display());
                }
            }
        }
    }
}
