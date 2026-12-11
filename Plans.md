# Plans.md — HWL OS

Projekt: **HWL OS** (Hartwell Labs OS) — publiczna, monetyzowana dystrybucja Linuksa oparta na Arch Linux.
Wersja planu: **2.0** (po decyzjach właściciela). Plan FreeBSD i poprzednie warianty — usunięte.

---

## 0. Decyzje przyjęte (stan zamknięty)

| # | Decyzja | Wartość |
| --- | --- | --- |
| 1 | Zasięg | **publiczna dystrybucja** (nie „dla siebie”) |
| 2 | Sprzęt | AMD **i** NVIDIA; wsparcie startuje od laptopa właściciela, potem rozszerzane |
| 3 | Gaming | tylko to, co realnie działa; **bez obiecywania anty-cheatów** (LoL/Vanguard = nie zadziała) |
| 4 | Zespół | solo + pełna automatyzacja (agent AI jako wykonawca) |
| 5 | v1.0 | **FOAL + Gaming**, obraz + własny instalator |
| 6 | Nazwa | **HWL OS**, producent: Hartwell Labs |
| 7 | Model | monetyzacja: **Pro** (bez paywallowania funkcji OS) |
| 8 | Języki | **English first, Polish second** (i18n od dnia 1) |
| 9 | Pulpit | **Hyprland domyślnie**, KDE jako wybór w instalatorze |
| 10 | Gaming stack | Steam, Heroic, RetroArch, Lutris (opcjonalnie); wzorce z Omarchy |
| 11 | Streaming/handheld | linia Gaming, **po 1.0** |
| 12 | HDR/VRR/fractional | wymagane, ale zależne od wybranego pulpitu (pełnia na KDE) |
| 13 | Office | LibreOffice (+ OnlyOffice dla zgodności) |
| 14 | Korporacja | AD/LDAP, SMB, drukarki, VPN, RDP — tak |
| 15 | e-dowód / podpis kwalifikowany | **poza zakresem 1.0** |
| 16 | Cyber | pentest toolset + **Talus Process Monitor** (licencja enterprise) we wszystkich liniach |
| 17 | Izolacja | lekka, wbudowana, „nie da się zepsuć systemu bawiąc się w hakera” |
| 18 | Appliance sieciowy | **nie** — poza zakresem projektu |
| 19 | Hosting | **GitHub only**: Pages = repo `[hwl]` pod `hwl.hartwell-labs.pl` (Cloudflare DNS, proxied=false), Releases = ISO (R2 zajęty przez Talusa) |
| 20 | Kadencja | ustalana operacyjnie, nie z góry |
| 21 | Instalator | **własny** |
| 22 | GPG | własne klucze i podpisy od dnia 1 |

---

## 1. Korekty merytoryczne (must-know, zanim zaczniemy)

### 1.1 LibreOffice **nie jest** 1:1 z MS Office

To najczęstsze nieporozumienie w projektach „zastąpmy Windows”. LibreOffice **nie jest** darmowym MS Office:

- formaty DOCX/XLSX/PPTX są w nim **odwrotnie inżynierowane** — otwiera je dobrze, ale przy złożonej treści (styl nagłówków, tabele przestawne, makra VBA, komentarze w recenzji, wykresy) **rozjeżdża formatowanie**;
- brak natywnej obsługi VBA (jest emulacja częściowa), brak pełnej obsługi MS SharePoint/OneDrive w stylu natywnym.

**Wniosek projektowy:** linię Office budujemy na **OnlyOffice** jako domyślnym edytorze zgodnościowym (jego silnik to praktycznie ten sam renderer, co MS — zgodność jest realnie wyższa), z LibreOffice jako alternatywą i domyślnym dla ODF. Komunikat marketingowy musi brzmieć „kompatybilny w praktyce”, a nie „1:1”, bo inaczej pierwszy klient z makrem w Excelu zabije opinię produktu.

### 1.2 Hyprland domyślnie + „HDR/VRR wymagane” to konflikt

Hyprland ma HDR i VRR, ale **nie ma** dojrzałego fractional scalingu i wielomonitorowej ergonomii w jakości KDE, a jego API zmienia się między wersjami (breaking changes).

**Wniosek:** Hyprland zostaje domyślny (to wyróżnik i estetyka), ale **pełne HDR/VRR/fractional traktujemy jako gwarantowane na KDE**, a na Hyprlandzie jako „best effort”. Inaczej złożymy obietnicę, której nie dowieziemy.

