{
  inputs = {
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
    nixpkgs.url = "nixpkgs/nixos-unstable";
  };

  outputs =
    {
      self,
      fenix,
      flake-utils,
      nixpkgs,
    }:
    flake-utils.lib.eachDefaultSystem (system: {
      packages.default =
        let
          toolchain = fenix.packages.${system}.stable.toolchain;
          pkgs = nixpkgs.legacyPackages.${system};
        in

        (pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        }).buildRustPackage
          {
            pname = "advent-of-code=2025e";
            version = "0.1.0";

            src = ./.;

            cargoLock.lockFile = ./Cargo.lock;
            buildInputs = with pkgs; [ openssl ];
            nativeBuildInputs = with pkgs; [
              pkg-config
              pkgs.llvmPackages.bintools
            ];
          };
    });
}
