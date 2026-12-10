# spectra-connect: the connect service and its CLI; usable without Spectra.
# It talks to kdeconnectd, which comes from the system (services.kdeconnect
# or programs.kdeconnect), not from this package.
{
    lib,
    stdenvNoCC,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-connect";
    version = (lib.importTOML ../crates/connect-service/Cargo.toml).package.version;

    dontUnpack = true;
    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-connect $out/bin/spectra-connect
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Connect: your phone or another device on the desktop through KDE Connect (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-connect";
    };
}
