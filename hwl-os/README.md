# HWL OS — obrazy

Wersja 0.1.0 (szkic). Base: Arch Linux. Budowa: `mkosi` 27.

## Wymagania na maszynie budującej

```bash
sudo pacman -S --needed mkosi devtools arch-install-scripts squashfs-tools
```

(na tej maszynie `mkosi`, `devtools` i `arch-chroot` są obecnie **niezainstalowane**)

## Budowa

```bash
cd hwl-os/foal    && sudo mkosi build    # obraz FOAL
cd hwl-os/gaming  && sudo mkosi build    # obraz Gaming
```

Wynik: `hwl-os-<linia>_0.1.0.disk.zstd` — zapis na dysk przez instalator lub bezpośrednio:

```bash
zstd -d hwl-os-foal_0.1.0.disk.zstd -o /dev/sdX
```

## Status

| Element | Stan |
| --- | --- |
| Konfiguracja core + FOAL + Gaming | szkic v0.1, składnia zweryfikowana z mkosi(1) 27 |
| **FOAL — pierwszy build** | **OK** (mkosi 27.1): `hwl-os-foal_0.1.0.raw.zst` 1.9 GB, vmlinuz 16 MB, initrd 412 MB, GPT, bootable |
| **Gaming — pierwszy build** | **OK**: `hwl-os-gaming_0.1.0.raw.zst` **3.5 GB** (initrd 434 MB, vmlinuz 18 MB) — przekracza limit 2 GiB Release'a, nie nadaje się na artefakt wydania |
| ISO netinstall (≤ 2 GiB) | **jedyna droga** — obrazy dysku (FOAL 1.9 GB, Gaming 3.5 GB) nie spełniają limitu/reguły lekkości |

### Warstwa HWL — zweryfikowana w obrazie (nie tylko w plikach)

FOAL zbudowany i sprawdzony przez montowanie obrazu:

| Element | Stan |
|---|---|
| Konto `hwl` (uid 1000, grupa `wheel`) | ✔ `hwl:x:1000:1000:HWL User:/home/hwl:/bin/bash` |
| Hasło startowe | ✔ hash yescrypt w `/etc/shadow` — **login: `hwl` / hasło: `hwl`, zmień po pierwszym zalogowaniu** |
| Dotfiles w `~/.config` | ✔ `hypr/ waybar/ foot/ wofi/` (z `/etc/skel`) |
| Display manager | ✔ `display-manager.service → greetd.service` |
| Sieć | ✔ `NetworkManager.service` włączony |
| Tożsamość | ✔ `/etc/os-release` = "HWL OS 0.1.0 (FOAL)", `ID=arch` (zgodność) |
| Hostname / strefa | ✔ `hwl` / `Europe/Warsaw` |
| Locale | ✔ `locale-archive` 5.4 MB (en_US + pl_PL) |
| Branding wizualny | ✔ tapeta `/usr/share/backgrounds/hwl-os/default.jpg`, kolory waybar/foot/wofi |

**Pułapki mkosi 27, na które już się nacięliśmy (nie powtarzać):**
- `mkosi.extra/` i `mkosi.finalize` **nie są auto-wykrywane**, gdy plik główny leży w katalogu profilu — trzeba `ExtraTrees=../mkosi.extra` i `FinalizeScripts=../mkosi.finalize` w każdym profilu.
- Skrypt finalize dostaje katalog obrazu w **`$BUILDROOT`**, nie w `$1`. Użycie `$1` z `set -u` = ciche wyjście z kodem 1.
- `systemctl --root=` przy `enable` ustawia `display-manager.service` (alias), a nie link w `graphical.target.wants` — to jest poprawne, nie szukać `greetd.service` w `wants`.
- `mkosi ... build` bez `--force` kończy się natychmiast, jeśli artefakt już istnieje (kod 0, zero pracy).

**Do zrobienia:** mkosi włącza też `systemd-networkd.service` obok NetworkManagera — dwa stosy sieciowe w jednym obrazie; finalize wyłącza go przy następnym buildzie (linia dodana, jeszcze nieprzebudowana).

### Rice (Hyprland) — co jest w `~/.config`

