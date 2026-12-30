{
  description = "Development shell of the stenography systems for qlover";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { nixpkgs, ... }:
    {
      devShells = nixpkgs.lib.genAttrs nixpkgs.lib.systems.flakeExposed (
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
    };
}
