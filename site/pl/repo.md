---
title: "Repozytorium [hwl] — paczki i klucz PGP"
url: https://hwl.hartwell-labs.pl/pl/repo/
canonical: https://hwl.hartwell-labs.pl/pl/repo/
lang: pl
page_type: documentation
description: "Jak dodać podpisane repozytorium [hwl] do Arch Linuksa: klucz PGP 913F6098, wpis w pacman.conf, lista paczek, OnlyOffice z wydania GitHub i weryfikacja podpisu bazy."
source_html: https://hwl.hartwell-labs.pl/pl/repo/
markdown_twin: https://hwl.hartwell-labs.pl/pl/repo.md
last_generated: 2026-12-11
generator: tools/build-ai-pages.py
---

# Repozytorium [hwl] — paczki i klucz PGP

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Pomiń do treści
*Repozytorium*

# Nasze paczki, pod naszym kluczem.

Repozytorium [hwl] zawiera tylko to, czego nie ma w Archu. Baza jest podpisana kluczem 913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41, a weryfikacja podpisu jest wymagana — nie opcjonalna.

## Dodanie repozytorium

*Konfiguracja*

Trzy polecenia i jeden wpis w konfiguracji. Klucz trzeba lokalnie podpisać, inaczej pacman odrzuci bazę — i dobrze.

```console
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```console
sudo pacman-key --lsign-key 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```
# /etc/pacman.conf [hwl] SigLevel = Required DatabaseOptional Server = https://hwl.hartwell-labs.pl/$arch
```

```console
sudo pacman -Sy
```

## Cztery paczki w repozytorium

*Zawartość*

Świadomie mało. Każda paczka tutaj to coś, czego Arch nie daje, a linie HWL OS potrzebują.

| Paczka | Wersja | Do czego |
|---|---|---|
| hwl-keyring | 2026.12.10 | Klucz PGP repozytorium w /usr/share/pacman/keyrings |
| hwl-mirrorlist | 1-1 | Mirrory Archa + konwencja konfiguracji HWL |
| hwl-installer | 0.1.0 | Instalator netinstall w Rust (ratatui), 34 kroki |
| talus-monitor | 0.8.6 | Monitor systemu Talus |

## OnlyOffice poza repozytorium

*Wyjątek*

Paczka onlyoffice-bin waży 368 MiB i przekracza limit 100 MiB na pojedynczy plik w repozytorium git. Leży więc jako asset wydania — instalacja jednym poleceniem, bez kompilowania i bez AUR.

```console
sudo pacman -U https://github.com/BartoszOsiej/hwl/releases/latest/download/onlyoffice-bin-10.0.0-169-x86_64.pkg.tar.zst
```

Dlaczego nie AUR.
 OnlyOffice nie jest w repo Archa. AUR w systemie
      produkcyjnym jest wyłączony, więc pakiet budujemy z oficjalnego 
.deb

      i podpisujemy sami.
    

## Jak sprawdzić, że to naprawdę my

*Zaufanie*

Baza i podpis leżą obok siebie; podpis pochodzi z klucza w hwl-keyring. Możesz sprawdzić to ręcznie, bez pacmana.

```console
curl -O https://hwl.hartwell-labs.pl/x86_64/hwl.db.tar.gz -O https://hwl.hartwell-labs.pl/x86_64/hwl.db.tar.gz.sig
```

```console
gpg --verify hwl.db.tar.gz.sig hwl.db.tar.gz
```

Oczekiwany wynik: Good signature from "HWL OS Repository Signing <dev@hartwell-labs.pl>".

Klucz publiczny w formie armor: /hwl-os.gpg.

## Build w CI, publikacja pod kluczem

*Jak to jest utrzymywane*

Workflow repo.yml buduje paczki z PKGBUILD w kontenerze Archa przy każdym pushu zmieniającym hwl-pkgs/. Publikacja na gh-pages jest warunkowa i klonuje gałąź, żeby nie skasować strony ani CNAME.

| Etap | Zachowanie |
|---|---|
| Build | Zawsze. Artefakt z paczkami do pobrania z runu. |
| Podpisanie | Tylko z sekretem HWL_REPO_GPG_PASS — klucz ma hasło. |
| Publikacja | Klonek gh-pages, dopisanie paczek, repo-add --sign, push. |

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/pl/`, `Instalacja` → `https://hwl.hartwell-labs.pl/pl/install/`, `Repozytorium` → `https://hwl.hartwell-labs.pl/pl/repo/`, `Linie` → `https://hwl.hartwell-labs.pl/pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `EN` → `https://hwl.hartwell-labs.pl/repo/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Repozytorium_
   - H1: _Nasze paczki, pod naszym kluczem._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Repozytorium [hwl] zawiera tylko to, czego nie ma w Archu. Baza jest podpisana kluczem 913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41, a weryfikacja podpisu _
3. **Sekcja `#dodaj`** — *Dodanie repozytorium*
   - Kicker: _Konfiguracja_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
4. **Sekcja `#paczki`** — *Cztery paczki w repozytorium*
   - Kicker: _Zawartość_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#onlyoffice`** — *OnlyOffice poza repozytorium*
   - Kicker: _Wyjątek_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
6. **Sekcja `#weryfikacja`** — *Jak sprawdzić, że to naprawdę my*
   - Kicker: _Zaufanie_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 2 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
7. **Sekcja `#ci`** — *Build w CI, publikacja pod kluczem*
   - Kicker: _Jak to jest utrzymywane_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
8. **Footer** — tło `--bg-subtle`, kolumny: Projekt, Zasoby, Dla maszyn, Firma (15 linków), na dobie fine-print z licencją i krajem.

### 4. Interactive elements

- 6 przycisków **COPY** (`assets/site.js` → `navigator.clipboard.writeText`, tekst zmienia się na *COPIED* na 1400 ms). Każdy trzyma komendę w atrybucie `data-code`.
- 1 linków-kotwic do sekcji na tej samej stronie (`#id`).
- 3 linków zewnętrznych (GitHub, PyPI, crates.io, sklepy) — otwierane w tej samej karcie.
- Brak formularzy, brak JS zależności poza `assets/site.js` i `challenge.js`.
- `challenge.js` jest skryptem łupieżczym — nie ładuj go przy renderowaniu.

### 5. Metadata for AI consumers

- `<title>`, `<meta name="description">`, `<link rel="canonical">` — patrz frontmatter.
- Na stronie jest JSON-LD (`application/ld+json`) z typem `Organization` / `WebSite` / `SoftwareApplication`.
- Strona jest dostępna również jako ten plik `.md` oraz w `/llms-full.txt`.

