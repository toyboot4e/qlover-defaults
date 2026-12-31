{
  description = "Development shell of the stenography systems for qlover";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { self, nixpkgs }:
    let
      forAllSystems = nixpkgs.lib.genAttrs nixpkgs.lib.systems.flakeExposed;
    in
    {
      # `treefmt.toml` works without Nix too. This adds the formatters.
      formatter = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        pkgs.treefmt.withConfig {
          configFile = ./treefmt.toml;
          runtimeInputs = with pkgs; [
            nixfmt
            rumdl
            rustfmt
            tombi
          ];
        }
      );

      checks = forAllSystems (system: {
        treefmt = self.formatter.${system}.check self;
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
              gh-actions-lock
              hk
              just
              nixfmt
              rumdl
              rustfmt
              tombi
              treefmt
              zizmor
            ];
            # Runs Plover for the tests that compare the systems with it.
            PLOVER_STROKE_PYTHON = pkgs.lib.getExe (pkgs.python3.withPackages (ps: [ ps.plover-stroke ]));
            shellHook = ''
              if git rev-parse --git-dir >/dev/null 2>&1; then
                hk install --quiet >/dev/null
              fi
            '';
          };
        }
      );
    };
}
