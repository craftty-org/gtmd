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
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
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
    println!("cargo:rerun-if-env-changed=TARGET");
    let target = env::var("TARGET").unwrap_or_default();
    // Cross builds (cargo-ndk for Android, `cc` crate conventions) may set
    // only the target-specific compiler (CC_<target>/TARGET_CC), or neither
    // of those beyond the configured linker. Never fall back to the host
    // `cc` for Android: it assembles for the host arch and rejects every
    // aarch64 instruction.
    let cc_from_env = tool_from_env("CC", &target);
    let cc = if os == "android"
        && cc_from_env
            .as_ref()
            .is_none_or(|v| is_bare_host_compiler(v))
    {
        let linker_key = format!(
            "CARGO_TARGET_{}_LINKER",
            target.replace('-', "_").to_uppercase()
        );
        println!("cargo:rerun-if-env-changed={linker_key}");
        env::var(&linker_key)
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .or_else(ndk_android_clang)
            .or(cc_from_env)
            .unwrap_or_else(|| "cc".to_string())
    } else {
        cc_from_env.unwrap_or_else(|| "cc".to_string())
    };
    let mut cc_parts = cc.split_whitespace();
    let cc_program = cc_parts.next().unwrap_or("cc").to_string();
    let cc_args: Vec<&str> = cc_parts.collect();
    let ar_tool = tool_from_env("AR", &target)
        .or_else(|| sibling_llvm_ar(&cc_program))
        .unwrap_or_else(|| "ar".to_string());

    for src in sources {
        let obj = out_dir.join(
            PathBuf::from(src)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .replace(".S", ".o"),
        );
        let out = Command::new(&cc_program)
            .args(&cc_args)
            .args(["-c", "-I", asm_dir, src, "-o"])
            .arg(&obj)
            .output()
            .unwrap_or_else(|e| panic!("failed to invoke assembler '{cc}': {e}"));
        if !out.status.success() {
            panic!(
                "failed to assemble {src} with {cc}\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        objs.push(obj);
    }

    let lib = out_dir.join("libgtmd_asm.a");
    let mut ar_cmd = Command::new(&ar_tool);
    ar_cmd.arg("crus").arg(&lib);
    for obj in &objs {
        ar_cmd.arg(obj);
    }
    let out = ar_cmd
        .output()
        .unwrap_or_else(|e| panic!("failed to invoke archiver '{ar_tool}': {e}"));
    if !out.status.success() {
        panic!(
            "failed to create static asm archive with {ar_tool}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=gtmd_asm");
    println!("{cfg}");
}

/// Look up a compiler/archiver the way the `cc` crate does:
/// `<kind>_<target>`, `<kind>_<target_with_underscores>`, `TARGET_<kind>`,
/// then plain `<kind>`.
fn tool_from_env(kind: &str, target: &str) -> Option<String> {
    let keys = [
        format!("{kind}_{target}"),
        format!("{kind}_{}", target.replace('-', "_")),
        format!("TARGET_{kind}"),
        kind.to_string(),
    ];
    for key in &keys {
        println!("cargo:rerun-if-env-changed={key}");
    }
    keys.into_iter()
        .filter_map(|key| env::var(key).ok())
        .map(|value| value.trim().to_string())
        .find(|value| !value.is_empty())
}

/// True for a plain host compiler name with no target encoded in it
/// (`cc`, `gcc`, `clang`, ...), as opposed to an NDK/cross wrapper such as
/// `aarch64-linux-android27-clang`.
fn is_bare_host_compiler(tool: &str) -> bool {
    let program = tool.split_whitespace().next().unwrap_or_default();
    let base = PathBuf::from(program)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| program.to_string());
    matches!(
        base.as_str(),
        "cc" | "gcc" | "g++" | "clang" | "clang++" | "c99" | "c11"
    )
}

/// Find an `aarch64-linux-android*-clang` wrapper under an installed NDK
/// (`$ANDROID_NDK_HOME`/`$ANDROID_NDK_ROOT`/`$NDK_HOME`), preferring the
/// highest API-level wrapper when several are present.
fn ndk_android_clang() -> Option<String> {
    let mut candidates = Vec::new();
    for var in ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT", "NDK_HOME"] {
        println!("cargo:rerun-if-env-changed={var}");
        let Ok(root) = env::var(var) else { continue };
        let prebuilt = PathBuf::from(root)
            .join("toolchains")
            .join("llvm")
            .join("prebuilt");
        let Ok(hosts) = std::fs::read_dir(&prebuilt) else {
            continue;
        };
        for host in hosts.flatten() {
            let bin = host.path().join("bin");
            let Ok(files) = std::fs::read_dir(&bin) else {
                continue;
            };
            for file in files.flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                if name.starts_with("aarch64-linux-android") && name.ends_with("-clang") {
                    candidates.push(file.path());
                }
            }
        }
    }
    candidates.sort();
    candidates
        .pop()
        .map(|path| path.to_string_lossy().into_owned())
}

/// `llvm-ar` sitting next to an NDK clang wrapper, for archiving the
/// objects that wrapper assembled.
fn sibling_llvm_ar(cc_program: &str) -> Option<String> {
    if !cc_program.contains("toolchains") {
        return None;
    }
    let ar = PathBuf::from(cc_program).parent()?.join("llvm-ar");
    if ar.exists() {
        Some(ar.to_string_lossy().into_owned())
    } else {
        None
    }
}
