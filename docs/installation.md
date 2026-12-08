# Installation

Zenith runs on any Wayland compositor that implements `wlr-layer-shell`. Hyprland is the most-tested target; Sway is what the benchmark harness and CI run on. GNOME and KDE are not supported.

## Arch Linux (AUR)

Three packages, pick one:

```sh
paru -S zenith-bar-bin  # prebuilt binary: installs in seconds, no Rust needed
paru -S zenith-bar      # builds the latest release from source (several minutes, pulls in cargo)
paru -S zenith-bar-git  # builds the latest main from source (for testing unreleased changes)
```

All three install the same single binary, `/usr/bin/zenith-bar`, and conflict with each other, so switching is just installing another one. `zenith-bar-bin` repackages the `zenith-bar-<version>-x86_64.tar.gz` attached to each [GitHub Release](https://github.com/CPT-Dawn/Zenith/releases), built in an Arch container by the release workflow. To check a tarball came from that workflow:

```sh
gh attestation verify zenith-bar-2.2.0-x86_64.tar.gz --repo CPT-Dawn/Zenith
```

The tarball also works on other glibc distributions that have GTK 4.22+ and gtk4-layer-shell: extract it and copy `zenith-bar` onto your `PATH`.

## From source

You need:

| Dependency | Version | Arch | Debian/Ubuntu | Fedora |
|---|---|---|---|---|
| GTK 4 | 4.22 or newer | `gtk4` | `libgtk-4-dev` | `gtk4-devel` |
| gtk4-layer-shell | 1.3 or newer | `gtk4-layer-shell` | `libgtk4-layer-shell-dev` | `gtk4-layer-shell-devel` |
| Rust toolchain | 1.97 or newer (edition 2024) | `rust` or `rustup` | [rustup](https://rustup.rs) | [rustup](https://rustup.rs) |

GTK 4.22 is recent: if your distribution ships an older GTK, Zenith won't build there yet. The package names above are the usual ones; check your distribution if one is missing.

```sh
git clone https://github.com/CPT-Dawn/Zenith.git
cd Zenith
cargo build --release --locked
sudo install -Dm755 target/release/zenith-bar /usr/local/bin/zenith-bar
```

Run `cargo test` first if you want to check the build on your machine.

### Fonts and icons

- **Text** uses [Inter](https://rsms.me/inter/) when it is installed (`ttf-inter` on Arch), and falls back to your system sans-serif otherwise.
- **Icons** are compiled into the binary as symbolic SVGs, so no Nerd Font is needed. Nerd Font glyphs still work inside format strings if you have one.

## First run

```sh
zenith-bar                         # runs with the default look; no config file needed
zenith-bar init --preset bloom     # or minimal, classic; or no --preset for a commented starter
zenith-bar check                   # validate after editing
```

Config and style live in `~/.config/zenith-bar/` and reload on save. See [configuration](configuration.md) for every key.

Only one Zenith runs per session: launching it again does nothing while one is running.

## Compositor notes

The layer-shell namespace is `zenith-bar`. Use it in any compositor rule that matches layers.

### Hyprland

With a Lua config (`~/.config/hypr/hyprland.lua`):

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd("zenith-bar")
end)

-- Smoked glass: blur what's behind the bar, but not the transparent gap around it.
hl.layer_rule({
    name         = "zenith-bar-blur",
    match        = { namespace = "^zenith-bar$" },
    blur         = true,
    ignore_alpha = 0.3,
})
```

This is the setup the README screenshots were taken with (Hyprland 0.57). To try the blur without reloading, pass the `hl.layer_rule` call to `hyprctl eval`.

With a classic `~/.config/hypr/hyprland.conf`:

```ini
exec-once = zenith-bar

# Smoked glass: blur what's behind the bar, but not the transparent gap around it.
layerrule = blur on, match:namespace zenith-bar
layerrule = ignore_alpha 0.3, match:namespace zenith-bar
```

On Hyprland older than 0.53, the layer rules are written the old way:

```ini
layerrule = blur, zenith-bar
layerrule = ignorealpha 0.3, zenith-bar
```

### Sway

In `~/.config/sway/config`:

```text
exec zenith-bar
```

Remove or comment out the `bar { … }` block so swaybar doesn't draw a second bar. Plain Sway doesn't blur layers, so the glass themes show the wallpaper through a tint rather than a blur. For a solid bar, use the `minimal` preset or set `[theme] surface_opacity = 1`.

### niri, river and other wlroots-style compositors

Zenith only needs `wlr-layer-shell`, so it should work anywhere that protocol is implemented. Start it the way your compositor starts any program at login:

- **niri**: `spawn-at-startup "zenith-bar"` in `~/.config/niri/config.kdl`
- **river**: `zenith-bar &` in your `init` script

Without compositor blur, the same advice as for Sway applies: the glass is tinted, not blurred. If something looks wrong on your compositor, please [open an issue](https://github.com/CPT-Dawn/Zenith/issues/new/choose) with its name and version.

## Logs

Zenith logs warnings only, to stderr. For more detail:

```sh
ZENITH_BAR_LOG=debug zenith-bar
```

## Renderer

Zenith draws with GTK's `cairo` renderer, which measured cheapest on every metric while rendering the themes the same as the GPU renderers ([performance](performance.md#renderer-comparison)). To try another one, set `GSK_RENDERER` yourself, e.g. `GSK_RENDERER=ngl zenith-bar`.

[Back to the README](../README.md)
