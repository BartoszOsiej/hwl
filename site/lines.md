---
title: "HWL OS lines: FOAL, Gaming, Office, Cybersecurity"
url: https://hwl.hartwell-labs.pl/lines/
canonical: https://hwl.hartwell-labs.pl/lines/
lang: en
page_type: catalog
description: "Four HWL OS lines on a shared foundation: FOAL (everyday, LTS), Gaming (zen, Steam, Wine, gamescope), Office (documents, printing, OnlyOffice) and Cybersecurity (offensive work, audits, networking)."
source_html: https://hwl.hartwell-labs.pl/lines/
markdown_twin: https://hwl.hartwell-labs.pl/lines.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# HWL OS lines: FOAL, Gaming, Office, Cybersecurity

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Skip to content
*Lines*

# Four package sets, one look and one set of keybindings.

Hyprland, waybar, foot, wofi, greetd, the same rice from /etc/skel and the same shortcuts in every line. The difference is the kernel and the tools, not where SUPER+Enter is.

## FOAL

*01 · everyday*

A system for daily use, designed around 8 GB of RAM. No Steam and no office bloat: LTS kernel, Hyprland and the tools the default shortcuts point at.

| Layer | Contents |
|---|---|
| Kernel | linux-lts plus headers |
| Desktop | hyprland, xdg-desktop-portal-hyprland, waybar, foot, wofi, greetd |
| Polish | hyprpaper, hyprlock, hypridle, mako, cliphist, wl-clip-persist, polkit-gnome |
| Typography | JetBrainsMono Nerd Font, Noto, DejaVu; qt6ct and qt6-wayland for Qt apps |

## Gaming

*02 · gaming*

The linux-zen kernel and the full stack: Steam, Lutris, RetroArch, Wine, gamescope, gamemode, MangoHud. Audio through low-latency PipeWire.

| Layer | Contents |
|---|---|
| Kernel | linux-zen (ntsync, low latency) |
| GPU | Vulkan Intel, intel-media-driver, libva; NVIDIA Maxwell (580xx) is not in the repo yet |
| Games | steam, lutris, retroarch, wine, wine-mono, winetricks |
| Performance layer | gamemode, mangohud, gamescope |
| Desktop | Hyprland by default; plasma-meta as an option for HDR and VRR |

Honestly:
 NVIDIA 580xx drivers are not part of Arch, so they have to
      be built as our package. The Intel iGPU is enough for the first boot; Optimus
      offload is planned.
    

## Office

*03 · office*

Documents, printing, scanning, mail, remote desktops. Word-metric fonts so files from Windows do not fall apart when opened.

| Layer | Contents |
|---|---|
| Documents | libreoffice-fresh as the compatibility base; OnlyOffice as our onlyoffice-bin package |
| PDF and OCR | papers, okular, tesseract (with Polish), ghostscript |
| Fonts | ttf-liberation, ttf-carlito, ttf-caladea (Arial, Calibri, Cambria metrics) |
| Print and scan | cups, cups-pdf, hplip, sane, sane-airscan, simple-scan |
| Remote work | thunderbird, nextcloud-client, remmina, keepassxc |
| Graphics | gimp, inkscape |

## Cybersecurity

*04 · security*

An environment for penetration tests and audits: reconnaissance, sniffing, password cracking, reverse engineering, anonymisation and system hygiene.

| Area | Tools |
|---|---|
| Reconnaissance | nmap, rustscan, nikto, gobuster |
| Networking | wireshark-qt, tcpdump, bettercap, mitmproxy, kismet, aircrack-ng, reaver |
| Passwords | hashcat, john, hydra |
| Web and exploits | sqlmap, exploitdb, metasploit, zaproxy |
| Reverse engineering | radare2, binwalk, ghidra |
| Anonymisation | tor, torsocks, proxychains-ng, macchanger |
| Hygiene | keepassxc, lynis |

## What is identical in every line

*Shared*

#### Rice

Hyprland, waybar, foot, wofi, hyprlock and hypridle configs in /etc/skel, so a new account gets them immediately.

#### Shortcuts

Every shortcut has its tool installed: without grim/slurp screenshots fail, without cliphist there is no clipboard history.

#### Installer

The same hwl-installer, the same btrfs layout and systemd-boot. Only the package list differs.

#### Repository

All lines pull from Arch plus [hwl]; none of them needs AUR.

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/`, `Install` → `https://hwl.hartwell-labs.pl/install/`, `Repository` → `https://hwl.hartwell-labs.pl/repo/`, `Lines` → `https://hwl.hartwell-labs.pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `PL` → `https://hwl.hartwell-labs.pl/pl/lines/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Lines_
   - H1: _Four package sets, one look and one set of keybindings._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Hyprland, waybar, foot, wofi, greetd, the same rice from /etc/skel and the same shortcuts in every line. The difference is the kernel and the tools, not where S_
3. **Sekcja `#foal`** — *FOAL*
   - Kicker: _01 · everyday_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
4. **Sekcja `#gaming`** — *Gaming*
   - Kicker: _02 · gaming_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#office`** — *Office*
   - Kicker: _03 · office_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
6. **Sekcja `#cyber`** — *Cybersecurity*
   - Kicker: _04 · security_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
7. **Sekcja `#shared`** — *What is identical in every line*
   - Kicker: _Shared_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 4 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
8. **Footer** — tło `--bg-subtle`, kolumny: Project, Resources, For machines, Company (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 3 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