| Plik | Rola |
|---|---|
| `hypr/hyprland.lua` | **Lua**: od Hyprlanda 0.57 `hyprland.conf` nie jest czytany. Gapy 4/12, zaokrąglenie 12, blur (6/3, xray, vibrancy), cienie, krzywe animacji, gesty swipe (3 palce), reguły warstw (blur pod waybarem i wofi), keybindy sesji/okien/mediów/zrzutów/schowka, `kb_layout=pl` |
| `hypr/hyprlock.conf` | ekran blokady: tapeta z blur, zegar 96 px, data, akcent #00aaff, obsługa Caps Locka i błędnego hasła |
| `hypr/hypridle.conf` | 4 min przygaszenie, 8 min blokada, 15 min suspend |
| `hypr/hyprpaper.conf` | tapeta motywu (`~/.local/share/wallpapers/hwl-<motyw>.jpg`); domyslnie `/usr/share/backgrounds/hwl-os/default.jpg` |
| `waybar/config` + `style.css` | pasek jako linia rysunku technicznego: blok `HWL`, indeksy 01..05, zegar z rozstrzeleniem, telemetria; zero zaokraglen i cieni, jedna hairline pod paskiem |
| `mako/config` | powiadomienia w palecie HWL, krytyczne bez timeoutu |
| `wofi/style.css` | launcher z blur, akcentową ramką i podświetleniem wyboru |
| `foot/foot.ini` | JetBrainsMono Nerd Font 11, padding 14×10, paleta zgodna z akcentem |
| `kdeglobals`, `kcminputrc` | motyw KDE (`HWL`), fonty, ikony `breeze-dark`, kursor `breeze_cursors` — sesja Plasma wygląda jak Hyprland |
| `qt6ct/qt6ct.conf` | aplikacje Qt poza KDE: styl Fusion, paleta `HWL`, ta sama czcionka i ikony |
| `gtk-3.0/`, `gtk-4.0/` | `Adwaita-dark` + `gtk.css` z paletą HWL: Firefox i dialogi GTK nie są już jasne |
| `/usr/share/color-schemes/HWL.colors` | jedno źródło palety dla KDE i Qt (te same wartości co w rice) |
| `/etc/greetd/config.toml` | ekran logowania: greetd + ReGreet pod cage, bez Qt |
| `/usr/share/themes/HWL` | motyw GTK4 w palecie HWL — greeter i aplikacje GTK |

### Motywy — `hwl-theme` (jedno zrodlo palety)

Sesja nie jest zbiorem recznie strojonych plikow: kolory pochodza z jednego pliku
motywu, a wszystkie komponenty sa z niego renderowane.

| Element | Plik |
|---|---|
| Zrodlo prawdy | `mkosi.extra/usr/share/hwl/themes/<motyw>/theme.conf` (same kolory hex) |
| Szablony | `mkosi.extra/usr/share/hwl/templates/*.in` (`{{ACCENT}}`, `{{BG_RGB}}`, ...) |
| Render + przelaczanie | `mkosi.extra/usr/local/bin/hwl-theme` (bash, bez Pythona w obrazie) |
| Tapeta per motyw | `themes/<motyw>/wallpaper.jpg` (generowana `tools/make-wallpaper.py --accent`) |

`hwl-theme set <motyw>` renderuje: waybar, wofi, mako, hyprlock, hyprpaper,
Hyprland (ramki), foot, GTK 3/4, schemat KDE (`~/.local/share/color-schemes`),
kopiuje tapete, przeladowuje Hyprland/waybar (SIGUSR2)/mako i ustawia tapete
w hyprpaperze. Bez restartu sesji i bez logowania ponownie.

Motywy w obrazie:

| Motyw | Akcent | Charakter |
|---|---|---|
| `blueprint` (domyslny) | `#00aaff` | chlodny blekit na grafitcie |
| `ember` | `#ff8a3d` | cieply amber na grafitcie |

Nowy motyw to katalog z `theme.conf` i tapeta — bez zmian w kodzie.
`check-rice.py` pilnuje, ze kazdy motyw ma komplet kluczy, szablony renderuja sie
bez pozostawionych tokenow, a `etc/skel` jest dokladnie wynikiem renderu
motywu `blueprint` (brak rozjazdu miedzy dokumentacja, skel i motywem).

### Ustawienia i skróty (własne, nie stockowe)

`SUPER + ,` otwiera `hwl-settings` — centrum ustawień w motywie HWL, bez
ustawień GNOME/KDE: motyw (lista z `hwl-theme`), tapeta, dźwięk, sieć (nmtui),
jasność, blokada, zrzut ekranu, skróty, informacje o systemie, aktualizacje,
sesja (blokada/wylogowanie/restart/wyłączenie z potwierdzeniem).
`SUPER + /` otwiera `hwl-keys` — pełną mapę skrótów z `/usr/share/hwl/keys.txt`.

