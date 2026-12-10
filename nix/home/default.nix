# programs.spectra.connect: the connect app, with or without the shell. It needs
# kdeconnectd running in the session: NixOS `programs.kdeconnect.enable`
# (opens its ports) or home-manager `services.kdeconnect.enable`.
{
    config,
    lib,
    ...
}: let
    app = import ((import ../sources.nix).kit + "/nix/modules/lib/app.nix") {
        name = "connect";
        file = "connect.toml";
        package = ../package.nix;
        options = ../options/generated/connect.nix;
        example = ''{ device = "Pixel"; }'';
        what = ''
            the connect app: spectra-connect, a client of KDE Connect's kdeconnectd
            (with or without the shell)'';
        unit = cfg: {
            description = "Spectra connect service (KDE Connect)";
            exec = "${cfg.package}/bin/spectra-connect serve";
        };
    };
    cfg = config.programs.spectra.connect;
in {
    imports = [app];
    config = lib.mkIf (cfg.enable && config.programs.spectra.advanced.services.manage) {
        # After kdeconnectd's own unit when home-manager runs it.
        systemd.user.services.spectra-connect.Unit.After = lib.mkIf (config.services.kdeconnect.enable or false) ["kdeconnect.service"];
    };
}
