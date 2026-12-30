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
              hk
              nixfmt
              rumdl
              rustfmt
              tombi
              treefmt
            ];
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
