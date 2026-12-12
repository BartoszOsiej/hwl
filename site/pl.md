---
title: "HWL OS — dystrybucja Arch w czterech liniach"
url: https://hwl.hartwell-labs.pl/pl/
canonical: https://hwl.hartwell-labs.pl/pl/
lang: pl
page_type: landing
description: "HWL OS to oparta na Arch Linuksie dystrybucja Hartwell Labs w czterech liniach: FOAL, Gaming, Office i Cybersecurity. Instalator netinstall, własne podpisane repozytorium paczek, zero AUR w produkcji."
source_html: https://hwl.hartwell-labs.pl/pl/
markdown_twin: https://hwl.hartwell-labs.pl/pl.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# HWL OS — dystrybucja Arch w czterech liniach

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Pomiń do treści
*Arch Linux · cztery linie · netinstall*

# Cztery systemy, jeden podpisany fundament.

HWL OS to dystrybucja oparta na Arch Linuksie, budowana przez Hartwell Labs. Hyprland jest domyślnym pulpitem, instalator prowadzi przez netinstall w TUI, a wszystko, czego nie ma w Archu, trafia do własnego, podpisanego repozytorium [hwl]. Zero AUR w produkcji.

[Pobierz ISO 0.1.0](https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso) → [Jak zainstalować](https://hwl.hartwell-labs.pl/pl/install/)

| Value | Label |
|---|---|
| **4** | linie: FOAL, Gaming, Office, Cyber |
| **984 MiB** | ISO netinstall, BIOS + UEFI |
| **34** | kroki instalatora, z podglądem |
| **0** | paczki z AUR w produkcji |

## Ten sam fundament, inny zestaw narzędzi.

*Linie*

Każda linia to inny zestaw paczek na wspólnym jądrze konfiguracji: Hyprland, waybar, foot, wofi, greetd, ten sam rice i te same skróty. Różni się to, co ma robić.

## Netinstall, nie obraz dysku.

*Jak to działa*

ISO waży 984 MiB, bo nie wozi systemu w środku — wozi instalator i jądro. System powstaje na dysku z paczek Archa plus naszego repozytorium.

#### 1. Boot z ISO

BIOS i UEFI, jądro z mikrokodem, konsola live. Bez GUI — 984 MiB to nie miejsce na drugi pulpit, który i tak zaraz zniknie.

#### 2. Instalator TUI

GPT: 512 MiB EFI + btrfs z subwolumenami @, @home, @snapshots. Pacstrap, fstab po UUID, systemd-boot, konto hwl, usługi. Wszystko widać przed wykonaniem.

#### 3. Repozytorium [hwl]

Po instalacji dochodzą nasze paczki: klucz, mirrorlist, instalator, Talus. Baza repo jest podpisana kluczem 913F 6098.

## Własne paczki, podpisana baza, zero zaufania na słowo.

*Repozytorium*

Repozytorium [hwl] zawiera wyłącznie to, czego nie ma w Archu. Reszta idzie z oficjalnych mirrorów — inaczej Pages przekroczyłby limit.

```console
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```console
Server = https://hwl.hartwell-labs.pl/$arch
```

## Co jest sprawdzone, a co nie.

*Stan*

Wolimy to powiedzieć wprost, niż udawać, że 0.1.0 jest gotowe na wszystko.

| Element | Stan | Jak sprawdzone |
|---|---|---|
| Boot ISO | DZIAŁA | QEMU do „Welcome to HWL OS 0.1.0 (LIVE)”, montowanie /dev/sr0 i squashfs |
| Podpis repo | DZIAŁA | pacman -Sy z SigLevel = Required DatabaseOptional na czystym keyringu |
| Obrazy linii | ZBUDOWANE | FOAL i Office zamontowane: konto hwl, greetd, NetworkManager, PRETTY_NAME |
| Instalacja na dysk | NIETESTOWANE | Instalator sprawdzony w --dry-run; realna instalacja wymaga osobnego dysku |
| Loader z firmware | NIETESTOWANE | QEMU bootował przez -kernel; syslinux/systemd-boot nie były użyte |

#### Kod jest otwarty, ISO jest publiczne.

Źródła czterech linii, instalatora i profilu ISO leżą na GitHubie. Zgłoszenia i błędy — tam.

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/pl/`, `Instalacja` → `https://hwl.hartwell-labs.pl/pl/install/`, `Repozytorium` → `https://hwl.hartwell-labs.pl/pl/repo/`, `Linie` → `https://hwl.hartwell-labs.pl/pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `EN` → `https://hwl.hartwell-labs.pl/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Arch Linux · cztery linie · netinstall_
   - H1: _Cztery systemy, jeden podpisany fundament._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _HWL OS to dystrybucja oparta na Arch Linuksie, budowana przez Hartwell Labs. Hyprland jest domyślnym pulpitem, instalator prowadzi przez netinstall w TUI, a wsz_
   - przycisk główny: **Pobierz ISO 0.1.0** → `https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso`
   - przycisk drugorzędny: **Jak zainstalować** → `https://hwl.hartwell-labs.pl/pl/install/`
3. **Pasek statystyk** — pełna szerokość, tło `--bg-subtle`, linie `--border` góra/dół, 4 kafelków. Każdy kafelek: duża liczba (`.n`, akcent/tekst) + podpis (`.l`, `--txt-3`).
   - **4** — linie: FOAL, Gaming, Office, Cyber
   - **984 MiB** — ISO netinstall, BIOS + UEFI
   - **34** — kroki instalatora, z podglądem
   - **0** — paczki z AUR w produkcji
4. **Sekcja `#linie`** — *Ten sam fundament, inny zestaw narzędzi.*
   - Kicker: _Linie_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: tekst (5 akapitów)
5. **Sekcja `#jak`** — *Netinstall, nie obraz dysku.*
   - Kicker: _Jak to działa_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
6. **Sekcja `#repo`** — *Własne paczki, podpisana baza, zero zaufania na słowo.*
   - Kicker: _Repozytorium_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 2 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
7. **Sekcja `#stan`** — *Co jest sprawdzone, a co nie.*
   - Kicker: _Stan_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
8. **Sekcja `#cta`** — *(bez nagłówka)*
   - Zawartość: 1 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
9. **Footer** — tło `--bg-subtle`, kolumny: Projekt, Zasoby, Dla maszyn, Firma (15 linków), na dobie fine-print z licencją i krajem.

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

