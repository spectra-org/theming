# spectra-theming: other apps follow Spectra's colours.
{
    lib,
    stdenvNoCC,
    makeWrapper,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-theming";
    version = (lib.importTOML ../crates/theming-service/Cargo.toml).package.version;

    dontUnpack = true;
    nativeBuildInputs = [makeWrapper];
    dontConfigure = true;
    dontBuild = true;
    # No PATH of its own: the reload commands (tmux, hyprctl) are the session's,
    # so they reach the same servers your apps run under.
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-theming $out/bin/spectra-theming
        wrapProgram $out/bin/spectra-theming --set-default SPECTRA_THEMING $out/bin/spectra-theming
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra theming: kitty, btop, tmux, Hyprland, Vesktop, fish, Neovim, starship, Obsidian, GTK, Zen, Signal, Element, Prism Launcher and qutebrowser follow Spectra's colours live, fully revertable";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-theming";
    };
}
