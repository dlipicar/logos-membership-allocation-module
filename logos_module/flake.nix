{
  description = "membership_allocation_module: RLN membership allocation server as a Logos Core Rust SDK module";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/406404b2442c601f495c6908839e8cdb61cf2ad0";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/37bd4824371479a70c773d6f338c8cb62cb48574";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/76962c383d7555be708ea2fc34e9b285145c024d";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/404e590af35dd81240d55c31a39b5ac7fb710257";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/ef620a72f06394bb8e961db572b609a9fa9bfc70";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logosd-nim.follows = "logosd-nim";
    };
    nim-libp2p.url = "github:vacp2p/nim-libp2p/e111fe4847c7789e3ed3d6cc123bdac5e11ce525";
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      logos-sdk-common,
      logos-sdk-nim,
      logos-core-nim,
      logosd-nim,
      logos-sdk-rust,
      nim-libp2p,
    }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      outputsFor =
        system:
        import ./nix/outputs.nix {
          inherit system;
          logosSdkCommon = logos-sdk-common;
          logosSdk = logos-sdk-nim;
          logosCore = logos-core-nim;
          logosdNim = logosd-nim;
          logosSdkRust = logos-sdk-rust;
          nimLibp2p = nim-libp2p;
          pkgs = import nixpkgs {
            inherit system;
            overlays = [
              (import "${logos-sdk-common}/nix/nim-overlay.nix")
              logos-sdk-rust.inputs.rust-overlay.overlays.default
            ];
          };
          root = ./..;
        };
    in
    {
      packages = lib.genAttrs systems (system: (outputsFor system).packages);
      checks = lib.genAttrs systems (system: (outputsFor system).checks);
    };
}
