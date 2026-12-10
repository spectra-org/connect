{
    # The connect app: service and CLI; its home-manager module (with or
    # without the shell's). The docs site's page of this app (spectra-org.github.io, 147).
    flake.lib.docs.fragments.connect = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-connect = default;
    };
    perSystem = {
        config,
        pkgs,
        ...
    }: {
        packages.spectra-connect = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
        };
    };
}
