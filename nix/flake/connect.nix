{
    # The connect app: service, CLI and the messages window; its home-manager
    # module (with or without the shell's); the window's model probe in qs.
    # The docs site's page of this app (spectra-org.github.io, 147).
    flake.lib.docs.fragments.connect = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-connect = default;
    };
    perSystem = {
        config,
        inputs',
        lib,
        pkgs,
        ...
    }: let
        kit = inputs'.kit.packages.spectra-qml-kit;
        tree = pkgs.callPackage ../linked.nix {spectra-qml-kit = kit;} (lib.fileset.toSource {
            root = ../..;
            fileset = lib.fileset.unions [../../shell ../../tools/messages-test ../../links.txt];
        });
    in {
        packages.spectra-connect = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
            spectra-qml-kit = kit;
        };
        checks.messages-test =
            pkgs.runCommand "messages-test" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = [];};
            } ''
                export HOME=$TMPDIR
                bash ${tree}/tools/messages-test/run.sh
                touch $out
            '';
    };
}