### 1.3 GitHub jako hosting repo — limit, który trzeba obejść

GitHub Releases: limit **2 GB na plik** i brak delty — każde wydanie to pełne pobranie. GitHub Pages: limity transferu przy dużym repo.

**Wniosek (decyzja podjęta): hosting wyłącznie GitHub.** R2 zajęty przez Talusa i nie ruszamy go; `download.hartwell-labs.pl` nie jest hostem OS-a.

Układ:

```
github.com/hartwell-labs/hwl-os       # źródła, manifesty, CI
  └── gh-pages/x86_64/                # repo pacman [hwl]: db.tar.zst + paczki + .sig
  └── Releases                        # obrazy ISO per linia
```

**Zasada, która ratuje ten model:** repo `[hwl]` zawiera **tylko nasze paczki** — `hwl-keyring`, `hwl-mirrorlist`, `talus-monitor`, `heroic-games-launcher-bin`, `nvidia-580xx-*`. Wszystko inne idzie z oficjalnych mirrorów Archa. Dzięki temu Pages nie zbliża się do limitu.

Limity, które trzeba znać (i które kształtują wydania):

| Limit | Wartość | Konsekwencja |
| --- | --- | --- |
| GitHub Pages — rozmiar site | ~1 GB | repo tylko z naszymi paczkami, nie z całym Archiem |
| GitHub Pages — transfer | ~100 GB/mies. (miękki) | mała dystrybucja uciągnie; przy wzroście wracamy do tematu |
| GitHub Releases — plik | 2 GB | gaming ISO może przekroczyć → dzielenie na części lub `squashfs` + pobieranie przy instalacji |
| HTTP Range | obsługiwane (Pages i Releases) | `zsync`/`curl -C -` zadziała — do potwierdzenia `curl -I` przy 1. wydaniu |

Konto/repo publiczne jest wymagane dla Pages — przy publicznym projekcie to nie problem.

### 1.4 Talus — ustalenia z publicznego repo (zweryfikowane)

Repo: `github.com/Hartwell-Labs/talus-process-monitor` (publiczne, MIT + `LICENSE.commercial`).

| Fakt | Wartość |
| --- | --- |
| Język | Rust, eBPF przez Aya (`talus-ebpf.o`) |
| Artefakty v0.8.6 | `talus-tui` 6.6 MB, `talus-web` 6.6 MB, `talus-installer` 3.8 MB, `talus-ebpf.o` 0.03 MB |
| Razem | **~17 MB** |
| Licencja główna | **MIT** (Copyright 2026 Bartosz Osiej) → redystrybucja w ISO dozwolona, wymagane zachowanie noty |
| Keygen | `license-keygen/` (Rust, Ed25519) — **publiczny kod, klucz prywatny lokalnie** w `~/.secrets/talus/license-keys/signing_key.json` (0700) |

**Korekta mojego wcześniejszego ostrzeżenia:** krzyknąłem „katastrofa”, zanim sprawdziłem. Kod keygena w publicznym repo **nie jest problemem** — to narzędzie generujące parę kluczy (Ed25519), a klucz prywatny leży lokalnie, nie w repo. Ryzyko powstaje tylko wtedy, gdy ktoś zacommituje `signing_key.json` — i to jest jedyna rzecz do pilnowania (`.gitignore` + hook).

**Decyzja właściciela (zamknięta): do HWL OS pakujemy wersję ENTERPRISE Talusa**, we wszystkich czterech liniach. Talus jest własnością właściciela (Hartwell Labs), więc warunki dystrybucji ustala on sam — nie ma tu negocjacji licencyjnych ani pytań do rozstrzygania.

Praktyka w obrazie: binarki enterprise + `LICENSE.commercial` + `NOTICE` obecne w systemie, licencja wstrzykiwana z klucza lokalnego. Temat zamknięty.

**Do zrobienia (techniczne, nie prawne):** payload licencji (plan, TTL, machine-id?) — do pipeline’u wstrzykiwania.

---

## 2. Base: **Arch Linux** (potwierdzone)

Uzasadnienie bez zmian: najczystsza baza, najświeższe jądro/Mesa (krytyczne dla gamingu), `mkosi` w `extra`, AUR/BlackArch jako ekosystem, pełna kontrola składu.

