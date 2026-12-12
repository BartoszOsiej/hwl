---
title: "Linie HWL OS — FOAL, Gaming, Office, Cybersecurity"
url: https://hwl.hartwell-labs.pl/pl/lines/
canonical: https://hwl.hartwell-labs.pl/pl/lines/
lang: pl
page_type: catalog
description: "Cztery linie HWL OS na wspólnym fundamencie: FOAL (codzienny, LTS), Gaming (zen, Steam, Wine, gamescope), Office (dokumenty, druk, OnlyOffice) i Cybersecurity (ofensywa, audyt, sieć)."
source_html: https://hwl.hartwell-labs.pl/pl/lines/
markdown_twin: https://hwl.hartwell-labs.pl/pl/lines.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# Linie HWL OS — FOAL, Gaming, Office, Cybersecurity

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Pomiń do treści
*Linie*

# Cztery zestawy paczek, jeden wygląd i jedne skróty.

Hyprland, waybar, foot, wofi, greetd, ten sam rice z /etc/skel i te same skróty klawiszowe w każdej linii. Różnica jest w jądrze i narzędziach, nie w tym, gdzie jest SUPER+Enter.

## FOAL

*01 · codzienny*

System na co dzień, projektowany pod 8 GB RAM. Bez Steama i bez biurowego balastu: jądro LTS, Hyprland i narzędzia, do których prowadzą domyślne skróty.

| Warstwa | Zawartość |
|---|---|
| Jądro | linux-lts + nagłówki |
| Pulpit | hyprland, xdg-desktop-portal-hyprland, waybar, foot, wofi, greetd |
| Dopieszczenie | hyprpaper, hyprlock, hypridle, mako, cliphist, wl-clip-persist, polkit-gnome |
| Typografia | JetBrainsMono Nerd Font, Noto, DejaVu; qt6ct i qt6-wayland dla aplikacji Qt |

## Gaming

*02 · gry*

Jądro linux-zen i pełny stos: Steam, Lutris, RetroArch, Wine, gamescope, gamemode, MangoHud. Audio przez PipeWire z niskimi opóźnieniami.

| Warstwa | Zawartość |
|---|---|
| Jądro | linux-zen (ntsync, niskie opóźnienia) |
| GPU | Vulkan Intel, intel-media-driver, libva; NVIDIA Maxwell (580xx) jeszcze nie jest w repo |
| Gry | steam, lutris, retroarch, wine, wine-mono, winetricks |
| Warstwa wydajności | gamemode, mangohud, gamescope |
| Pulpit | Hyprland domyślnie; plasma-meta jako opcja dla HDR i VRR |

Uczciwie:
 sterowniki NVIDIA 580xx nie są częścią Archa — muszą
      powstać jako nasza paczka. Do pierwszego bootu wystarcza iGPU Intela; offload
      Optimusa jest w planie.
    

## Office

*03 · biuro*

Dokumenty, druk, skan, poczta, zdalne pulpity. Fonty o metrykach Worda, żeby pliki z Windowsa nie rozjeżdżały się przy otwieraniu.

| Warstwa | Zawartość |
|---|---|
| Dokumenty | libreoffice-fresh jako baza zgodności; OnlyOffice jako nasza paczka onlyoffice-bin |
| PDF i OCR | papers, okular, tesseract (+ polski), ghostscript |
| Fonty | ttf-liberation, ttf-carlito, ttf-caladea — metryki Arial, Calibri, Cambria |
| Druk i skan | cups, cups-pdf, hplip, sane, sane-airscan, simple-scan |
| Praca zdalna | thunderbird, nextcloud-client, remmina, keepassxc |
| Grafika | gimp, inkscape |

## Cybersecurity

*04 · bezpieczeństwo*

Środowisko do testów penetracyjnych i audytu: rozpoznanie, podsłuch, łamanie haseł, inżynieria odwrotna, anonimizacja i higiena systemu.

| Obszar | Narzędzia |
|---|---|
| Rozpoznanie | nmap, rustscan, nikto, gobuster |
| Sieć | wireshark-qt, tcpdump, bettercap, mitmproxy, kismet, aircrack-ng, reaver |
| Hasła | hashcat, john, hydra |
| Web i exploity | sqlmap, exploitdb, metasploit, zaproxy |
| Reverse engineering | radare2, binwalk, ghidra |
| Anonimizacja | tor, torsocks, proxychains-ng, macchanger |
| Higiena | keepassxc, lynis |

## Co jest identyczne w każdej linii

*Wspólne*

#### Rice

Konfiguracje Hyprlanda, waybara, foota, wofi, hyprlocka i hypridle w /etc/skel — nowe konto dostaje je od razu.

#### Skróty

Każdy skrót ma zainstalowane narzędzie: bez grim/slurp zrzut ekranu nie działa, bez cliphist nie ma historii schowka.

#### Instalator

Ten sam hwl-installer, ta sama struktura btrfs i systemd-boot. Różni się tylko lista paczek.

#### Repozytorium

Wszystkie linie czerpią z Archa plus [hwl] — żadna nie potrzebuje AUR.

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/pl/`, `Instalacja` → `https://hwl.hartwell-labs.pl/pl/install/`, `Repozytorium` → `https://hwl.hartwell-labs.pl/pl/repo/`, `Linie` → `https://hwl.hartwell-labs.pl/pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `EN` → `https://hwl.hartwell-labs.pl/lines/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Linie_
   - H1: _Cztery zestawy paczek, jeden wygląd i jedne skróty._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Hyprland, waybar, foot, wofi, greetd, ten sam rice z /etc/skel i te same skróty klawiszowe w każdej linii. Różnica jest w jądrze i narzędziach, nie w tym, gdzie_
3. **Sekcja `#foal`** — *FOAL*
   - Kicker: _01 · codzienny_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
4. **Sekcja `#gaming`** — *Gaming*
   - Kicker: _02 · gry_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#office`** — *Office*
   - Kicker: _03 · biuro_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
6. **Sekcja `#cyber`** — *Cybersecurity*
   - Kicker: _04 · bezpieczeństwo_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
7. **Sekcja `#wspolne`** — *Co jest identyczne w każdej linii*
   - Kicker: _Wspólne_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 4 kart `.prod` (siatka, obramowanie 1px, `border-radius: 12px`, padding 20/22px, hover = zmiana koloru obramowania + cień)
8. **Footer** — tło `--bg-subtle`, kolumny: Projekt, Zasoby, Dla maszyn, Firma (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 3 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

