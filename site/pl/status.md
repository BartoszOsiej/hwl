---
title: "Status HWL OS 0.1.0 — co działa, co jest w planie"
url: https://hwl.hartwell-labs.pl/pl/status/
canonical: https://hwl.hartwell-labs.pl/pl/status/
lang: pl
page_type: report
description: "Rzetelny status HWL OS 0.1.0: co jest zbudowane i sprawdzone, czego nie testowano (instalacja na dysk, loader z firmware, LUKS), oraz kolejność następnych kroków."
source_html: https://hwl.hartwell-labs.pl/pl/status/
markdown_twin: https://hwl.hartwell-labs.pl/pl/status.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# Status HWL OS 0.1.0 — co działa, co jest w planie

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Pomiń do treści
*Status · 11 grudnia 2026*

# Wersja 0.1.0. Wczesna i mówi o tym głośno.

Poniżej jest to, co faktycznie zostało uruchomione i sprawdzone — oraz to, czego nikt jeszcze nie testował. Bez „production ready” w opisie.

## Działa i zostało zweryfikowane

*Sprawdzone*

| Element | Dowód |
|---|---|
| ISO bootuje | QEMU dochodzi do „Welcome to HWL OS 0.1.0 (LIVE)”, montuje /dev/sr0 i squashfs. Wcześniej był realny błąd: brak hooka archiso w initramfs dawał Failed to start Switch Root — naprawiony. |
| Repo podpisane | gpg --verify bazy: Good signature; pacman -Sy z SigLevel = Required DatabaseOptional na świeżym keyringu listuje cztery paczki. |
| Obrazy linii | Cztery obrazy mkosi zbudowane (FOAL 2,1 GiB; Gaming 3,5 GB; Office 2,9 GB; Cyber 3,7 GB). FOAL i Office zamontowane i sprawdzone: konto hwl uid 1000, greetd, NetworkManager, PRETTY_NAME z nazwą linii. |
| Instalator | Kompiluje się bez ostrzeżeń; --list na realnym sprzęcie pokazuje tylko dysk bez systemu; --dry-run daje 34 kroki z poprawnymi nazwami partycji dla wszystkich linii. |
| CI | Workflow buduje paczki w kontenerze Archa i przechodzi na zielono. |

## Czego jeszcze nie było

*Niesprawdzone*

Każda z tych rzeczy wymaga sprzętu albo decyzji, której nie podjęliśmy sami.

| Brak | Dlaczego |
|---|---|
| Instalacja na dysk | Wymaga osobnego dysku do skasowania. Instalator sprawdzony tylko w trybie planu. |
| Boot przez loader z firmware | QEMU bootował przez -kernel; syslinux i systemd-boot nie zostały użyte na realnym firmware. |
| NetworkManager w live | W QEMU nie było sieci; start usługi czekał do timeoutu. |
| Wygląd TUI i rice'a | Brak prawdziwego TTY i Waylanda w sesji budowania — nikt tego nie oglądał na ekranie. |
| LUKS i dual-boot | Nie zaimplementowane. |

## Kolejność następnych kroków

*Plan*

teraz
Instalacja na osobnym dysku
— pierwszy pełny przebieg netinstall i boot z systemd-boot na realnym firmware.
dalej
Przebudowa obrazów linii
— z włączoną sekcją 
[hwl]
, żeby Talus i nasze paczki były w systemie od razu.
dalej
LUKS i dual-boot
— opcje instalatora, nie domyślne zachowanie.
dalej
NVIDIA 580xx i Heroic
— paczki do zbudowania i opublikowania w 
[hwl]
.
później
Wybór języka i klawiatury
— na razie stałe 
pl_PL.UTF-8
 i 
Europe/Warsaw
.

## Gdzie sprawdzić samemu

*Źródła prawdy*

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/pl/`, `Instalacja` → `https://hwl.hartwell-labs.pl/pl/install/`, `Repozytorium` → `https://hwl.hartwell-labs.pl/pl/repo/`, `Linie` → `https://hwl.hartwell-labs.pl/pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `EN` → `https://hwl.hartwell-labs.pl/status/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Status · 11 grudnia 2026_
   - H1: _Wersja 0.1.0. Wczesna i mówi o tym głośno._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Poniżej jest to, co faktycznie zostało uruchomione i sprawdzone — oraz to, czego nikt jeszcze nie testował. Bez „production ready” w opisie._
3. **Sekcja `#sprawdzone`** — *Działa i zostało zweryfikowane*
   - Kicker: _Sprawdzone_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel
4. **Sekcja `#niesprawdzone`** — *Czego jeszcze nie było*
   - Kicker: _Niesprawdzone_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#plan`** — *Kolejność następnych kroków*
   - Kicker: _Plan_ (11–12px, wersaliki, `--txt-3`)
6. **Sekcja `#zrodla`** — *Gdzie sprawdzić samemu*
   - Kicker: _Źródła prawdy_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: tekst (3 akapitów)
7. **Footer** — tło `--bg-subtle`, kolumny: Projekt, Zasoby, Dla maszyn, Firma (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 5 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

