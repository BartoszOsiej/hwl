---
title: "Installing HWL OS: netinstall in a TUI"
url: https://hwl.hartwell-labs.pl/install/
canonical: https://hwl.hartwell-labs.pl/install/
lang: en
page_type: guide
description: "How to install HWL OS: download the 0.1.0 ISO, write it to a medium, boot in BIOS/UEFI, run the netinstall installer (btrfs, systemd-boot), first steps after install and known limitations."
source_html: https://hwl.hartwell-labs.pl/install/
markdown_twin: https://hwl.hartwell-labs.pl/install.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# Installing HWL OS: netinstall in a TUI

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Skip to content
*Installation*

# Netinstall in a console, not clicking in the dark.

The installer shows you the plan before it runs. By default it takes the whole disk: 512 MiB EFI partition and the rest as btrfs with subvolumes. There is no language picker and no LUKS yet; those are not part of this release.

## Download the ISO

*Step 1*

Release 0.1.0, 984 MiB. Boots in BIOS and UEFI, live console with the installer.

```console
curl -LO https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso
```

Write the medium carefully.
 Writing with 
dd
 to the wrong
      disk is irreversible. Check 
lsblk
 twice: a partition, not the disk with your data.
    

```console
lsblk
```

```console
sudo dd if=hwl-os-0.1.0-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

## Run the installer

*Step 2*

After booting from the medium you are in a root console. The installer refuses to start without root and never lists the disk your running system lives on.

```console
hwl-installer --list
```

The list shows only disks suitable for installation; the disk holding root and /boot is hidden, including when root sits on LVM or dm.

```console
hwl-installer --dry-run -v --disk /dev/nvme0n1 --line gaming
```

--dry-run prints all 34 steps and the full commands without touching anything. Lines: foal, gaming, office, cyber.

```console
hwl-installer
```

Interactive mode: pick a line, a disk, hostname and password, then a confirmation screen, and installation starts only after you type the full disk path.

| What the installer does | Detail |
|---|---|
| Partitioning | GPT: 512 MiB EFI (ef00) plus the rest as btrfs (8304) |
| Btrfs | @, @home, @snapshots, @log, @cache, compress=zstd:3,noatime |
| Packages | pacstrap from the line's list, all from official Arch mirrors |
| Configuration | UUID-based fstab, timezone, locale, hostname, PRETTY_NAME with the line name |
| Boot | systemd-boot and an hwl.conf entry with the LTS kernel and microcode |
| Account | hwl in group wheel, sudoers, rice from /etc/skel |
| Services | NetworkManager, timesyncd, fstrim, greetd; snapper on @snapshots |

## First minutes after install

*Step 3*

The starting password equals the username. Change it immediately, then add the repository.

```console
passwd
```

```console
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```console
sudo pacman-key --lsign-key 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

Next, the [hwl] entry in /etc/pacman.conf; the ready snippet is on the Repository page.

## 0.1.0 limitations, without sugar-coating

*Before you install*

| Limitation | What it means in practice |
|---|---|
| Whole disk | No dual-boot. The installer does not share a disk with an existing system. |
| No LUKS | Disk encryption is planned, not in this release. |
| Fixed locale | pl_PL.UTF-8, Europe/Warsaw, keyboard pl, with no picker screen. |
| Starting password | Equal to the username. Changing it is the first thing to do. |
| Install not tested on hardware | Verified: --list and --dry-run on a real disk, ISO boot in QEMU. A full install to disk has not been performed yet. |

---
## Visual specification

> Everything below is derived from the live `assets/site.css` and the page DOM. If you regenerate this file (or restyle the site) it stays in sync.

### 1. Palette (CSS custom properties, `assets/site.css` → `:root`)

| Token | Value | Role |
|---|---|---|
| `--bg` | `#ffffff` | tło strony |
| `--bg-subtle` | `#f8fafc` | tło pasków (stats, footer, kod inline) |
| `--border` | `#e2e8f0` | obramowania 1px |
| `--border-strong` | `#cbd5e1` | obramowania wzmocnione |
| `--txt` | `#0f172a` | tekst główny |
| `--txt-2` | `#475569` | tekst drugorzędny (nav, opisy) |
| `--txt-3` | `#64748b` | tekst trzeciorzędny (kicker, stopka) |
| `--accent` | `#4f46e5` | akcent / CTA / hover |
| `--accent-hover` | `#4338ca` | akcent po najechaniu |
| `--accent-soft` | `#eef2ff` | tło akcentowe (blockquote) |
| `--green` | `#059669` | stan OK / pozytywny |
| `--green-soft` | `#ecfdf5` | tło stanu OK |
| `--red` | `#dc2626` | błąd / zagrożenie |
| `--red-soft` | `#fef2f2` | tło błędu |
| `--amber` | `#d97706` | ostrzeżenie |
| `--amber-soft` | `#fffbeb` | tło ostrzeżenia |

