# spectra-connect: the connect service, its CLI and the Connect window; usable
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
    pname = "spectra-connect";
    version = (lib.importTOML ../crates/connect-service/Cargo.toml).package.version;

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [../shell ../links.txt];
    };

    nativeBuildInputs = [makeWrapper copyDesktopItems];
    dontWrapQtApps = true;

    desktopItems = [
        (makeDesktopItem {
            name = "spectra-connect";
            desktopName = "Spectra Connect";
            genericName = "KDE Connect";
            comment = "Your phones, tablets and computers through KDE Connect: messages, files, pairing";
            exec = "spectra-connect app open";
            icon = "devices";
            categories = ["Network" "Chat"];
            startupWMClass = "spectra-connect"; # the app's app id
        })
    ];

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-connect $out/bin/spectra-connect
        mkdir -p $out/share/spectra-connect
        # The window and the kit it links to (core, blocks, motion, Look, fonts) as files.
        ${spectra-qml-kit.linkIn} shell
        cp -rL shell $out/share/spectra-connect/shell
        chmod -R u+w $out/share/spectra-connect/shell
        wrapProgram $out/bin/spectra-connect \
          --set-default SPECTRA_QS ${quickshell}/bin/qs \
          --set-default SPECTRA_CONNECT $out/bin/spectra-connect \
          --set-default SPECTRA_CONNECT_SHELL_DIR $out/share/spectra-connect/shell
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Connect: your phone or another device on the desktop through KDE Connect, with the Connect window (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-connect";
    };
}
