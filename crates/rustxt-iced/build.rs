use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest.join("../../data/icons/rustxt-windows.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = output.join("rustxt-icon.rc");
    // Resource scripts accept forward slashes, including on Windows.
    let icon_path = icon.canonicalize().expect("icon is available");
    let icon_path = icon_path.to_string_lossy().replace('\\', "/");
    let icon_path = icon_path.strip_prefix("//?/").unwrap_or(&icon_path);
    fs::write(&source, format!("1 ICON \"{icon_path}\"\n")).expect("write Windows resource script");

    let is_msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = output.join(if is_msvc {
        "rustxt-icon.res"
    } else {
        "rustxt-icon.o"
    });
    let status = if is_msvc {
        Command::new("rc.exe")
            .arg("/nologo")
            .arg(format!("/fo{}", resource.display()))
            .arg(&source)
            .status()
    } else {
        let windres = env::var_os("WINDRES").unwrap_or_else(|| "windres".into());
        Command::new(windres)
            .arg("-i")
            .arg(&source)
            .arg("-o")
            .arg(&resource)
            .status()
    }
    .expect("Windows resource compiler is required to embed the icon");
    assert!(status.success(), "Windows icon resource compilation failed");
    println!("cargo:rustc-link-arg={}", resource.display());
}
