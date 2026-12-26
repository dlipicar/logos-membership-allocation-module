{
  description = "membership_allocation_module: RLN membership allocation server as a Logos Core Rust SDK module";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/84caacca556b7c3c7e0728796b6e78b8103cf553";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/f817819f9958d60aefd76e57da3ff51fffc0cf2b";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/743810af7a56c50796643c5e0cfd223fcb0ca0b5";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/24921106bbaeccf0a1e8d989848e62826a3cbcf8";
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
