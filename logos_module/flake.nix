{
  description = "membership_allocation_module: RLN membership allocation server as a Logos Core Rust SDK module";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/c38d1503e55884950caa6f3179025ba713ceba78";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/94f9b51d386a643eddf3bb21e02c68749eff07f4";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/2a7994a6f2f0731891ff75cbc48d6e01d647edf9";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/81364561e3e7f023eb200518719ea834b370c185";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/95a4dfdb97e6a759b0fbe6dc437478e25f92b935";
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