| Element | Plik |
|---|---|
| Centrum ustawień | `mkosi.extra/usr/local/bin/hwl-settings` |
| Mapa skrótów (okno) | `mkosi.extra/usr/local/bin/hwl-keys` + `usr/share/hwl/keys.txt` |
| Raport o systemie | `mkosi.extra/usr/local/bin/hwl-info` |
| Bindowanie | `hypr/hyprland.lua`: `comma` → ustawienia, `slash` → skróty |

`check-rice.py` sprawdza, że każdy `hl.bind` z `hyprland.lua` ma odpowiednik
w `keys.txt` — skrót nie może istnieć tylko w kodzie albo tylko w dokumentacji.

**Weryfikacja:** `hwl-os/tools/check-rice.py` (uruchamiany w CI) sprawdza:
`Hyprland --verify-config` na prawdziwym binarce (Hyprland 0.57.2 — wynik `config ok`),
komplet glifów w `cmap` JetBrainsMono Nerd Font, brak kolorów poza paletą,
istnienie plików tapety i ekranu blokady, obecność wymaganych pakietów w każdej linii, zgodność skrótów z `keys.txt`,
spójność `HWL.colors`/`kdeglobals`/`qt6ct` oraz konfigurację greetd.

**Weryfikacja wizualna:** wykonana w QEMU (KVM, `-vga std`, llvmpipe): pasek,
tapeta, wofi, foot i przelaczanie motywow `blueprint`/`ember` na zywo.
Ograniczenie: brak akceleracji GPU, wiec blur jest programowy, a `hyprlock` nie
renderuje tapety (screencopy bez dmabuf) - na sprzetu z GPU do potwierdzenia.

**Uwaga o rozmiarze:** po dodaniu rice obraz FOAL ma **2.10 GiB** (2 252 613 903 B) — o 100 MB ponad limit 2 GiB Release'a. Kolejny argument, że wydajemy netinstall ISO, nie obraz dysku.

### Instalator

`hwl-installer/` — Rust + ratatui, model netinstall (pacstrap), 34 kroki: GPT + btrfs z subwolumenami, pacstrap z listy linii, systemd-boot, konto, usługi, snapper. Szczegóły i status weryfikacji: `hwl-installer/README.md`.

Sprawdzone: kompilacja, wykrywanie dysków (ukrywa dysk z rootem), plan dla wszystkich czterech linii, odmowa bez roota. Niesprawdzone: rysowanie TUI (brak TTY w tej sesji) i faktyczna instalacja.

### Cztery linie — stan buildów

| Linia | Katalog | `raw.zst` | Stan |
|---|---|---|---|
| FOAL | `foal/` | 2.10 GiB | ✔ zbudowana, warstwa HWL zweryfikowana w obrazie |
| Gaming | `gaming/` | 3.5 GB | ✔ zbudowana (bez weryfikacji montowaniem) |
| Office | `office/` | 2.9 GB | ✔ zbudowana: LibreOffice, Papers/Okular, CUPS + HPLIP + SANE + OCR, Thunderbird, Nextcloud, Remmina, czcionki zgodne z metrykami MS |
| Cybersecurity | `cyber/` | 3.7 GB | ✔ zbudowana: 57 paczek — nmap, rustscan, wireshark, aircrack-ng, hashcat, john, hydra, sqlmap, metasploit, exploitdb, radare2, binwalk, ghidra, zaproxy, mitmproxy, bettercap, tor/torsocks/proxychains, lynis |

Każda linia dostaje własną nazwę w `os-release` (`HWL OS 0.1.0 (OFFICE)` itd.) — finalize mapuje `$IMAGE_ID` na nazwę linii.

**Office:** OnlyOffice nie istnieje w repo Archa, a AUR w produkcji jest wyłączony. Nasza paczka `onlyoffice-bin` jest zbudowana, ale waży 368 MB — przekracza limit 100 MB na plik w repozytorium git, więc leży jako asset Release'a (`pacman -U <url>`). Linia Office ma na razie LibreOffice jako bazę zgodności.

**Niespójność do przebudowy:** zbudowane obrazy mają poprawny `PRETTY_NAME` per linia (`HWL OS 0.1.0 (OFFICE)` — sprawdzone montowaniem), ale `VERSION` zostaje `0.1.0 (FOAL)`, bo pochodzi ze statycznego pliku. Finalize poprawia teraz oba pola; wymaga to kolejnego buildu każdej linii (niezrobione, ~20 min/linia).

