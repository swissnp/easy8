fn main() {
    println!("cargo:rerun-if-changed=native/video.c");
    println!("cargo:rerun-if-env-changed=FFMPEG_PREFIX");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        let out =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("channel-video.so");
        let mac = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos");
        let mut cc = std::process::Command::new("cc");
        cc.args(["-O3", "-fPIC", if mac { "-dynamiclib" } else { "-shared" }]);
        let default = if std::path::Path::new("/opt/homebrew/opt/ffmpeg").exists() {
            "/opt/homebrew/opt/ffmpeg"
        } else {
            "/usr/local/opt/ffmpeg"
        };
        let prefix = std::env::var("FFMPEG_PREFIX").unwrap_or_else(|_| default.to_string());
        cc.arg(format!("-I{prefix}/include"))
            .arg(format!("-L{prefix}/lib"));
        assert!(
            cc.args(["native/video.c", "-lavcodec", "-lavutil", "-lswscale", "-o"])
                .arg(&out)
                .status()
                .unwrap()
                .success(),
            "Install FFmpeg development headers or set FFMPEG_PREFIX"
        );
        println!("cargo:rustc-env=CHANNEL_VIDEO_LIB={}", out.display());
    }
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