**Stabilność nie pochodzi z Archa** — pochodzi z warstwy wydawniczej: pinowanie przez `archive.archlinux.org`, obrazy budowane i testowane w CI, btrfs + `snapper` + rollback.

**Prawnie:** polityka znaku towarowego Arch zabrania używania „Arch” w nazwie dystrybucji. „HWL OS” jest OK; w materiałach piszemy „based on Arch Linux”.

---

## 3. Cztery linie

```
CORE (jeden): kernel + systemd + pipewire + mesa + pacman + btrfs/snapper + Talus
  ├── GAMING   → Steam, Heroic, RetroArch, Lutris; Hyprland/KDE; kanał edge
  ├── OFFICE   → OnlyOffice + LibreOffice, CUPS, AD/LDAP, VPN, RDP; pinned; zero AUR
  ├── CYBER    → pentest (BlackArch), linux-hardened, AppArmor, eBPF, sandbox
  └── FOAL     → minimum, linux-lts, miesięcznie; wzorzec jakości
```

### GAMING
- jądro: `linux-zen`/low-latency + `ntsync`
- GPU: Mesa (najnowsza), RADV/ANV, NVIDIA proprietary oraz `nvidia-open`
- sesje: **Hyprland (domyślnie)** i **KDE Plasma** (HDR/VRR/fractional w pełni)
- stack: Steam, Heroic, RetroArch, opcjonalnie Lutris; Gamescope jako opcja
- instrumentacja: `mangohud`, `gamemode`
- kadencja: najszybsza, kanał `edge`, smoke test na 5 grach referencyjnych
- **komunikat:** „działa to, co działa” — anty-cheaty jądrowe (Vanguard) są poza naszą kontrolą i mówimy to wprost w dokumentacji

### OFFICE
- jądro: `linux-lts`, bez eksperymentów
- biuro: **OnlyOffice domyślnie**, LibreOffice dla ODF; fonty (licencja do sprawdzenia przed dystrybucją!)
- druk/skan: CUPS + IPP Everywhere, SANE
- korporacja: `realmd`/`sssd`, Samba, `openconnect`/StrongSwan, `freerdp`/`remmina`
- polityka: **zero AUR**, wyłącznie własne podpisane repo, karencja 30 dni

### CYBERSECURITY
- jądro: `linux-hardened`
- hardening: AppArmor, `auditd`, LUKS2/TPM2, Secure Boot z własnym kluczem
- toolset: repo **BlackArch** (nmap, metasploit, wireshark, aircrack-ng, burp) — dodatkowe repo, nie osobna dystrybucja
- telemetria: **Talus Process Monitor** (enterprise) — wspólny z innymi liniami
- **izolacja „nie do zepsucia”** (patrz sekcja 4)

### FOAL
- `linux-lts`, minimum pakietów, miesięczne aktualizacje
- rola: domyślny obraz referencyjny i wzorzec jakości — co psuje FOAL, nie wchodzi nigdzie

---

## 4. Izolacja lekka, ale twarda (wymóg #17)

Cel: „nawet ktoś bawiący się w hakera nie rozwali systemu”, przy zerowym narzucie wydajności.

Warstwy (od najtańszej):
1. **`/` read-only** (btrfs ro lub erofs na obrazie) — nie da się nadpisać binarek, `/etc` przez overlay;
2. **brak roota domyślnie** — `sudo` tylko dla jawnych operacji; instalacja pakietów nie wymaga roota w sesji;
3. **sandbox per-tool**: `bubblewrap` + user namespaces + seccomp (nie VM — VM to ciężar); narzędzia pentestowe uruchamiane w profilu z odciętym `/home` i siecią per-profil;
4. **snapshot przed każdą operacją systemową** (`snapper` pre/post) + rollback z menu bootowania;
5. **Talus** jako warstwa detekcji: alert, gdy proces robi coś, czego robić nie powinien.

To jest realna robota tej linii — nie kolekcja narzędzi, tylko **architektura, w której narzędzia nie mogą zaszkodzić**.

---

## 5. Polityka ISO i instalator (decyzja właściciela: ISO maksymalnie lekkie)

Trzy zasady, nienegocjowalne:

