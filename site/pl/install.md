---
title: "Instalacja HWL OS — netinstall w TUI"
url: https://hwl.hartwell-labs.pl/pl/install/
canonical: https://hwl.hartwell-labs.pl/pl/install/
lang: pl
page_type: guide
description: "Jak zainstalować HWL OS: pobranie ISO 0.1.0, zapis na nośnik, boot w BIOS/UEFI, instalator netinstall (btrfs, systemd-boot), pierwsze kroki po instalacji i znane ograniczenia."
source_html: https://hwl.hartwell-labs.pl/pl/install/
markdown_twin: https://hwl.hartwell-labs.pl/pl/install.md
last_generated: 2026-12-12
generator: tools/build-ai-pages.py
---

# Instalacja HWL OS — netinstall w TUI

> Maszynowo czytelna wersja strony. Zawiera **pełną treść** oraz, niżej, **specyfikację wyglądu** — na wypadek, gdy AI nie może otworzyć strony.
> Konwencja plików dla AI: https://llmstxt.org — indeks `llms.txt`, wszystko `llms-full.txt`.

---

## Page content

Pomiń do treści
*Instalacja*

# Netinstall w konsoli, bez klikania w ciemno.

Instalator pokazuje plan przed wykonaniem. Domyślnie bierze cały dysk: 512 MB partycji EFI i resztę jako btrfs z subwolumenami. Nie ma ekranu wyboru języka ani LUKS-a — to jeszcze nie te wydania.

## Pobierz ISO

*Krok 1*

Wydanie 0.1.0, 984 MiB. Boot w BIOS i UEFI, konsola live z instalatorem.

```console
curl -LO https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso
```

Zapisz nośnik poprawnie.
 Zapis przez 
dd
 na zły dysk jest
      nieodwracalny. Sprawdź 
lsblk
 dwa razy — partycja, nie dysk z danymi.
    

```console
lsblk
```

```console
sudo dd if=hwl-os-0.1.0-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

## Uruchom instalator

*Krok 2*

Po zbootowaniu z nośnika jesteś w konsoli jako root. Instalator odmawia startu bez roota i nie pokaże dysku, na którym stoi aktualnie uruchomiony system.

```console
hwl-installer --list
```

Lista pokazuje tylko dyski nadające się na instalację — dysk z rootem i /boot jest ukryty, także gdy root siedzi na LVM lub dm.

```console
hwl-installer --dry-run -v --disk /dev/nvme0n1 --line gaming
```

--dry-run wypisuje 34 kroki i pełne polecenia, nic nie dotykając. Linie: foal, gaming, office, cyber.

```console
hwl-installer
```

Tryb interaktywny: wybór linii, dysku, hostname i hasła, potem ekran potwierdzenia — instalacja rusza dopiero po wpisaniu pełnej ścieżki dysku.

| Co robi instalator | Szczegół |
|---|---|
| Partycjonowanie | GPT: 512 MiB EFI (ef00) + resztę jako btrfs (8304) |
| Btrfs | @, @home, @snapshots, @log, @cache, compress=zstd:3,noatime |
| Paczki | pacstrap z list linii, wszystko z oficjalnych mirrorów Archa |
| Konfiguracja | fstab po UUID, strefa czasu, locale, hostname, PRETTY_NAME z nazwą linii |
| Boot | systemd-boot i wpis hwl.conf z jądrem LTS i mikrokodem |
| Konto | hwl w grupie wheel, sudoers, rice z /etc/skel |
| Usługi | NetworkManager, timesyncd, fstrim, greetd; snapper na @snapshots |

## Pierwsze minuty po instalacji

*Krok 3*

Hasło startowe to nazwa użytkownika. Zmień je od razu, potem dodaj repozytorium.

```console
passwd
```

```console
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

```console
sudo pacman-key --lsign-key 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

Dalej wpis [hwl] w /etc/pacman.conf — gotowy fragment jest na stronie Repozytorium.

## Ograniczenia 0.1.0 — bez owijania

*Zanim zainstalujesz*

| Ograniczenie | Co to znaczy w praktyce |
|---|---|
| Cały dysk | Brak dual-bootu. Instalator nie dzieli dysku z istniejącym systemem. |
| Bez LUKS | Szyfrowanie dysku jest w planie, nie w tym wydaniu. |
| Stałe locale | pl_PL.UTF-8, Europe/Warsaw, klawiatura pl — bez ekranu wyboru. |
| Hasło startowe | Równe nazwie użytkownika. Zmiana to pierwsza czynność po instalacji. |
| Instalacja nietestowana na sprzęcie | Sprawdzone: --list i --dry-run na realnym dysku, boot ISO w QEMU. Pełna instalacja na dysk nie została jeszcze wykonana. |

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
   - Elementy: `HWL OS` → `https://hwl.hartwell-labs.pl/pl/`, `Instalacja` → `https://hwl.hartwell-labs.pl/pl/install/`, `Repozytorium` → `https://hwl.hartwell-labs.pl/pl/repo/`, `Linie` → `https://hwl.hartwell-labs.pl/pl/lines/`, `Status` → `https://hwl.hartwell-labs.pl/pl/status/`, `Hartwell Labs ↗` → `https://hartwell-labs.pl`, `EN` → `https://hwl.hartwell-labs.pl/install/`, `GitHub ↗` → `https://github.com/BartoszOsiej/hwl`
2. **Hero** — blok `max-width: 760px`, padding `88px 0 72px`.
   - Eyebrow (kicker, `--txt-3`, wersaliki): _Instalacja_
   - H1: _Netinstall w konsoli, bez klikania w ciemno._ (krój 44–68px, `letter-spacing: -.02em`)
   - Lede (`--txt-2`, ~19px): _Instalator pokazuje plan przed wykonaniem. Domyślnie bierze cały dysk: 512 MB partycji EFI i resztę jako btrfs z subwolumenami. Nie ma ekranu wyboru języka ani _
3. **Sekcja `#pobierz`** — *Pobierz ISO*
   - Kicker: _Krok 1_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
4. **Sekcja `#instalator`** — *Uruchom instalator*
   - Kicker: _Krok 2_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka); 1 tabel
5. **Sekcja `#po`** — *Pierwsze minuty po instalacji*
   - Kicker: _Krok 3_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 3 bloków `.cmd` (ciemny kod `#0f172a`, przycisk **COPY** kopiujący do schowka)
6. **Sekcja `#ograniczenia`** — *Ograniczenia 0.1.0 — bez owijania*
   - Kicker: _Zanim zainstalujesz_ (11–12px, wersaliki, `--txt-3`)
   - Zawartość: 1 tabel
7. **Footer** — tło `--bg-subtle`, kolumny: Projekt, Zasoby, Dla maszyn, Firma (15 linków), na dobie fine-print z licencją i krajem.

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

