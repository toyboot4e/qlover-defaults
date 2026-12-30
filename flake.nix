{
  description = "Stenography systems for qlover";

  inputs.qlover.url = "github:toyboot4e/qlover";

  outputs =
    { self, qlover }:
    let
      inherit (qlover.inputs) nixpkgs;
      forAllSystems = nixpkgs.lib.genAttrs (builtins.attrNames qlover.packages);
      # The systems stay files of their own, which qlover reads at run time.
      plugin =
        system:
        qlover.lib.mkPlugin {
          pkgs = nixpkgs.legacyPackages.${system};
          name = "qlover-defaults";
          src = nixpkgs.lib.fileset.toSource {
            root = ./.;
            fileset = nixpkgs.lib.fileset.unions [
              ./english
              ./lapwing
              ./pinchord
              ./plugin.toml
            ];
          };
        };

      withSystems =
        system: name:
        qlover.packages.${system}.${name}.withPlugins {
          qlover-defaults = self.packages.${system}.plugin;
        };
    in
    {
      packages = forAllSystems (system: {
        default = self.packages.${system}.qlover;
        plugin = plugin system;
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
