{
  description = "Jaywalk, a native Git and Jujutsu diff viewer";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { nixpkgs, ... }:
    {
      packages = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          inherit (pkgs) lib;
          manifest = lib.importTOML ./Cargo.toml;
          jaywalk = pkgs.rustPlatform.buildRustPackage {
            pname = "jaywalk";
            version = manifest.package.version or "0.0.0";
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "--bins" ];
            dontUseCmakeConfigure = true;

            nativeBuildInputs = with pkgs; [
              cmake
              makeWrapper
              pkg-config
              rustPlatform.bindgenHook
            ];
            buildInputs = with pkgs; [
              dbus
              fontconfig
              libxcb
              libx11
              libxkbcommon
              openssl
              vulkan-loader
              wayland
              zstd
            ];

            # The app test suite runs separately from the installable package.
            doCheck = false;
            postInstall = ''
              install -Dm644 packaging/linux/io.github.sorahn.jaywalk.desktop \
                "$out/share/applications/io.github.sorahn.jaywalk.desktop"
              install -Dm644 packaging/linux/io.github.sorahn.jaywalk.svg \
                "$out/share/icons/hicolor/scalable/apps/io.github.sorahn.jaywalk.svg"

              # GPUI loads these libraries at runtime. Retain the host's driver
              # configuration and let user-supplied Git or jj take precedence.
              wrapProgram "$out/bin/jaywalk" \
                --suffix LD_LIBRARY_PATH : ${lib.makeLibraryPath [ pkgs.vulkan-loader pkgs.wayland ]} \
                --suffix PATH : ${lib.makeBinPath [ pkgs.git pkgs.jujutsu pkgs.xdg-utils ]}
            '';

            doInstallCheck = true;
            installCheckPhase = ''
              runHook preInstallCheck
              "$out/bin/jaywalk" --version
              "$out/bin/jw" --version
              runHook postInstallCheck
            '';

            meta = {
              description = "Native Git and Jujutsu diff viewer";
              homepage = "https://github.com/sorahn/jaywalk";
              license = lib.licenses.gpl3Only;
              mainProgram = "jaywalk";
              platforms = [ "x86_64-linux" "aarch64-linux" ];
            };
          };
        in
        {
          inherit jaywalk;
          default = jaywalk;
        }
      );
    };
}
