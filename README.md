# HWL OS

[![CI](https://github.com/BartoszOsiej/hwl/actions/workflows/ci.yml/badge.svg)](https://github.com/BartoszOsiej/hwl/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/BartoszOsiej/hwl?label=release)](https://github.com/BartoszOsiej/hwl/releases)
[![Licence](https://img.shields.io/badge/licence-MIT-4f46e5)](LICENSE)
[![ISO](https://img.shields.io/badge/ISO-984%20MiB-4f46e5)](https://github.com/BartoszOsiej/hwl/releases/latest)

An Arch Linux distribution built by [Hartwell Labs](https://hartwell-labs.pl).
Four lines on a shared foundation, a netinstall installer and our own signed
package repository. **No AUR in production.**

Site and package repository: **https://hwl.hartwell-labs.pl**
ISO and OnlyOffice: [Releases](https://github.com/BartoszOsiej/hwl/releases)
Docs: [wiki.hartwell-labs.pl/projects/hwl-os](https://wiki.hartwell-labs.pl/projects/hwl-os/)

## Lines

| Line | Kernel | For |
|---|---|---|
| **FOAL** | `linux-lts` | Everyday system, designed around 8 GB RAM. Hyprland, no gaming or office bloat. |
| **Gaming** | `linux-zen` | Steam, Lutris, RetroArch, Wine, gamescope, gamemode, MangoHud, low-latency PipeWire. |
| **Office** | `linux-lts` | Documents, printing, scanning, OCR, mail, RDP. Word-metric fonts, OnlyOffice as our package. |
| **Cybersecurity** | `linux-lts` | nmap, Wireshark, Metasploit, hashcat, Ghidra, aircrack-ng, tor, KeePassXC, lynis. |

Every line ships the same desktop (Hyprland), the same rice from `/etc/skel`,
the same btrfs layout and the same installer. Only the package set differs, and
what differs is enforced: `hwl-os/tools/check-rice.py` holds a contract per line
(kernel, packages it must have, packages that contradict it) and fails when a
line stops matching its own promise.

Every line also ships **Externum**, the HWL language (`externum run program.ext`),
as a signed package from `[hwl]` - no pip, no AUR.

## Install in short

```bash
# 1. ISO (984 MiB, BIOS + UEFI)
curl -LO https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso
sudo dd if=hwl-os-0.1.0-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync

# 2. after booting the medium: plan first, then install
hwl-installer --list
hwl-installer --dry-run -v --disk /dev/nvme0n1 --line foal
hwl-installer

# 3. after install: password and repository
passwd
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
sudo pacman-key --lsign-key 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

Entry for `/etc/pacman.conf`:

```ini
[hwl]
SigLevel = Required DatabaseOptional
Server = https://hwl.hartwell-labs.pl/$arch
```

Full guide: https://hwl.hartwell-labs.pl/install/

## The `[hwl]` repository

Key: `913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41`
(`https://hwl.hartwell-labs.pl/hwl-os.gpg`)

| Package | What it is |
|---|---|
| `hwl-keyring` | Repository PGP key |
| `hwl-mirrorlist` | Arch mirrors plus the HWL configuration convention |
| `hwl-installer` | Netinstall installer (Rust, ratatui) |
| `talus-monitor` | Talus system monitor |
| `onlyoffice-bin` | OnlyOffice Desktop Editors, shipped as a **release asset**, not in git (368 MiB vs the 100 MiB limit) |

The repository holds **only what Arch does not ship**; otherwise Pages would exceed
its limits.

## Project layout

```
hwl-os/          four mkosi lines (configs, mkosi.extra, mkosi.finalize)
hwl-iso/         archiso profile: netinstall ISO (BIOS + UEFI)
hwl-installer/   TUI installer sources (Rust + ratatui)
hwl-pkgs/        PKGBUILDs for the [hwl] packages
site/            hwl.hartwell-labs.pl sources + .md/llms.txt generator
.github/         CI: package build and repository publishing
Plans.md         technical plan and decisions (Polish)
STATUS.md        dated state: what is verified, what is not (Polish)
```

## Building

Line images (mkosi, Arch host):

```bash
cd hwl-os/foal && mkosi --force     # or gaming/office/cyber
```

ISO (archiso):

```bash
sudo mkarchiso -v -w /var/tmp/hwl-iso-work -o /var/tmp/hwl-iso-out hwl-iso
```

Site (Python 3 only; needs the site sources):

```bash
cd site && python3 tools/build-ai-pages.py      # HTML -> .md twins + llms.txt
```

## 0.1.0 status: no production-ready claims

Verified: ISO boot in QEMU to a live root, repository signature (`pacman -Sy` with
required verification), FOAL and Office images mounted and checked, installer in
`--list` and `--dry-run` on real hardware, CI green.

Not tested: install to disk, boot via the firmware loader, NetworkManager in live,
TUI and rice appearance on a screen, LUKS, dual-boot.

Details and the order of next steps: [STATUS.md](STATUS.md).

## Contributing and security

- [CONTRIBUTING.md](CONTRIBUTING.md): constraints (no AUR, ISO under 2,048 MiB,
  one shared look), what to run before a pull request, commit style.
- [SECURITY.md](SECURITY.md): supported versions, the 48-hour acknowledgement,
  what is in scope, and the repository signing key.
- [CHANGELOG.md](CHANGELOG.md): released versions and known limitations.

Pull requests run three checks: generated site files are current and the site
validates (links, CSP, sitemap, markdown twins), the installer passes
`fmt`/`clippy`/tests, and every `PKGBUILD` passes ShellCheck. A tag `v*`
builds the ISO and the packages, checks the ISO size, and publishes a release
with `SHA256SUMS`.

## Licence

Tooling and configuration: MIT. Third-party packages keep their own licences
(Arch, OnlyOffice, Talus). The Hartwell Labs name and logo are not MIT licensed.
