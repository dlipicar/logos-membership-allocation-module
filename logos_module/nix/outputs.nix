# membership_allocation_module's Nix outputs, per system.
{
  system,
  logosSdkCommon,
  logosSdk,
  logosCore,
  logosdNim,
  logosSdkRust,
  nimLibp2p,
  pkgs,
  root,
}:
let
  lib = pkgs.lib;
  libp2p = import ./libp2p.nix { inherit nimLibp2p system; };
  crate = import ./crate.nix { inherit pkgs logosSdkRust libp2p root; };
  libFiles = [
    ../config.nims
    ../nimble.lock
    ../membership_allocation_module.cddl
    ../membership_allocation_module_configuration.cddl
    ../lez_rln_module.cddl
    ../tools
    ../rust/src/generated
  ];
  libSrc = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions libFiles;
  };
  testSrc = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions (libFiles ++ [ ../tests ]);
  };
  module = import ./module.nix {
    inherit
      pkgs
      logosSdkCommon
      logosSdk
      logosCore
      logosSdkRust
      crate
      libSrc
      testSrc
      ;
  };
in
{
  packages = {
    membership-allocation-module = module.package;
    default = module.package;
    membership-allocation-crate = crate;
    libp2p-cbind = libp2p;
  };
  checks = module.checks // {
    membership-allocation-crate = crate;
  };
}
