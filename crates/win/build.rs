//! Puts the icons, the version and the manifest (res/) into the program.
use std::env::var;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=res");
    if var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let of = |name: &str| var(name).unwrap();
    let out = PathBuf::from(of("OUT_DIR"));
    let version = of("CARGO_PKG_VERSION");
    let numbers = ["MAJOR", "MINOR", "PATCH"].map(|n| of(&format!("CARGO_PKG_VERSION_{n}"))).join(",");
    std::fs::write(out.join("version.h"), format!("#define NUMBERS {numbers},0\n#define VERSION \"{version}\"\n")).unwrap();
    // Comes with the linker (tools/env.sh).
    let tool = format!("{}-w64-mingw32-windres", of("CARGO_CFG_TARGET_ARCH"));
    let object = out.join("gaga.o");
    // 65001 is UTF-8. What gaga.rc says about that is not enough: the Chinese name would come out as rubbish.
    let ok = Command::new(&tool).current_dir("res").args(["-c", "65001"]).arg("-I").arg(&out).arg("-i").arg("gaga.rc").arg("-o").arg(&object).status();
    assert!(ok.is_ok_and(|s| s.success()), "{tool} could not make sense of res/gaga.rc");
    println!("cargo::rustc-link-arg-bins={}", object.display());
}
