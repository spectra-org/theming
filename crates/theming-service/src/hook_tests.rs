//! The fish hook in a real fish (skipped when there is none): your colours
//! and `STARSHIP_CONFIG` before, Spectra's while its files exist, yours again
//! at the next prompt after they are gone (116 rule 3, "fish restores at the
//! next prompt").

use std::path::Path;
use std::process::Command;

use spectra_theming_core::render::render;
use spectra_theming_core::targets::builtin;

use crate::engine::tests::spectra_theme;

const SCRIPT: &str = r#"
set -g fish_color_normal cad3f5 --theme=fish
set -g fish_color_selection f5bde6 --background=5b6078 --theme=fish
set -e fish_color_host_remote
set -gx STARSHIP_CONFIG $HOME/.config/starship.toml
source $argv[1]
function show
    echo "$argv[1] normal=$fish_color_normal sel=$fish_color_selection remote=$(set -q fish_color_host_remote; and echo set; or echo unset) starship=$STARSHIP_CONFIG"
end
emit fish_prompt; show none
cat $argv[2] >$XDG_STATE_HOME/spectra/theming/fish.fish
cat $argv[3] >$XDG_STATE_HOME/spectra/theming/starship.toml
emit fish_prompt; show on
emit fish_prompt; show again
rm $XDG_STATE_HOME/spectra/theming/fish.fish $XDG_STATE_HOME/spectra/theming/starship.toml
emit fish_prompt; show off
set -q __spectra_theming_saved; and echo leftover
true
"#;

fn have(prog: &str) -> bool {
    Command::new(prog).arg("--version").output().is_ok()
}

#[test]
fn fish_follows_and_restores_at_the_next_prompt() {
    if !have("fish") {
        eprintln!("no fish on PATH: skipped");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    let state = home.join("state");
    std::fs::create_dir_all(state.join("spectra/theming")).unwrap();
    let theme = spectra_theme("#ff8800");
    let fish = home.join("fish.fish");
    std::fs::write(
        &fish,
        render(&builtin("fish").unwrap().template, &theme).unwrap(),
    )
    .unwrap();
    let starship = home.join("starship.toml");
    std::fs::write(&starship, "palette = \"spectra\"\n").unwrap();
    let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../hooks/theming.fish");
    let script = home.join("t.fish");
    std::fs::write(&script, SCRIPT).unwrap();

    let out = Command::new("fish")
        .arg("--no-config")
        .arg(&script)
        .args([&hook, &fish, &starship])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("XDG_STATE_HOME", &state)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = text.lines().collect();
    let home = home.display();
    let state = state.display();
    let yours = format!(
        "normal=cad3f5 --theme=fish sel=f5bde6 --background=5b6078 --theme=fish remote=unset starship={home}/.config/starship.toml"
    );
    assert_eq!(lines[0], format!("none {yours}"));
    assert_eq!(
        lines[1],
        format!(
            "on normal=cad3f5 sel=c6a0f6 --background=494d64 remote=set starship={state}/spectra/theming/starship.toml"
        )
    );
    assert_eq!(lines[2], lines[1].replacen("on", "again", 1));
    assert_eq!(lines[3], format!("off {yours}"));
    assert_eq!(lines.len(), 4, "nothing of theming left: {text}");
}
