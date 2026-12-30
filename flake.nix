{
  description = "Stenography systems for qlover";

  inputs.qlover.url = "github:toyboot4e/qlover";

  outputs =
    { self, qlover }:
    let
      inherit (qlover.inputs) nixpkgs;
      forAllSystems = nixpkgs.lib.genAttrs (builtins.attrNames qlover.packages);
      files = nixpkgs.lib.fileset.toSource {
        root = ./.;
        fileset = nixpkgs.lib.fileset.unions [
          ./english
          ./lapwing
          ./pinchord
          ./plugin.toml
        ];
      };
      # The commits are those of `plugin.toml`, as `qlover plugin fetch` gets them.
      sources = builtins.mapAttrs (
        _: source:
        builtins.fetchGit {
          url = source.git;
          inherit (source) rev;
          allRefs = true;
          # Other servers may not send a single commit.
          shallow = nixpkgs.lib.hasPrefix "https://github.com/" source.git;
        }
      ) (builtins.fromTOML (builtins.readFile ./plugin.toml)).sources;

      # The systems stay files of their own, which qlover reads at run time.
      withSystems =
        system: name:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          package = qlover.packages.${system}.${name};
          plugin = pkgs.runCommand "qlover-defaults" { } ''
            mkdir -p $out/sources
            ln -s ${files}/* $out
            ${nixpkgs.lib.concatStrings (
              nixpkgs.lib.mapAttrsToList (name: source: "ln -s ${source} $out/sources/${name}\n") sources
            )}
          '';
          plugins = pkgs.linkFarm "qlover-plugins" { qlover-defaults = plugin; };
        in
        pkgs.runCommand "${name}-with-systems"
          {
            nativeBuildInputs = [ pkgs.makeWrapper ];
            meta = { inherit (package.meta) description mainProgram; };
          }
          ''
            makeWrapper ${package}/bin/qlover $out/bin/qlover --set-default QLOVER_PLUGINS ${plugins}
          '';
    in
    {
      packages = forAllSystems (system: {
        default = self.packages.${system}.qlover;
        qlover = withSystems system "qlover";
        qlover-tui = withSystems system "qlover-tui";
        qlover-gui = self.packages.${system}.qlover;
      });

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShellNoCC {
            packages = with pkgs; [
              actionlint
              hk
              nixfmt
              rumdl
              rustfmt
              tombi
            ];
            shellHook = ''
              if git rev-parse --git-dir >/dev/null 2>&1; then
                hk install --quiet >/dev/null
              fi
            '';
          };
        }
      );

      checks = forAllSystems (system: {
        doctor = nixpkgs.legacyPackages.${system}.runCommand "doctor" { } ''
          ${self.packages.${system}.qlover-tui}/bin/qlover --config ${./tests/doctor.toml} doctor | tee $out
        '';
      });
    };
}
