pkgs:
with pkgs; [
    dbus
    xvfb # the app tests render on a private X server
    nodejs # the Electron loader's checks
    lessc # the zen-web target's tests
    fish # the fish hook's test
    coreutils
]