Motyw jest **jasny** (białe tło). Uwaga: `<meta name="theme-color">` na stronie deklaruje `#0a0e14` (ciemny) i jest niespójne z faktycznym, jasnym CSS-em — przy renderowaniu miej na uwadze, że jasny to stan poprawny.

### 2. Typography and layout

- Body: **Inter** (400/500/600/700), 16px, `line-height: 1.65`, kolor `--txt`.
- Kod inline i bloki: **JetBrains Mono** (400/600).
- Oba kroje z Google Fonts, z `preconnect` do `fonts.googleapis.com` i `fonts.gstatic.com`.
- `.container`: `max-width: 1100px`, wycentrowany, padding 24px po bokach.
- Nagłówek: sticky, wysokość **64px**, tło `rgba(255,255,255,.88)` z `backdrop-filter: blur(10px)`, dolna linia 1px `--border`, `z-index: 50`.
- Stopka: tło `--bg-subtle`, górna linia `--border`, siatka wielokolumnowa + cienka linia legalna.
- Przyciski: wysokość 44px, `border-radius: 10px`, `font-weight: 600`; `.btn-primary` wypełniony akcentem, `.btn-secondary` z obramowaniem.
- Breakpointy w CSS: `@media (max-width: 720px)`, `@media (max-width: 820px)`, `@media (max-width: 420px)`, `@media (prefers-reduced-motion: reduce)` — na wąskich ekranach nawigacja w nagłówku jest ukrywana.

### 3. Page structure (in document order)

1. **Header** — sticky, logo (SVG sześciokąt + zygzak sygnału) po lewej, nawigacja pośrodku, przycisk GitHub po prawej.
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/`, `Install` → `https://hwl.hartwell-labs.pl/install/`, `Repository` → `https://hwl.hartwell-labs.pl/repo/`, `Lines` → `https://hwl.hartwell-labs.pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `PL` → `https://hwl.hartwell-labs.pl/pl/install/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Installation_
   - H1: _Netinstall in a console, not clicking in the dark._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _The installer shows you the plan before it runs. By default it takes the whole disk: 512 MiB EFI partition and the rest as btrfs with subvolumes. There is no la_
3. **Sekcja `#download`** — *Download the ISO*
   - Kicker: _Step 1_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
4. **Sekcja `#installer`** — *Run the installer*
   - Kicker: _Step 2_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka); 1 tabel
5. **Sekcja `#after`** — *First minutes after install*
   - Kicker: _Step 3_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
6. **Sekcja `#limits`** — *0.1.0 limitations, without sugar-coating*
   - Kicker: _Before you install_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel
7. **Footer** — tło `--bg-subtle`, kolumny: Project, Resources, For machines, Company (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 9 przycisków **COPY** (`assets/site.js` → `navigator.clipboard.writeText`, tekst zmienia się na *COPIED* na 1400 ms). Każdy trzyma komendę w atrybucie `data-code`.
- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 3 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

