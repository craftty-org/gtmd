use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=asm/aarch64/asm.S");
    println!("cargo:rerun-if-changed=asm/aarch64/audio_dsp.S");
    println!("cargo:rerun-if-changed=asm/aarch64/color_dsp.S");
    println!("cargo:rerun-if-changed=asm/x86_64/asm.S");
    println!("cargo:rerun-if-changed=asm/x86_64/audio_dsp.S");
    println!("cargo:rerun-if-changed=asm/x86_64/color_dsp.S");
    println!("cargo:rustc-check-cfg=cfg(gtmd_asm_native)");
    println!("cargo:rustc-check-cfg=cfg(gtmd_asm_fallback)");

    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // FFmpeg-style approach: per-arch asm backends behind a common C ABI,
    // with Rust fallbacks when no asm backend exists for the target.
    let (asm_dir, sources, cfg): (&str, &[&str], &str) = match (arch.as_str(), os.as_str()) {
        ("aarch64", "linux" | "android" | "macos") => (
            "asm/aarch64",
            &["asm/aarch64/audio_dsp.S", "asm/aarch64/color_dsp.S"],
            "cargo:rustc-cfg=gtmd_asm_native",
        ),
        ("x86_64", "linux") => (
            "asm/x86_64",
            &["asm/x86_64/audio_dsp.S", "asm/x86_64/color_dsp.S"],
            "cargo:rustc-cfg=gtmd_asm_native",
        ),
        _ => {
            println!("cargo:rustc-cfg=gtmd_asm_fallback");
            return;
        }
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut objs = Vec::new();

    for src in sources {
        let obj = out_dir.join(
            PathBuf::from(src)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .replace(".S", ".o"),
        );
        let status = Command::new("cc")
            .args(["-c", "-I", asm_dir, src, "-o"])
            .arg(&obj)
            .status()
            .expect("failed to invoke C compiler/assembler (cc)");
        if !status.success() {
            panic!("failed to assemble {src}");
        }
        objs.push(obj);
    }

    let lib = out_dir.join("libgtmd_asm.a");
    let mut ar = Command::new("ar");
    ar.arg("crus").arg(&lib);
    for obj in &objs {
        ar.arg(obj);
    }
    let status = ar.status().expect("failed to invoke ar");
    if !status.success() {
        panic!("failed to create static asm archive");
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=gtmd_asm");
    println!("{cfg}");
}
