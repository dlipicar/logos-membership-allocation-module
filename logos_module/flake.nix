{
  description = "membership_allocation_module: RLN membership allocation server as a Logos Core Rust SDK module";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/cef76dbea36646ac9cb585e67a00b587f967b336";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/9226c7aa24e296728bb3f3dcec15f20389a7c86e";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/f1f4a70028a7437799f957b1b5720422062f7bb6";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/2857cba2e570580e6b38a216ec0b5c4e5448f9bf";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/7798d35864812e618281b24fb41156e09ac77e49";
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