1. **Na ISO wchodzi tylko to, co nasze** — instalator, klucze GPG, mirrorlist, branding, configi Hyprland/KDE, `hwl-*`.
2. **Wszystko oficjalne** (base, jądro, Mesa, DE, Firefox, Steam) jest ciągnięte **z oficjalnych mirrorów Archa w trakcie instalacji**.
3. **Jeśli nasza paczka > 1 GB — nie ma jej na ISO.** Instalator dociąga ją z naszego repo (albo buduje lokalnie) już na dysku docelowym.

**Budżet ISO: twardy sufit 2 GiB** (limit pojedynczego assetu w GitHub Release), cel operacyjny 600–900 MB. CI odrzuca build powyżej 2 GiB — to gate, nie życzenie. Kompresja: squashfs/erofs + zstd. Reguła 1 GB obowiązuje osobno: pojedynczy **nasz artefakt/paczka** powyżej 1 GB nie wchodzi do wydania, tylko jest dociągany przy instalacji.

**Zmierzone przy pierwszych buildach (2026-12-10):** Gaming `raw.zst` = **3.5 GB** (initrd 434 MB) — czyli model "gotowy obraz dysku w Release" jest niemożliwy dla Gamingu (3.5 GB > 2 GiB). Wniosek wiążący: wydajemy **wyłącznie netinstall ISO**; obrazy dysku zostają jako artefakt deweloperski/QA, nigdy jako plik wydania. FOAL: obraz dysku 1.9 GB (`raw.zst`), z czego initrd **431 MB** (60 MB base + 371 MB "kernel modules initrd" generowany przez mkosi). To blisko limitu ESP (typowy ESP 512 MB) — na ISO trzeba to ciąć. Kierunek: `KernelInitrdModules=` ograniczone do modułów potrzebnych do zamontowania roota (storage, fs, dm-crypt, hid) zamiast generycznego zestawu mkosi-initrd.

**Reguła „> 1 GB” nie zadziała w praktyce:** największy nasz składnik to Talus — `talus-tui` 6.6 MB + `talus-web` 6.6 MB + `talus-installer` 3.8 MB + `talus-ebpf.o` 0.03 MB ≈ **17 MB**. Świadomie trzymamy regułę jako zabezpieczenie na przyszłość, ale dziś nic jej nie uruchamia.

**Wymagania Talusa w obrazie:** jądro z `CONFIG_DEBUG_INFO_BTF` (BTF jest w archowych `linux`/`linux-lts`/`linux-zen`) + uprawnienia `CAP_BPF`/`CAP_PERFMON` dla usługi, bez modułów jądra.

### Korekta wcześniejszej rekomendacji

Poprzednio twierdziłem, że instalator powinien być **writerem obrazu** (dd, model Bazzite) — „10× mniej pracy”. **To jest unieważnione** przez decyzję o lekkim ISO: obraz z całym Archiem ma 3–4 GB, czyli łamie zasadę nr 1 i 3 z zapasem.

Instalator wraca do modelu **pakietowego (pacstrap-style)**, jak `archinstall`. Jest więcej pracy niż `dd`, ale to jedyny sposób na ISO < 1 GB.

### Flow instalatora

1. Boot live ISO (nasz squashfs, Hyprland + terminal).
2. Partycjonowanie, LUKS2 (opcjonalnie), subvolumeny btrfs.
3. `pacstrap`: `base` + jądro z **oficjalnych mirrorów** + `[hwl]` z GitHub Pages.
4. Wybór linii i pulpitu: **FOAL/Gaming × Hyprland/KDE**.
5. Nasza warstwa: dotfiles, `sddm`, mirrorlist, keyring, locale (EN/PL).
6. Wstrzyknięcie licencji Talusa (z klucza lokalnego, nie z repo).
7. Pierwszy boot: start Talusa + ewentualne dociągnięcie składników „> 1 GB”.

Technologia: Rust + `ratatui` (TUI) w 1.0, GUI później. `archinstall` = referencja logiki, nie zależność.

**Konsekwencja do udokumentowania:** instalacja wymaga **internetu** (netinstall). Wariant offline = osobny obraz, nie 1.0.

---

## 6. Monetyzacja bez wkurzania community

**Zasada żelazna: żadna funkcja systemu nie jest za paywallem.** Płacisz za czas, przepustowość i narzędzia enterprise — nie za odblokowanie HDR-a.

