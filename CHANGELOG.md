# Changelog

All notable changes to HWL OS are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- Double desktop processes: `waybar`, `hyprpaper`, `mako` and `hypridle` were
  started both by `hyprland.lua` and by their own systemd user units, so the VM
  showed two bars. The Lua autostart now leaves them to systemd.
- Missing wallpaper: hyprpaper 0.8 ignores `wallpaper = MONITOR, path`; the
  config uses `wallpaper { monitor = ... }` blocks with an empty monitor as the
  fallback for every output.
- `sudo` refused every command for `hwl`: the account was in `wheel` but no
  `/etc/sudoers.d` entry existed.

- Session isolation for the HWL user units: `waybar`, `hyprpaper`, `mako` and
  `hypridle` carry `ConditionEnvironment=XDG_CURRENT_DESKTOP=Hyprland`, because
  under Plasma they started anyway and drew the HWL bar over the KDE desktop
  (`XDG_CURRENT_DESKTOP=KDE` confirmed in a VM).
### Added
- Hyprland configuration ported to `hyprland.lua`: since Hyprland 0.57 the legacy
  `hyprland.conf` is ignored, so 0.1.0 images would start with a generated default
  config and no keybindings or bar.
- One palette across Hyprland, KDE Plasma, Qt (qt6ct) and GTK: `HWL.colors`,
  `kdeglobals`, `kcminputrc`, `gtk-3.0`/`gtk-4.0`, `breeze`/`breeze-icons`.
- Lightweight login: `greetd` + ReGreet (GTK4) under `cage` instead of SDDM. SDDM
  pulls a Qt greeter stack and, tested in a VM, failed to start at all
  (`libQt5Quick.so.5` missing, then `libQt6Gui` abort on Wayland). greetd needs
  no Qt and starts in ~2 s in the same VM.
- `HWL` GTK4 theme (`/usr/share/themes/HWL`) with the shared palette, used by the
  greeter; libadwaita overrides `regreet.css`, so the theme is forced with
  `GTK_THEME=HWL`.
- `hwl.desktop` session entry: the `hyprland-uwsm` entry is removed from images
  because `uwsm` is not installed and login returned to the greeter immediately.
- `hwl-os/tools/check-rice.py` and a CI job that validates the rice against the
  real Hyprland binary (`--verify-config`), the Nerd Font cmap, the palette,
  referenced files and per-line package sets.
- Missing rice packages in the Gaming line (Nerd Font, mako, hypridle, cliphist,
  wl-clip-persist, qt6ct, qt6-wayland) and `dbus` in the base image.
- Self-hosted fonts and a Content Security Policy on the project site.
- `sitemap.xml`, `robots.txt`, a 404 page and `.well-known/security.txt`.
- Repository hygiene: licence, contribution and security policies, issue and
  pull request templates, editor defaults.

## [0.1.0] - 2026-12-11

### Added
- Four mkosi lines: FOAL, Gaming, Office, Cybersecurity.
- `hwl-installer`: netinstall TUI in Rust (GPT, btrfs subvolumes,
  systemd-boot, account and service setup, 34 steps, `--list` and `--dry-run`).
- Netinstall ISO (984 MiB, BIOS and UEFI) built with archiso.
- Signed `[hwl]` package repository served from GitHub Pages:
  `hwl-keyring`, `hwl-mirrorlist`, `hwl-installer`, `talus-monitor`.
- `onlyoffice-bin` published as a release asset (368 MiB, over the 100 MiB
  per-file limit of a git repository).
- Project site at https://hwl.hartwell-labs.pl with English and Polish
  editions and machine-readable `.md` twins plus `llms.txt`.

### Fixed
- ISO failed with `Failed to start Switch Root`: the initramfs was built
  without the `archiso` hook. Added `mkinitcpio-archiso` and an
  `archiso.conf` drop-in.
- CI built the installer with `--offline` while the source tarball carries no
  vendor directory; signing also failed without a TTY. Both fixed.

### Known limitations
- Install to disk has not been tested on hardware.
- No LUKS, no dual-boot, fixed `pl_PL` locale.
- Boot through the firmware loader (syslinux/systemd-boot) untested.
