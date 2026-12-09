# spectra-phone: the phone service and its CLI; usable without Spectra.
# It talks to kdeconnectd, which comes from the system (services.kdeconnect
# or programs.kdeconnect), not from this package.
{
    lib,
    stdenvNoCC,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-phone";
    version = (lib.importTOML ../crates/phone-service/Cargo.toml).package.version;

    dontUnpack = true;
    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-phone $out/bin/spectra-phone
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Phone: your phone on the desktop through KDE Connect (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-phone";
    };
}
