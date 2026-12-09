{
    # The phone app: service and CLI; its home-manager module (with or
    # without the shell's). The docs site's page of this app (spectra-org.github.io, 147).
    flake.lib.docs.fragments.phone = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-phone = default;
    };
    perSystem = {
        config,
        pkgs,
        ...
    }: {
        packages.spectra-phone = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
        };
    };
}