### Wniosek z dwóch buildów

Model "gotowy obraz dysku w Release" jest **martwy dla Gamingu**: 3.5 GB > 2 GiB limitu GitHuba.
Jedyny artefakt wydania to **netinstall ISO** (nasz stuff + instalator), reszta ciągnięta z mirrorów Archa.
Multilib włącza się przez `Repositories=multilib` w sekcji `[Distribution]` — bez tego `steam` nie istnieje jako cel pacmana.
| Instalator TUI | niezaczęty |
| Repo binarne + GPG | niezaczęte |
| CI | niezaczęte |

## Walidacja pakietów (72 sprawdzone lokalnie, `pacman -Sl`)

Z repo oficjalnych **nie istnieją** i zostały usunięte z manifestów:

| Pakiet | Powód | Zamiennik |
| --- | --- | --- |
| `linux-firmware-ath10k` | firmware ath10k jest w `linux-firmware` | `linux-firmware` |
| `glibc-locale` | nie ma takiej paczki w Archu | `locale-gen` w finalize |
| `retroarch-assets` | assety są w paczce `retroarch` | `retroarch` |
| `protonup-qt` | tylko AUR | własne repo |

Do zbudowania we własnym repo (nie ma w oficjalnych):

- `nvidia-580xx-utils` — **pochodzi z repo `omarchy`**, nie z Archa; Maxwell = legacy 580xx, `nvidia-open` niemożliwe (Turing+)
- `heroic-games-launcher-bin` — AUR (potwierdzone przez AUR RPC)
- `talus-monitor`, `hwl-keyring`, `hwl-mirrorlist` — nasze, jeszcze nie istnieją

Pierwszy realny blocker budowy: brak `hwl-keyring`/`hwl-mirrorlist` (są zakomentowane, więc obraz zbuduje się bez naszego repo, ale bez podpisów).

## Sprzęt referencyjny

### Tier 0 — musi działać (właściciel, zweryfikowane lokalnie)

| Element | Wartość |
| --- | --- |
| Model | Acer Aspire A515-51G (Charmander_KL) |
| CPU | Intel Core i5-8250U, 4C/8T, 15 W |
| GPU | Intel UHD 620 + **NVIDIA GM108M (GeForce 940MX)**, Optimus |
| Panel | 1920×1080, **60 Hz, SDR** |
| Wi-Fi | Qualcomm Atheros **QCA9377** (ath10k) |
| Audio | Sunrise Point-LP HD (Realtek ALC256) |
| RAM | 8 GB |

### Konsekwencje (fakty, nie opinie)

1. **940MX to Maxwell — gałąź legacy 580xx.** `nvidia-open` jest niemożliwe (Turing+). Sterowniki nie będą już rozwijane → docelowo `nouveau`/NVK może być lepsze. Na Tier 0 nie da się zweryfikować „nowoczesnego NVIDIA".
2. **HDR/VRR/fractional scaling są na tym sprzęcie nieweryfikowalne** (panel 60 Hz SDR). Wymóg z decyzji #12 **nie może być oznaczony jako spełniony** bez maszyny Tier 1.
3. **8 GB RAM** — Gaming z KDE + Steam to ryzyko OOM. Dlatego Hyprland jest domyślny, a KDE jest opcją; `zram` obowiązkowy.
4. **QCA9377 + ath10k** — firmware obecny (`QCA9377/hw1.0`), ale to układ znany z rozłączeń. Wymaga testu regresji w każdej linii.
5. **Optimus** — wymaga offloadu (`__NV_PRIME_RENDER_OFFLOAD=1`) i `nvidia-drm.modeset=1`; na Hyprlandzie konfiguracja ręczna.

### Tier 1 — potrzebny do pełnych twierdzeń

Dowolna maszyna z AMD RDNA2+ (walidacja RADV, HDR, VRR, fractional) **lub** NVIDIA Turing+ (`nvidia-open`). Bez tego linia Gaming 1.0 nie może twierdzić „HDR/VRR działa".

## Gry referencyjne do testu 1.0 (dobrane pod 940MX)

1. Hades — 1080p/60, natywny Linux
2. Celeste — natywny Linux
3. Hollow Knight — Proton
4. Portal 2 — natywny Linux
5. RetroArch (SNES/NES) — emulacja

**Poza testem:** wszystko z anty-cheatem jądrowym (LoL/Vanguard, Valorant, Fortnite). Dokumentowane jako ograniczenie zewnętrzne.