Co sprzedajemy:
1. **HWL Pro — supporter**: wpis na liście wspierających w „About”, odznaka w neofetch/fastfetch, wczesny dostęp do kanału `edge` (opt-in). Czysto prestiżowe, zero funkcji odbieranych.
2. **Wydłużone okno wsparcia** dla linii Office/Cyber: Pro = 24 mies. łat bezpieczeństwa, community = 9–12 mies. (czas, nie funkcja).
3. **Talus Fleet** — panel webowy do zarządzania flotą, alerty, polityki. Osobny produkt SaaS, nie blokada w OS.
4. **Wsparcie komercyjne SLA** (e-mail/priority) — klasyka, nikogo nie dziwi.
5. **Certyfikowany sprzęt**: sprzedaż/preinstalacja HWL OS na maszynach (marża sprzętowa).
6. **Szkolenia i wdrożenia** dla firm (Office/Cyber).
7. **Merch + darowizny** (Ko-fi już masz).

Czego **nie robimy** (to właśnie wkurza community): telemetria sprzedawana, DRM w instalatorze, paywall na aktualizacje bezpieczeństwa, zamknięte sterowniki bez jasnej informacji, „Pro tylko dla Pro” w kodzie GPL bez ujawnienia źródeł. Sprzedawać GPL **wolno** — ukrywać zmiany w GPL **nie wolno**.

---

## 7. i18n: English first, Polish second

- wszystkie stringi w instalatorze i powłoce przez `gettext`/`fluent` od pierwszego commita (nie „dodamy później” — to najczęstszy błąd);
- EN = język źródłowy, PL = pierwsze tłumaczenie, potem społeczność (Weblate/Crowdin);
- dokumentacja EN, potem PL; uwaga na polskie znaki w TUI (UTF-8 + czcionka z PL glifami — test na `ł`, `ą`, `ż`).

---

## 8. Wzorce z Omarchy

Omarchy = Arch + Hyprland + instalator jedną komendą + dopracowane dotfiles. Bierzemy **wzorce**, nie kod:
- struktura `omarchy-*` jako komendy-pomocniki (np. `hwl-theme`, `hwl-install-gaming`);
- podejście „jedna komenda = gotowy pulpit”;
- konfiguracja Hyprlanda jako punkt wyjścia.
**Przed reużyciem kodu: sprawdzić licencję repo Omarchy i zachować wymagane atrybucje.** Kopiowanie bez sprawdzenia licencji = problem prawny w produkcie komercyjnym.

---

## 9. Kryterium „gotowe” (odpowiedź na #23)

**HWL OS 1.0 jest gotowy, gdy spełnia wszystkie poniższe — nie „gdy wygląda dobrze”:**

1. Instalator od zera do pulpitu na **dwóch referencyjnych maszynach** (AMD i NVIDIA) w < 15 min, bez konsoli.
2. Startuje Hyprland **i** KDE, wybór w instalatorze działa, sesja nie wymaga ręcznej naprawy.
3. Działa **5 gier referencyjnych** ze Steama + Heroic + RetroArch (lista zamrożona przed testem).
4. OnlyOffice otwiera i zapisuje DOCX/XLSX/PPTX bez utraty formatowania w teście 10 dokumentów.
5. Repo podpisane GPG, `pacman -Syu` przechodzi, **rollback działa** po celowo zepsutej aktualizacji.
6. Talus jest w obrazie i raportuje do panelu.
7. Interfejs w EN i PL, polskie znaki nie rozjeżdżają TUI.
8. **Test „oddaj koledze”**: zainstaluje i użyje bez telefonu do Ciebie.

Punkt 8 jest nadrzędny — reszta to warunki konieczne.

---

## 10. Kolejność realizacji

1. **FOAL minimalny** — obraz `mkosi`, boot, `pacman -Syu`, snapshot, rollback.
2. **Repo + GPG** — zanim dojdzie pierwsza własna paczka.
3. **CI** — jedno polecenie = obraz + smoke test w VM.
4. **Instalator TUI (writer obrazu)** — partycje, LUKS, wybór DE, locale, licencja Talusa.
5. **Gaming** — Hyprland, Steam/Heroic/RetroArch, Mesa/NVIDIA, testy gier.
6. **Talus w obrazie** (pipeline licencji, nie keygen).
7. **Office** — OnlyOffice, druk, AD/VPN.
8. **Cyber** — BlackArch, hardened, sandbox.
9. **Strona, monetyzacja, Pro**.

