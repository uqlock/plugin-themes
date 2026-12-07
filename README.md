<p align="center"><img src="package/icon.png" width="96" height="96" alt=""></p>

# Theme Pack

Five themes for [Nyzuri Browser](https://github.com/uqlock/browser), each with a light
and a dark variant. "Light or dark" in Settings, Appearance chooses the variant.

| Theme | Character | Accent (dark / light) |
|---|---|---|
| Dune | Warm sand and amber, soft corners | `#e3a04f` / `#a35d17` |
| Abyss | Near-black with teal, deep glass | `#38c2b0` / `#0c7a6e` |
| Plum | Violet, round corners, a little bounce | `#b08af0` / `#7044c0` |
| Graphite | Neutral grey, square corners, no glass, light shadows | `#93a6c0` / `#465870` |
| Solstice | Blue-green and cream, after the Solarized palette | `#3a9ee0` / `#1f72ad` |

Every theme passes the browser's own rules in both variants: body text at least 4.5:1
against the window and the panels, secondary text 3:1, accents and status colours 3:1,
and errors, warnings and successes in their own hues. The accent, density, corners and
glass controls in Settings still apply over these themes, and "High contrast when the
system asks" still wins.

## Privacy

This package only contributes themes. It has no code and asks for no permission: it
cannot run anything or read anything, and its install card says so.

## Install

From the official marketplace: Settings, Plugins, Marketplaces, Official, Theme Pack.
Then choose a theme in Settings, Appearance, Themes.

## Development

The package is the `package/` directory: `plugin.json`, the icon and one `theme.json`
per theme ([the format](https://github.com/uqlock/browser/blob/main/docs/themes.md)).
There is nothing to build.

```sh
cargo run --locked --manifest-path tools/check/Cargo.toml -- package   # the browser's theme rules
devkit check package                                                    # the package's rules
devkit pack package                                                     # com.uqlock.themes-<version>.nlplugin
```

`tools/check` reads each theme with the theme crate of
[uqlock/commons](https://github.com/uqlock/commons), the code the browser checks themes
with, and refuses a theme whose id is not under the plugin's. `devkit check` does not
check themes yet. Needs Rust through `rustup` (the toolchain in `rust-toolchain.toml` is
selected automatically) and [devkit](https://github.com/uqlock/devkit).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
