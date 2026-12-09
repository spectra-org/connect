# spectra-phone: the phone service, its CLI and the messages window; usable
# without Spectra. It talks to kdeconnectd, which comes from the system
# (services.kdeconnect or programs.kdeconnect), not from this package.
{
    lib,
    stdenvNoCC,
    makeWrapper,
    makeDesktopItem,
    copyDesktopItems,
    quickshell,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
    spectra-qml-kit ? callPackage ((import ./sources.nix).kit + "/qml/nix/package.nix") {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-phone";
    version = (lib.importTOML ../crates/phone-service/Cargo.toml).package.version;

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [../shell ../links.txt];
    };

    nativeBuildInputs = [makeWrapper copyDesktopItems];
    dontWrapQtApps = true;

    desktopItems = [
        (makeDesktopItem {
            name = "spectra-phone";
            desktopName = "Spectra Messages";
            genericName = "SMS";
            comment = "Your phone's text messages, through KDE Connect";
            exec = "spectra-phone messages";
            icon = "smartphone";
            categories = ["Network" "Chat"];
            startupWMClass = "spectra-phone"; # the app's app id
        })
    ];

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-phone $out/bin/spectra-phone
        mkdir -p $out/share/spectra-phone
        # The window and the kit it links to (core, blocks, motion, Look, fonts) as files.
        ${spectra-qml-kit.linkIn} shell
        cp -rL shell $out/share/spectra-phone/shell
        chmod -R u+w $out/share/spectra-phone/shell
        wrapProgram $out/bin/spectra-phone \
          --set-default SPECTRA_QS ${quickshell}/bin/qs \
          --set-default SPECTRA_PHONE $out/bin/spectra-phone \
          --set-default SPECTRA_PHONE_SHELL_DIR $out/share/spectra-phone/shell
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Phone: your phone on the desktop through KDE Connect, with a messages window (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-phone";
    };
}
