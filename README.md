<img src="assets/icon.svg" width="64" height="64" alt="">

# Omarchy Themes for Sunbird

Keep Discord Phoenix in sync with the current Omarchy palette on Linux. Changing
themes in Omarchy updates Discord's backgrounds, accents, text, borders, and
selection colors while the client is running.

## Install

Use an Omarchy version with `omarchy theme color --all` and `theme-set.d`
hooks, a [Sunbird](https://github.com/sunbird-tools/sunbird) build with desktop
theme support, and stable Rust with rustup. Run these commands from the project
directory as your desktop user.

```sh
rustup target add wasm32-unknown-unknown
./install.sh
```

Fully quit and reopen Discord Phoenix once. If **Desktop Themes** is installed,
leave its preset set to **Off** to avoid competing selections. Switch themes
as usual in Omarchy. Sunbird should pick up the change within a second or two.

To resume sync after selecting a different theme in Discord, open
**Settings → Sunbird → Plugins → omarchy-themes → Reapply Omarchy**.
To regenerate the theme manually, run `~/.local/bin/sunbird-omarchy-sync`.

## How it works

The Rust WebAssembly plugin uses the [Sunbird appearance API](https://github.com/sunbird-tools/sunbird/blob/836e0fd0b1f9fcd0f60eaea05a55f3182291bada/wit/appearance.wit)
to apply `omarchy.theme.css` and keep the theme active. Sunbird watches the file.
The plugin requests no permission grants.

Omarchy runs hooks through Bash. The two-line `sunbird-omarchy` hook starts
a native Rust helper that reads Omarchy's resolved colors and atomically
replaces the CSS only when the palette changes. Invalid or missing required
colors leave the previous theme intact. No additional service runs between
changes. Sync follows Omarchy theme events, so use `omarchy theme refresh`
after editing a theme by hand.

Sunbird's default Linux data directory is
`~/.local/share/discord-phoenix/sunbird`. The helper respects `PHOENIX_HOME`,
`LIBDISCORD_DATA_DIR`, and `XDG_DATA_HOME`, in that order. For custom paths,
make sure the installer and the Omarchy hook inherit the same environment as
Discord. Run `~/.local/bin/sunbird-omarchy-sync --sunbird-home` to check.

## Development

```sh
cargo test --locked
./build.sh
```

The build produces `target/omarchy-themes.wasm` and
`target/release/sunbird-omarchy-sync`. The packer wraps the Rust module in
a validated WebAssembly component using `wit-component`. The SDK is pinned to
the Sunbird revision used by the tested Discord Phoenix 2.0.101652 package.
Installing the WebAssembly file alone does not install the Omarchy hook.

## Remove

Disable **omarchy-themes** in Sunbird first so it releases its active theme.
Then remove the four installed files. The installer refuses to overwrite a
different plugin, helper, or hook, so these steps also work before upgrading.

```sh
sunbird=$(~/.local/bin/sunbird-omarchy-sync --sunbird-home) && \
  rm -f -- "$sunbird/plugins/omarchy-themes.wasm" \
           "$sunbird/themes/omarchy.theme.css" \
           ~/.config/omarchy/hooks/theme-set.d/sunbird-omarchy \
           ~/.local/bin/sunbird-omarchy-sync
```
