---
title: "The [hwl] repository: packages and PGP key"
url: https://hwl.hartwell-labs.pl/repo/
canonical: https://hwl.hartwell-labs.pl/repo/
lang: en
page_type: documentation
description: "How to add the signed [hwl] repository to Arch Linux: PGP key 913F6098, pacman.conf entry, package list, OnlyOffice from the GitHub release and manual signature verification."
source_html: https://hwl.hartwell-labs.pl/repo/
markdown_twin: https://hwl.hartwell-labs.pl/repo.md
last_generated: 2026-12-11
generator: tools/build-ai-pages.py
---

# The [hwl] repository: packages and PGP key

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Skip to content
*Repository*

# Our packages, under our key.

The [hwl] repository holds only what Arch does not ship. Its database is signed with key 913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41, and signature verification is required, not optional.

## Adding the repository

*Setup*

Three commands and one config entry. The key has to be locally signed, otherwise pacman rejects the database, as it should.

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

## Four packages in the repository

*Contents*

Deliberately few. Every package here is something Arch does not provide and the HWL OS lines need.

| Package | Version | Purpose |
|---|---|---|
| hwl-keyring | 2026.12.10 | Repository PGP key in /usr/share/pacman/keyrings |
| hwl-mirrorlist | 1-1 | Arch mirrors plus the HWL configuration convention |
| hwl-installer | 0.1.0 | Netinstall installer in Rust (ratatui), 34 steps |
| talus-monitor | 0.8.6 | Talus system monitor |

## OnlyOffice outside the repository

*Exception*

The onlyoffice-bin package is 368 MiB, over the 100 MiB per-file limit of a git repository. It ships as a release asset instead: one command, no compiling and no AUR.

```console
sudo pacman -U https://github.com/BartoszOsiej/hwl/releases/latest/download/onlyoffice-bin-10.0.0-169-x86_64.pkg.tar.zst
```

Why not AUR.
 OnlyOffice is not in the Arch repositories. AUR is
      disabled on production systems, so we build the package from the official
      
.deb
 and sign it ourselves.
    

## How to check it is really us

*Trust*

The database and its signature sit next to each other; the signature comes from the key in hwl-keyring. You can verify it by hand, without pacman.

```console
curl -O https://hwl.hartwell-labs.pl/x86_64/hwl.db.tar.gz -O https://hwl.hartwell-labs.pl/x86_64/hwl.db.tar.gz.sig
```

```console
gpg --verify hwl.db.tar.gz.sig hwl.db.tar.gz
```

Expected result: Good signature from "HWL OS Repository Signing <dev@hartwell-labs.pl>".

Armored public key: /hwl-os.gpg.

## Built in CI, published under the key

*How it is maintained*

The repo.yml workflow builds packages from the PKGBUILDs in an Arch container on every push that touches hwl-pkgs/. Publishing to gh-pages is conditional and clones the branch, so it never wipes the site or the CNAME.

| Stage | Behaviour |
|---|---|
| Build | Always. Packages are attached to the run as an artifact. |
| Signing | Only with the HWL_REPO_GPG_PASS secret, because the key has a passphrase. |
| Publish | Clone gh-pages, add packages, repo-add --sign, push. |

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/`, `Install` → `https://hwl.hartwell-labs.pl/install/`, `Repository` → `https://hwl.hartwell-labs.pl/repo/`, `Lines` → `https://hwl.hartwell-labs.pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `PL` → `https://hwl.hartwell-labs.pl/pl/repo/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Repository_
   - H1: _Our packages, under our key._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _The [hwl] repository holds only what Arch does not ship. Its database is signed with key 913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41, and signature verifi_
3. **Sekcja `#add`** — *Adding the repository*
   - Kicker: _Setup_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
4. **Sekcja `#packages`** — *Four packages in the repository*
   - Kicker: _Contents_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
5. **Sekcja `#onlyoffice`** — *OnlyOffice outside the repository*
   - Kicker: _Exception_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
6. **Sekcja `#verify`** — *How to check it is really us*
   - Kicker: _Trust_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 2 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
7. **Sekcja `#ci`** — *Built in CI, published under the key*
   - Kicker: _How it is maintained_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel; tekst (1 akapitów)
8. **Footer** — tło `--bg-subtle`, kolumny: Project, Resources, For machines, Company (15 linków), na dobie fine-print z licencją i krajem.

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

