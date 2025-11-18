use std::{env, fs::{self, File}, io::Cursor, path::{Path, PathBuf}};

use zip::ZipArchive;

const SLANG_VERSION: &str = "2025.22.1";

fn build_url(os: &str, arch: &str) -> String {
    return format!("https://github.com/shader-slang/slang/releases/download/v{SLANG_VERSION}/slang-{SLANG_VERSION}-{os}-{arch}.zip");
}

fn download_zip(url: &str) -> Vec<u8> {
    let resp = reqwest::blocking::get(url)
        .unwrap_or_else(|e| panic!("Failed to download {url}: {e}"));

    if !resp.status().is_success() {
        panic!("Download failed with status {} for {url}", resp.status());
    }

    return resp.bytes().unwrap().to_vec();
}

fn extract_zip(zip_bytes: &[u8], dest: &Path) {
    fs::create_dir_all(dest).unwrap();

    let cursor = Cursor::new(zip_bytes);
    let mut archive = ZipArchive::new(cursor).expect("Invalid ZIP structure");

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).unwrap();
        let entry_path = entry.mangled_name();
        let outpath = dest.join(entry_path);

        if entry.is_dir() {
            fs::create_dir_all(&outpath).unwrap();
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            let mut outfile = File::create(&outpath).unwrap();
            std::io::copy(&mut entry, &mut outfile).unwrap();
        }
    }
}

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    let url = build_url(&target_os, &target_arch);

    let out_dir = env::var("OUT_DIR").unwrap();

    let out_dir = PathBuf::from(out_dir);
    let extract_dir = out_dir.join("slang_prebuilt");

    let zip_bytes = download_zip(&url);
    extract_zip(&zip_bytes, &extract_dir);

    let include_dir = extract_dir.join("include");
    let lib_dir = extract_dir.join("lib");

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=slang");

    

    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
}
