# Builds vacp2p/nim-libp2p's `cbind` static library with runtime chronicles filtering
# (matching upstream root flake.nix) and PIC codegen on Linux so liblibp2p.a links cleanly
# into the Rust cdylib without TEXTREL.
{
  nimLibp2p,
  system,
}:
let
  isLinux = builtins.match ".*-linux" system != null;
  picFlag = if isLinux then " --passC:-fPIC" else "";
in
nimLibp2p.packages.${system}.cbind.overrideAttrs (old: {
  buildPhase = builtins.replaceStrings
    [ "--threads:on --opt:size --noMain --mm:refc --d:metrics" ]
    [ "--threads:on --opt:size --noMain --mm:refc --d:metrics -d:chronicles_runtime_filtering=on${picFlag}" ]
    old.buildPhase;
})
