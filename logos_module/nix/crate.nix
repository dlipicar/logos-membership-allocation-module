# Builds membership_allocation_module's native Logos Core Rust SDK cdylib
# (`liblogos_membership_allocation_module.{so,dylib}`), linking vacp2p/nim-libp2p's
# static `liblibp2p.a` through the pure-C11/Rust `own_node` shim.
{
  pkgs,
  logosSdkRust,
  libp2p,
  root,
}:
let
  toolchain = pkgs.rust-bin.stable."1.100.0".minimal;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
  isDarwin = pkgs.stdenv.hostPlatform.isDarwin;
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_membership_allocation_module.${ext}";
  # nim-libp2p's cbind output holds both `liblibp2p.a` and `liblibp2p.dylib`. macOS's ld has no
  # `-Bstatic`, so `build.rs`'s `static=libp2p` would take the dylib, which no package ships. The
  # crate links the archive alone there; Linux links it already.
  libp2pDir =
    if isDarwin then
      pkgs.runCommand "nim-libp2p-cbind-static" { } ''
        mkdir -p $out/lib
        ln -s ${libp2p}/include $out/include
        ln -s ${libp2p}/lib/liblibp2p.a $out/lib/liblibp2p.a
      ''
    else
      libp2p;
  # Strip rustc's auto-generated cdylib export list (`*/list`) so the canonical
  # `.map`/`.exports` passed by `build.rs` is the sole version script (hides
  # `libp2p_*`, `liblibp2pNimMain`, `ma_*`, `lp_*`, `cbor_*`).
  cdylibLinker = pkgs.writeShellScript "logos-cdylib-cc" ''
    args=()
    prev=
    for a in "$@"; do
      case "$a" in
        -Wl,--version-script=*/list|-Wl,-exported_symbols_list,*/list) ;;
        *)
          # On macOS rustc gives the option and its list as two arguments.
          if [[ $prev == -Wl,-exported_symbols_list && $a == -Wl,*/list ]]; then
            unset 'args[-1]'
          else
            args+=("$a")
          fi
          ;;
      esac
      prev=$a
    done
    exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
  '';
  crateDir = "logos_module/rust";
  src = pkgs.runCommand "lcn-ma-crate-src" { } ''
    mkdir -p $out/rust-lib/src $out/logos_module
    cp ${root + "/rust-lib/src/server.rs"} $out/rust-lib/src/server.rs
    cp -r ${root + "/logos_module/rust"} $out/${crateDir}
    cp -r ${logosSdkRust} $out/logos_module/logos-sdk-rust
    chmod -R u+w $out
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-membership-allocation-crate";
  version = "0.1.3";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock = {
    lockFile = ../rust/Cargo.lock;
    outputHashes = {
      "auth_vector-0.3.1" = "sha256-3XCcGwp3ytz9rxeDkiPbsPSQpuJV7t/3UC3pqa4VrS4=";
      "jf-crhf-0.2.0" = "sha256-fF5gqFm7xYLubl2QzNilcZl3O0NZMFckChrr7kVudok=";
      "jf-poseidon2-0.2.0" = "sha256-XeOEusSl7YkdE05emaDjH1SccutWZt/6ty5l/9ylxNM=";
      "logos-blockchain-groth16-0.3.5-rc.5" = "sha256-mgeSY7NCwWvt1qmgoHEaS5+zXE7urjf0QBn9jiK00Ms=";
      "overwatch-0.2.0" = "sha256-Xrp0TSSZSBIxvr7u6qnz4vgueXKKi4SrKYlPSkX60aE=";
      "spongefish-0.2.0" = "sha256-prLkGrIavkaiVYKqSy+cLwl2Y1TkTp8vGl0HCeQdILc=";
    };
  };
  cargoBuildFlags = [
    "--lib"
    "--bin"
    "ma_loopback_probe"
  ];
  LIBP2P_CBIND_DIR = "${libp2pDir}";
  RUSTFLAGS = "-C linker=${cdylibLinker}";
  checkType = "debug";
  doCheck = true;
  cargoTestFlags = [ "--lib" ];
  preCheck = ''
    export HOME=$(mktemp -d)
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib $out/bin
    find . -path '*/release/${libName}' -exec cp {} $out/lib/${libName} \;
    find . -path '*/release/ma_loopback_probe' -exec cp {} $out/bin/ma_loopback_probe \;
    test -f $out/lib/${libName}
    test -x $out/bin/ma_loopback_probe
    runHook postInstall
  '';
}
