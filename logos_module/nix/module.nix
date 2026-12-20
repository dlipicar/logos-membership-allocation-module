# Packages membership_allocation_module's Logos Core Rust SDK artifact
# and runs freshness, binary ABI (`logos-module-check`), conformance (`lcn-conform`),
# and hosted `logos-core-nim` Runtime integration tests.
{
  pkgs,
  logosSdkCommon,
  logosSdk,
  logosCore,
  logosSdkRust,
  crate,
  libSrc,
  testSrc,
}:
let
  lib = pkgs.lib;
  hostPlatform = pkgs.stdenv.hostPlatform;
  system = hostPlatform.system;
  isDarwin = hostPlatform.isDarwin;
  nim = pkgs.nim-2_2;
  lcnCommon = lib.getExe logosSdkCommon.packages.${system}.lcn-common;
  lcnConform = lib.getExe logosSdkCommon.packages.${system}.lcn-conform;
  logosSdkGen = lib.getExe' logosSdkRust.packages.${system}.logos-sdk-gen "logos-sdk-gen";
  logosModuleCheck = lib.getExe' logosSdkRust.packages.${system}.logos-module-check "logos-module-check";
  deps = import "${logosSdkCommon}/nix/nimble-deps.nix" {
    inherit (pkgs) lib fetchgit;
    lockFile = ../nimble.lock;
    hashesFile = ./nimble-deps.json;
  };
  nimDerivation = pkgs.callPackage "${logosSdkCommon}/nix/nim-derivation.nix" { inherit nim deps; };
  sourceRoot = "source/logos_module";
  genDir = "rust/src/generated";
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_membership_allocation_module.${ext}";
  extraPaths = ''
    echo '--path:"${logosSdkCommon}"' >> nimble.paths
    echo '--path:"${logosSdk}"' >> nimble.paths
    echo '--path:"${logosCore}/src"' >> nimble.paths
  '';

  logosModuleHostPkg = nimDerivation {
    pname = "logos-module-host";
    version = "0.3.0";
    src = libSrc;
    inherit sourceRoot;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      cp -r ${logosCore}/src core_src
      chmod -R u+w core_src
      mkdir -p build/bin
      nim c --hints:off --mm:orc --threads:on -d:release \
        --nimcache:$TMPDIR/nimcache-host --outdir:build/bin \
        core_src/logos_module_host.nim
      runHook postBuild
    '';
    installPhase = ''
      install -Dm755 build/bin/logos_module_host $out/bin/logos-module-host
    '';
  };
  logosModuleHost = "${logosModuleHostPkg}/bin/logos-module-host";

  configDeclaration = nimDerivation {
    pname = "membership-allocation-config-declaration";
    version = "0.1.3";
    src = libSrc;
    inherit sourceRoot;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      mkdir -p build
      nim c -r --hints:off --mm:orc -d:release \
        --nimcache:$TMPDIR/nimcache-declaration -o:$TMPDIR/declaration \
        tools/declaration.nim \
        membership_allocation_module_configuration.cddl \
        build/configuration-declaration.cbor
      runHook postBuild
    '';
    installPhase = ''
      install -Dm644 build/configuration-declaration.cbor $out/configuration-declaration.cbor
    '';
  };

  package = pkgs.stdenv.mkDerivation {
    pname = "membership-allocation-module";
    version = "0.1.3";
    src = libSrc;
    inherit sourceRoot;
    buildPhase = ''
      runHook preBuild
      # Freshness check: committed rust/src/generated matches lcn-common describe + logos-sdk-gen
      # for both membership_allocation_module and the pinned lez_rln_module consumer contract.
      mkdir -p $TMPDIR/gen
      ${lcnCommon} describe \
        --configuration:membership_allocation_module_configuration.cddl \
        --configuration-root:membership_allocation.configuration \
        --out:$TMPDIR/gen \
        membership_allocation_module.cddl
      ${logosSdkGen} render --async-api \
        --out $TMPDIR/gen $TMPDIR/gen/membership_allocation_module.lcnbd
      for f in membership_allocation_module.lcnbd \
               membership_allocation_module_types.rs \
               membership_allocation_module_provider.rs \
               membership_allocation_module_client.rs \
               membership_allocation_module_module.rs \
               membership_allocation_module.map \
               membership_allocation_module.exports; do
        if ! cmp -s "$TMPDIR/gen/$f" "${genDir}/$f"; then
          echo "rust/src/generated/$f is out of date: regenerate with lcn-common + logos-sdk-gen" >&2
          exit 1
        fi
      done

      ${lcnCommon} describe \
        --out:$TMPDIR/gen \
        lez_rln_module.cddl
      ${logosSdkGen} render \
        --out $TMPDIR/gen $TMPDIR/gen/lez_rln_module.lcnbd
      for f in lez_rln_module.lcnbd \
               lez_rln_module_types.rs \
               lez_rln_module_client.rs; do
        if ! cmp -s "$TMPDIR/gen/$f" "${genDir}/$f"; then
          echo "rust/src/generated/$f is out of date: regenerate with lcn-common + logos-sdk-gen" >&2
          exit 1
        fi
      done
      runHook postBuild
    '';
    installPhase = ''
      runHook preInstall
      install -Dm755 ${crate}/lib/${libName} $out/lib/${libName}
    ''
    + lib.optionalString isDarwin ''
      install_name_tool -id $out/lib/${libName} $out/lib/${libName}
    ''
    + ''
      install -Dm644 ${configDeclaration}/configuration-declaration.cbor $out/configuration-declaration.cbor
      install -Dm644 membership_allocation_module.cddl $out/membership_allocation_module.cddl
      install -Dm644 membership_allocation_module_configuration.cddl $out/membership_allocation_module_configuration.cddl
      install -Dm644 ${genDir}/membership_allocation_module.lcnbd $out/membership_allocation_module.lcnbd
      install -Dm644 ${genDir}/membership_allocation_module.map $out/membership_allocation_module.map
      install -Dm644 ${genDir}/membership_allocation_module.exports $out/membership_allocation_module.exports
      runHook postInstall
    '';
    meta.description = "membership_allocation_module: RLN membership allocation server as a native Logos Core Rust SDK cdylib";
  };

  # Real hosted logos-core-nim Runtime + logos-module-host + loopback libp2p integration suite.
  hostedSuite = nimDerivation {
    name = "membership-allocation-hosted-test";
    inherit sourceRoot;
    src = testSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      export MA_LIBRARY=${package}/lib/${libName}
      export MA_CONTRACT=${package}/membership_allocation_module.cddl
      export MA_CONFIG_DECL=${package}/configuration-declaration.cbor
      export LEZ_RLN_CONTRACT=lez_rln_module.cddl
      export MA_LOOPBACK_PROBE=${crate}/bin/ma_loopback_probe
      export LOGOS_MODULE_HOST=${logosModuleHost}
      export HOME=$TMPDIR
      nim c -r --hints:off --mm:orc --threads:on \
        --nimcache:$TMPDIR/nimcache --outdir:$TMPDIR/out \
        tests/test_contract_membership_allocation.nim
      runHook postBuild
    '';
  };

  # lcn-conform check against the built Rust-SDK shared library.
  conformCheck = nimDerivation {
    name = "membership-allocation-conform";
    inherit sourceRoot;
    src = libSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      mkdir -p build
      cat > build/mkcfg.nim <<'EOF'
      import std/[os, strutils]
      import results
      import logos_sdk_common/[cbor, commitment]
      import logos_sdk_common/iface/accept
      import logos_sdk_common/contracts/rc_types
      let doc = readFile(paramStr(1))
      let m = acceptContractSet(doc).get.primary.model
      let c = LogosNSModuleConfigurationSchemaCommitment(
        schema_root: @(schemaRoot(m)),
        schema_subtree_root: @(declarationRoot(m, m.find("membership_allocation.configuration").get)),
      )
      let val = encodeCbor(cborMap())
      let bytes = encode(LogosNSModuleConfigurationConfigurationInput(
        schema_commitment: c,
        value: val,
        value_revision: 1,
      )).get
      for b in bytes:
        stdout.write(toHex(b, 2).toLowerAscii)
      EOF
      CFG_HEX=$(nim c -r --hints:off --mm:orc --nimcache:$TMPDIR/nimcache-cfg -o:$TMPDIR/mkcfg \
        build/mkcfg.nim ${package}/membership_allocation_module_configuration.cddl)
      STATE_DIR=$TMPDIR/state
      mkdir -m 0700 "$STATE_DIR"
      ${lcnConform} check ${package}/lib/${libName} \
        --module:membership_allocation_module \
        --desc:${package}/membership_allocation_module.lcnbd \
        --config:"$CFG_HEX" \
        --state-dir:"$STATE_DIR" \
        --one-instance 2>&1 | tee $TMPDIR/conform.log
      runHook postBuild
    '';
    installPhase = ''
      cp $TMPDIR/conform.log $out
    '';
  };

  glibcFloor = if hostPlatform.isLinux then pkgs.glibc.version else null;
  floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
  moduleCheck = pkgs.runCommand "membership-allocation-binary-check" {
    nativeBuildInputs = [ pkgs.python3 ] ++ lib.optional hostPlatform.isLinux pkgs.binutils;
  } ''
    set -euo pipefail
    ${logosModuleCheck} ${package}/lib/${libName} \
      --exports ${package}/membership_allocation_module.${if isDarwin then "exports" else "map"} \
      --lang rust --placement process --shared-runtime \
      --allow-undef-prefix OPENSSL_memory_ ${floorFlag} 2>&1 | tee $out
  '';

  checks = {
    membership-allocation-hosted = hostedSuite;
    membership-allocation-conform = conformCheck;
    membership-allocation-binary-check = moduleCheck;
  };
in
{
  inherit package checks;
}
