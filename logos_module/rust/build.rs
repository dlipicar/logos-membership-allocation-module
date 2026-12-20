use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // Canonical export list for the cdylib (hides libp2p_*, NimMain, ma_*, lp_*).
    if target_os == "macos" {
        let exports = manifest_dir.join("src/generated/membership_allocation_module.exports");
        println!("cargo:rerun-if-changed={}", exports.display());
        println!(
            "cargo:rustc-cdylib-link-arg=-Wl,-exported_symbols_list,{}",
            exports.display()
        );
    } else if target_os == "linux" {
        let map = manifest_dir.join("src/generated/membership_allocation_module.map");
        println!("cargo:rerun-if-changed={}", map.display());
        println!(
            "cargo:rustc-cdylib-link-arg=-Wl,--version-script={}",
            map.display()
        );
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,defs");
    }

    // Compile pure-C11 libp2p cbind wrapper + vendored tinycbor C sources (if any),
    // and link static liblibp2p.a from LIBP2P_CBIND_DIR.
    println!("cargo:rerun-if-env-changed=LIBP2P_CBIND_DIR");
    println!("cargo:rerun-if-changed=src/own_node_c.c");
    if let Ok(cbind_dir) = env::var("LIBP2P_CBIND_DIR") {
        let cbind_path = PathBuf::from(&cbind_dir);
        let inc_dir = cbind_path.join("include");
        let lib_dir = cbind_path.join("lib");

        let mut build = cc::Build::new();
        build
            .file(manifest_dir.join("src/own_node_c.c"))
            .include(&inc_dir)
            .std("c11")
            .flag("-fvisibility=hidden")
            .warnings(false);

        let tinycbor_dir = inc_dir.join("tinycbor");
        if let Ok(entries) = fs::read_dir(&tinycbor_dir) {
            let mut c_files: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|ext| ext == "c"))
                .collect();
            c_files.sort();
            for c_file in c_files {
                build.file(c_file);
            }
        }
        build.compile("ma_own_node_c");

        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        println!("cargo:rustc-link-lib=static=libp2p");
        if target_os == "linux" {
            // liblibp2p.a embeds nim-boringssl C++ objects; process placement permits libstdc++.
            println!("cargo:rustc-link-lib=stdc++");
            println!("cargo:rustc-link-lib=m");
            println!("cargo:rustc-link-lib=pthread");
            println!("cargo:rustc-link-lib=dl");
        } else if target_os == "macos" {
            println!("cargo:rustc-link-lib=c++");
            // nim's urandom calls SecRandomCopyBytes there.
            println!("cargo:rustc-link-lib=framework=Security");
        }
    }
}
