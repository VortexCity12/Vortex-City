//! Builds libdeflate's decompression (Eric Biggers, MIT; its COPYING beside its sources) from the source folder
//! `LARP_DEFLATE_SRC` names, by default `third-party/libdeflate-1.27` of this workspace: the DEFLATE
//! and zlib decompressors, Adler-32, its utilities and its processors' feature detection (x86 and ARM; the fast paths
//! are chosen at run time, so one binary suits every processor). No compression, no gzip, no CRC-32.

use std::path::PathBuf;

fn main() {
    let root = std::env::var_os("LARP_DEFLATE_SRC").map(PathBuf::from).unwrap_or_else(|| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("third-party").join("libdeflate-1.27")
    });
    println!("cargo:rerun-if-env-changed=LARP_DEFLATE_SRC");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CC_x86_64_pc_windows_msvc");
    println!("cargo:rerun-if-changed={}", root.display());
    if !root.join("libdeflate.h").exists() {
        panic!("libdeflate: no sources at {} (set LARP_DEFLATE_SRC)", root.display());
    }
    let lib = root.join("lib");
    let release = std::env::var("PROFILE").as_deref() == Ok("release");
    let explicit_cc = std::env::var_os("CC").is_some_and(|v| !v.is_empty())
        || std::env::var_os("CC_x86_64_pc_windows_msvc").is_some_and(|v| !v.is_empty());
    let native_win_release = release
        && std::env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-msvc")
        && std::env::var("HOST") == std::env::var("TARGET")
        && !explicit_cc;
    let clang_on_path = native_win_release
        && std::process::Command::new("clang-cl.exe")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());
    let llvm_fallback = PathBuf::from(r"C:\Program Files\LLVM\bin\clang-cl.exe");
    let mut b = cc::Build::new();
    if clang_on_path {
        b.prefer_clang_cl_over_msvc(true);
    } else if native_win_release && llvm_fallback.is_file() {
        b.compiler(&llvm_fallback);
    }
    b.include(&root)
        // (Its atomics, `stdatomic.h`, need C11: `/std:c11` under MSVC.)
        .std("c11")
        .files([
            lib.join("utils.c"),
            lib.join("x86").join("cpu_features.c"),
            lib.join("arm").join("cpu_features.c"),
            lib.join("deflate_decompress.c"),
            lib.join("zlib_decompress.c"),
            lib.join("adler32.c"),
        ])
        .warnings(false)
        .opt_level(2);
    if release && b.get_compiler().is_like_clang_cl() {
        b.flag("/clang:-O3");
    }
    b.compile("larp_deflate");
}
