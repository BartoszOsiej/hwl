---
title: "HWL OS: an Arch-based distribution in four lines"
url: https://hwl.hartwell-labs.pl/
canonical: https://hwl.hartwell-labs.pl/
lang: en
page_type: landing
description: "HWL OS is Hartwell Labs' Arch Linux distribution in four lines: FOAL, Gaming, Office and Cybersecurity. Netinstall installer, our own signed package repository, no AUR in production."
source_html: https://hwl.hartwell-labs.pl/
markdown_twin: https://hwl.hartwell-labs.pl/index.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# HWL OS: an Arch-based distribution in four lines

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Skip to content
*Arch Linux · four lines · netinstall*

# Four systems, one signed foundation.

HWL OS is an Arch Linux distribution built by Hartwell Labs. Hyprland is the default desktop, the installer walks you through a netinstall in a TUI, and everything Arch does not ship lands in our own signed [hwl] repository. No AUR in production.

[Download ISO 0.1.0](https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso) → [How to install](https://hwl.hartwell-labs.pl/install/)

| Value | Label |
|---|---|
| **4** | lines: FOAL, Gaming, Office, Cyber |
| **984 MiB** | netinstall ISO, BIOS + UEFI |
| **34** | installer steps, previewed first |
| **0** | AUR packages in production |

## Same foundation, different toolset.

*Lines*

Every line is a different package set on a shared configuration core: Hyprland, waybar, foot, wofi, greetd, the same rice and the same keybindings. What differs is what the system is for.

## Netinstall, not a disk image.

*How it works*

The ISO is 984 MiB because it does not carry a system inside; it carries an installer and a kernel. The system is built on your disk from Arch packages plus our repository.

#### 1. Boot the ISO

BIOS and UEFI, kernel with microcode, live console. No GUI: 984 MiB leaves no room for a second desktop that disappears in a minute anyway.

#### 2. TUI installer

GPT: 512 MiB EFI plus btrfs with @, @home, @snapshots subvolumes. Pacstrap, UUID-based fstab, systemd-boot, user hwl, services. You see every step before it runs.

#### 3. The [hwl] repository

Our packages come on top: keyring, mirrorlist, installer, Talus. The repository database is signed with key 913F 6098.

## Our packages, a signed database, no trust on faith.

*Repository*

The [hwl] repository holds only what Arch does not ship. Everything else comes from the official mirrors; otherwise Pages would exceed its limits.

```console
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```console
Server = https://hwl.hartwell-labs.pl/$arch
```

## What is verified, and what is not.

*State*

We would rather say it plainly than pretend 0.1.0 is ready for everything.

| Component | State | How it was checked |
|---|---|---|
| ISO boot | WORKS | QEMU reaches “Welcome to HWL OS 0.1.0 (LIVE)”, mounts /dev/sr0 and the squashfs image. |
| Repository signature | WORKS | pacman -Sy with SigLevel = Required DatabaseOptional on a clean keyring |
| Line images | BUILT | FOAL and Office were mounted and checked: user hwl, greetd, NetworkManager, PRETTY_NAME. |
| Install to disk | UNTESTED | Installer verified in --dry-run; a real install needs a spare disk. |
| Boot via firmware loader | UNTESTED | QEMU booted with -kernel; syslinux and systemd-boot were not tested. |

#### The code is open, the ISO is public.

Sources for all four lines, the installer and the ISO profile live on GitHub. Issues and bug reports go there.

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/`, `Install` → `https://hwl.hartwell-labs.pl/install/`, `Repository` → `https://hwl.hartwell-labs.pl/repo/`, `Lines` → `https://hwl.hartwell-labs.pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `PL` → `https://hwl.hartwell-labs.pl/pl/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Arch Linux · four lines · netinstall_
   - H1: _Four systems, one signed foundation._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _HWL OS is an Arch Linux distribution built by Hartwell Labs. Hyprland is the default desktop, the installer walks you through a netinstall in a TUI, and everyth_
   - przycisk główny: **Download ISO 0.1.0** → `https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso`
   - przycisk drugorzędny: **How to install** → `https://hwl.hartwell-labs.pl/install/`
3. **Pasek statystyk** — pełna szerokość, tło `--bg-subtle`, linie `--border` góra/dół, 4 kafelków. Każdy kafelek: duża liczba (`.n`, akcent/tekst) + podpis (`.l`, `--txt-3`).
   - **4** — lines: FOAL, Gaming, Office, Cyber
   - **984 MiB** — netinstall ISO, BIOS + UEFI
   - **34** — installer steps, previewed first
   - **0** — AUR packages in production
4. **Sekcja `#lines`** — *Same foundation, different toolset.*
   - Kicker: _Lines_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: tekst (5 akapitów)
5. **Sekcja `#how`** — *Netinstall, not a disk image.*
   - Kicker: _How it works_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
6. **Sekcja `#repo`** — *Our packages, a signed database, no trust on faith.*
   - Kicker: _Repository_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 2 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
7. **Sekcja `#state`** — *What is verified, and what is not.*
   - Kicker: _State_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
8. **Sekcja `#cta`** — *(bez nagłówka)*
   - Zawartość: 1 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
9. **Footer** — tło `--bg-subtle`, kolumny: Project, Resources, For machines, Company (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 2 przycisków **COPY** (`assets/site.js` → `navigator.clipboard.writeText`, tekst zmienia się na *COPIED* na 1400 ms). Każdy trzyma komendę w atrybucie `data-code`.
- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 6 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

