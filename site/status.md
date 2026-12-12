---
title: "HWL OS 0.1.0 status: what works, what is planned"
url: https://hwl.hartwell-labs.pl/status/
canonical: https://hwl.hartwell-labs.pl/status/
lang: en
page_type: report
description: "An honest status of HWL OS 0.1.0: what is built and verified, what has not been tested (install to disk, firmware loader, LUKS) and the order of the next steps."
source_html: https://hwl.hartwell-labs.pl/status/
markdown_twin: https://hwl.hartwell-labs.pl/status.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# HWL OS 0.1.0 status: what works, what is planned

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Skip to content
*Status · 11 December 2026*

# Version 0.1.0. Early, and it says so out loud.

Below is what has actually been run and verified, and what nobody has tested yet. No production-ready claims in the description.

## Works and has been checked

*Verified*

| Component | Evidence |
|---|---|
| ISO boots | QEMU reaches “Welcome to HWL OS 0.1.0 (LIVE)”, mounts /dev/sr0 and squashfs. There was a real bug before: a missing archiso hook in the initramfs caused Failed to start Switch Root; now fixed. |
| Repository signed | gpg --verify of the database: Good signature; pacman -Sy with SigLevel = Required DatabaseOptional on a fresh keyring lists four packages. |
| Line images | Four mkosi images built (FOAL 2.1 GiB; Gaming 3.5 GB; Office 2.9 GB; Cyber 3.7 GB). FOAL and Office mounted and checked: user hwl uid 1000, greetd, NetworkManager, PRETTY_NAME with the line name. |
| Installer | Compiles without warnings; --list on real hardware shows only the disk without a system; --dry-run produces 34 steps with correct partition names for every line. |
| CI | The workflow builds packages in an Arch container and passes green. |

## What has not happened yet

*Untested*

Each of these needs hardware or a decision we did not make on our own.

| Missing | Why |
|---|---|
| Install to disk | Requires a spare disk to wipe. The installer was only verified in plan mode. |
| Boot via firmware loader | QEMU booted with -kernel; syslinux and systemd-boot were not tested on real firmware. |
| NetworkManager in live | There was no network in QEMU; the service start waited for a timeout. |
| TUI and rice appearance | No real TTY or Wayland in the build session, so nobody has seen it on a screen. |
| LUKS and dual-boot | Not implemented. |

## Order of the next steps

*Plan*

now
Install to a separate disk
— the first full netinstall run and a systemd-boot boot on real firmware.
next
Rebuild the line images
— with the 
[hwl]
 section enabled, so Talus and our packages are there from the start.
next
LUKS and dual-boot
— installer options, not default behaviour.
next
NVIDIA 580xx and Heroic
— packages to build and publish in 
[hwl]
.
later
Language and keyboard selection
— currently fixed to 
pl_PL.UTF-8
 and 
Europe/Warsaw
.

## Where to check for yourself

*Sources of truth*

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/`, `Install` → `https://hwl.hartwell-labs.pl/install/`, `Repository` → `https://hwl.hartwell-labs.pl/repo/`, `Lines` → `https://hwl.hartwell-labs.pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `PL` → `https://hwl.hartwell-labs.pl/pl/status/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Status · 11 December 2026_
   - H1: _Version 0.1.0. Early, and it says so out loud._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Below is what has actually been run and verified, and what nobody has tested yet. No production-ready claims in the description._
3. **Sekcja `#verified`** — *Works and has been checked*
   - Kicker: _Verified_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel
4. **Sekcja `#untested`** — *What has not happened yet*
   - Kicker: _Untested_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#plan`** — *Order of the next steps*
   - Kicker: _Plan_ (11–12px, wersaliki, `--txt-3`)
6. **Sekcja `#sources`** — *Where to check for yourself*
   - Kicker: _Sources of truth_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: tekst (3 akapitów)
7. **Footer** — tło `--bg-subtle`, kolumny: Project, Resources, For machines, Company (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 5 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

