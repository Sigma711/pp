use std::{env, path::PathBuf, process::Command};

const SWIFT_SOURCES: &[&str] = &[
    "macos/About.swift",
    "macos/Audio.swift",
    "macos/Desktop.swift",
    "macos/DictationPanel.swift",
    "macos/I18n.swift",
    "macos/Panel.swift",
    "macos/System.swift",
    "macos/Shortcut.swift",
    "macos/Preferences.swift",
];

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }

    for variable in ["DEVELOPER_DIR", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    for source in SWIFT_SOURCES {
        println!("cargo:rerun-if-changed={source}");
    }

    let architecture = env::var("CARGO_CFG_TARGET_ARCH").expect("Cargo target architecture");
    let architecture = if architecture == "aarch64" {
        "arm64"
    } else {
        &architecture
    };
    let deployment = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "27.0".into());
    let target = format!("{architecture}-apple-macosx{deployment}");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let object = out.join("PPMac.o");

    let tool = Command::new("xcrun")
        .args(["--find", "swiftc"])
        .output()
        .expect("find the Swift compiler with xcrun");
    assert!(
        tool.status.success(),
        "xcrun could not find swiftc: {}",
        String::from_utf8_lossy(&tool.stderr).trim()
    );
    let compiler = PathBuf::from(
        String::from_utf8(tool.stdout)
            .expect("Swift compiler path is UTF-8")
            .trim(),
    );
    let swift_libraries = compiler
        .ancestors()
        .nth(2)
        .expect("Swift toolchain usr directory")
        .join("lib/swift/macosx");
    let status = Command::new("xcrun")
        .args(["--sdk", "macosx", "swiftc"])
        .args([
            "-target",
            &target,
            "-swift-version",
            "5",
            "-module-name",
            "PPMac",
            "-parse-as-library",
            "-whole-module-optimization",
            "-warnings-as-errors",
            "-O",
            "-emit-object",
            "-module-cache-path",
        ])
        .arg(out.join("swift-modules"))
        .args(SWIFT_SOURCES)
        .arg("-o")
        .arg(&object)
        .status()
        .expect("run the Swift compiler");
    assert!(status.success(), "compiling the macOS Swift bridge failed");

    println!(
        "cargo:rustc-link-search=native={}",
        swift_libraries.display()
    );
    println!("cargo:rustc-link-search=native=/usr/lib/swift");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
    println!("cargo:rustc-link-arg={}", object.display());
}
