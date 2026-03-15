{
  description = "ESP32 Rust timetable display";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # Pinned for libxml2 with soname .so.2 (needed by ESP-IDF's pre-built esp-clang)
    nixpkgs-stable.url = "github:NixOS/nixpkgs/nixos-24.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      nixpkgs-stable,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        pkgs-stable = import nixpkgs-stable { inherit system; };

        # ESP-IDF's pre-built esp-clang (LLVM 16) links against libxml2.so.2,
        # but nixpkgs unstable ships libxml2 2.15+ with soname .so.16.
        libxml2-compat = pkgs-stable.libxml2;

        # Libraries needed by ESP-IDF pre-built tools via nix-ld
        espLibPath = pkgs.lib.makeLibraryPath [
          libxml2-compat
          pkgs.zlib
          pkgs.stdenv.cc.cc.lib
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # ESP-IDF build dependencies
            cmake
            ninja
            python3
            python3Packages.pip
            python3Packages.virtualenv

            # General build tools
            gcc
            pkg-config
            openssl

            # For ldproxy / espflash
            libudev-zero
            udev

          ];

          shellHook = ''
            # Source ESP Rust toolchain if installed
            if [ -f "$HOME/export-esp.sh" ]; then
              . "$HOME/export-esp.sh"
            fi

            export PATH="$HOME/.cargo/bin:$PATH"

            # Provide libraries for ESP-IDF pre-built binaries.
            # NIX_LD_LIBRARY_PATH is read by nix-ld (requires programs.nix-ld.enable = true
            # in NixOS configuration, or use the nixosModule from this flake).
            # LD_LIBRARY_PATH is the fallback for non-nix-ld systems.
            # Append rather than replace so system libraries remain accessible.
            export NIX_LD_LIBRARY_PATH="${espLibPath}''${NIX_LD_LIBRARY_PATH:+:$NIX_LD_LIBRARY_PATH}"
            export LD_LIBRARY_PATH="${espLibPath}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          '';


        };
      }
    )
    // {
      # NixOS module: add to your configuration.nix imports to enable nix-ld
      # with the libraries required by ESP-IDF pre-built binaries.
      #
      # Usage in flake-based NixOS config:
      #   inputs.esp-timetable.url = "path:/path/to/this/repo";
      #   nixosConfigurations.host.modules = [ inputs.esp-timetable.nixosModules.default ];
      nixosModules.default =
        { pkgs, ... }:
        let
          # Pull stable libxml2 for the correct soname
          pkgs-stable = import nixpkgs-stable { inherit (pkgs) system; };
        in
        {
          programs.nix-ld.enable = true;
          programs.nix-ld.libraries = [
            pkgs-stable.libxml2 # libxml2.so.2 — required by esp-clang 16
            pkgs.zlib
            pkgs.stdenv.cc.cc.lib
          ];
        };
    };
}