---

## 11. Sprzęt referencyjny (odczytany lokalnie, nie z deklaracji)

### Tier 0 — musi działać (laptop właściciela, Omarchy 4.6.1, kernel 7.3.6)

| Element | Wartość |
| --- | --- |
| Model | Acer Aspire A515-51G (Charmander_KL) |
| CPU | Intel Core i5-8250U, 4C/8T, 15 W |
| GPU | Intel UHD 620 + **NVIDIA GM108M (GeForce 940MX)**, Optimus |
| Panel | 1920×1080, **60 Hz, SDR** (eDP-1) |
| Wi-Fi | Qualcomm Atheros **QCA9377** (ath10k, firmware obecny) |
| Audio | Sunrise Point-LP HD (Realtek ALC256) |
| RAM | 8 GB (7 GB widoczne), dysk 222 GB / 117 GB wolne |

### Wnioski twarde (zmieniają obietnice produktu)

1. **940MX = Maxwell = gałąź legacy 580xx** (na tej maszynie `nvidia-580xx-utils` pochodzi z repo Omarchy, nie z Archa). `nvidia-open` niemożliwe — wymaga Turing+. Sterowniki nie będą rozwijane → docelowo `nouveau`/NVK może być lepsze. **Tier 0 nie waliduje „nowoczesnego NVIDIA”.**
2. **HDR/VRR/fractional scaling są na Tier 0 nieweryfikowalne** (panel 60 Hz SDR). Wymóg #12 nie może być oznaczony jako spełniony w 1.0 bez maszyny Tier 1.
3. **8 GB RAM** — Gaming + KDE + Steam to ryzyko OOM. Dlatego Hyprland jest domyślny, KDE jest opcją, a `zram` obowiązkowy.
4. **QCA9377/ath10k** — układ znany z rozłączeń; wymaga testu regresji w każdej linii.
5. **Optimus** — wymaga offloadu (`__NV_PRIME_RENDER_OFFLOAD=1`) i `nvidia-drm.modeset=1`; na Hyprlandzie konfiguracja ręczna.
6. **Gry referencyjne dobrane pod 940MX:** Hades, Celeste, Hollow Knight (Proton), Portal 2, RetroArch. Anty-cheaty jądrowe — poza testem, jako ograniczenie zewnętrzne.

### Tier 1 — potrzebny do pełnych twierdzeń

AMD RDNA2+ (RADV, HDR, VRR, fractional) **lub** NVIDIA Turing+ (`nvidia-open`). Bez tego linia Gaming 1.0 nie może twierdzić „HDR/VRR działa”.

### Co realnie jeszcze otwarte

1. **Format licencji Talusa** (algorytm, payload, TTL) — blocker pipeline’u licencji.
2. **Decyzja o maszynie Tier 1** (kupno/wirtualka z GPU passthrough) — blocker twierdzeń HDR/VRR.

---

## 12. Artefakty (stan na teraz)

| Plik | Zawartość |
| --- | --- |
| `hwl-os/mkosi.conf` | rdzeń: jądro-agnostyczne minimum, sieć, audio, btrfs/snapper |
| `hwl-os/foal/mkosi.conf` | linia FOAL: `linux-lts`, Hyprland, druk/skan |
| `hwl-os/gaming/mkosi.conf` | linia Gaming: `linux-zen`, Steam/Lutris/RetroArch, iGPU Intel |
| `hwl-os/README.md` | instrukcja budowy, walidacja 72 paczek, sprzęt, gry referencyjne |

Walidacja lokalna (`pacman -Sl`, AUR RPC) wykryła i usunęła 4 nieistniejące paczki; `nvidia-580xx`, `heroic`, `protonup-qt`, `talus-monitor`, `hwl-keyring`, `hwl-mirrorlist` są zakomentowane jako „do zbudowania we własnym repo”. Składnia mkosi poprawiona: `Include=` jest sekcją `[Include]`.

---

## Punkty nagrody

| Data | Zadanie | Punkty | Nagroda |
| --- | --- | :---: | :---: |
| 2026-12-10 | Wybór base + projekt 4 linii + zapobieżenie błędowi (FreeBSD jako fundament) | 1 | * |
| 2026-12-10 | Decyzje właściciela + korekty ryzyk + polityka lekkiego ISO (unieważnienie modelu dd) | 1 | * |
