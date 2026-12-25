# Third-party code

Spectra theming is GPL-3.0-only (`LICENSE`). A few files contain or derive from code under other licences, listed here with their notices.

Rust crates and other build inputs come with their own licences through Cargo and Nix and are not vendored here.

## MIT

Each piece below is under the MIT licence; its copyright line is given with it, the licence text follows once at the end of this section.

| Piece | Used in | Copyright |
| --- | --- | --- |
| [Stylix](https://github.com/nix-community/stylix): `Base16Kvantum`, zen-browser, btop and gtk.css targets | `crates/theming-core/src/templates/kvantum/Spectra.svg`, `kvantum/Spectra.kvconfig`, `zen.css`, `btop.theme`, `gtk.css`; `crates/theming-core/src/kvantum.rs` | Copyright (c) 2020-2026 Daniel Thwaites and the Stylix contributors |
| [catppuccin/discord](https://github.com/catppuccin/discord): the variable list | `crates/theming-core/src/templates/vesktop.css` | Copyright (c) 2022 Catppuccin |
| [catppuccin/palette](https://github.com/catppuccin/palette): the Macchiato colours | `crates/theming-core/src/web/palette.rs`, the default scheme | Copyright (c) 2021 Catppuccin |
| [catppuccin/userstyles](https://github.com/catppuccin/userstyles): fetched at build time (pinned), compiled into the `zen-web` styles | `nix/userstyles.nix`, `crates/theming-core/src/web.rs` | Copyright (c) 2021 Catppuccin |
| [CalfMoon/signal-desktop](https://github.com/CalfMoon/signal-desktop): the Catppuccin theme for Signal | `crates/theming-core/src/templates/signal.css` | Copyright (c) 2021 Catppuccin |
| [tinted-theming/tinted-terminal](https://github.com/tinted-theming/tinted-terminal): the kitty base16 mapping | `crates/theming-core/src/templates/kitty.conf` | Copyright (c) 2024 Tinted Theming (https://github.com/tinted-theming) |

```
MIT License

Copyright (c) <year> <copyright holders, as in the table above>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Read at runtime, not included

| Piece | Licence | Used by |
| --- | --- | --- |
| [catppuccin/cursors](https://github.com/catppuccin/cursors) (shapes from [Volantes Cursors](https://github.com/varlesh/volantes-cursors), Copyright (c) Catppuccin, varlesh): the `cursor` target's default source, from nixpkgs' `catppuccin-cursors` through Stylix | GPL-2.0 | `crates/theming-service/src/cursor/` reads its `cursors_scalable` SVGs and writes them recoloured into `$XDG_STATE_HOME/spectra/theming/share/icons/spectra-cursor-{a,b}`: a derivative that stays on your machine. `crates/theming-core/src/cursor.rs` names its colours (Catppuccin's palette, MIT above). |
