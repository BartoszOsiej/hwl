# HWL OS — stan na 2026-12-10

Dokument do wznowienia pracy: co istnieje, co jest sprawdzone, co czeka.

## 0. Publiczne adresy (od 2026-12-11)

| Co | Adres |
|---|---|
| Strona (EN, domyślna) | https://hwl.hartwell-labs.pl |
| Strona (PL) | https://hwl.hartwell-labs.pl/pl/ |
| Dokumentacja w wiki | https://wiki.hartwell-labs.pl/projects/hwl-os/ |
| Strona: instalacja | https://hwl.hartwell-labs.pl/install/ |
| Strona: repozytorium | https://hwl.hartwell-labs.pl/repo/ |
| Strona: linie | https://hwl.hartwell-labs.pl/lines/ |
| Strona: status | https://hwl.hartwell-labs.pl/status/ |
| Wersje dla maszyn | https://hwl.hartwell-labs.pl/llms.txt (+ `/llms-full.txt`, `/index.md`) |
| Baza repo `[hwl]` | https://hwl.hartwell-labs.pl/x86_64/hwl.db.tar.gz |
| Klucz publiczny | https://hwl.hartwell-labs.pl/hwl-os.gpg |
| ISO + onlyoffice-bin | https://github.com/BartoszOsiej/hwl/releases/tag/v0.1.0 |
| Źródła | https://github.com/BartoszOsiej/hwl |

**Strona:** angielski jest językiem domyślnym (jak na `hartwell-labs.pl`), polskie wersje
pod `/pl/` z `hreflang` i przełącznikiem. Pięć podstron zbudowanych na firmowym design systemie z `hartwell-labs.pl`
(`site/assets/site.css`, Inter + JetBrains Mono, te komponenty, co reszta firmy).
Bliźniaki `.md`, `llms.txt` i `llms-full.txt` generuje `site/tools/build-ai-pages.py`
(ten sam system co na stronie firmowej) — osobne indeksy `llms.txt` dla EN i PL.
Źródła strony są w `site/`, więc strona przestaje być ręcznym HTML-em w `gh-pages`.

**Wiki:** HWL OS jest wpisany w `wiki.hartwell-labs.pl` jako projekt — przegląd,
instalacja, repozytorium i linie (`projects/hwl-os/`), plus wiersz w `Home`,
rejestrze `projects` i sidebarze. Źródło: wiki-repo GitHuba, deploy workerem.

DNS: rekord `hwl` (CNAME → `bartoszosiej.github.io`, **proxied = false**) w strefie
`hartwell-labs.pl` na Cloudflare; certyfikat HTTPS Pages: `approved`.

**CI (`repo.yml`):** buduje wszystkie paczki i zostawia je jako artefakt.
Publikacja na `gh-pages` jest warunkowa — wymaga sekretu `HWL_REPO_GPG_PASS`,
bo klucz repozytorium ma hasło (`generate-key.sh` nie używał `--passphrase ''`).
Bez tego sekretu job kończy się sukcesem z adnotacją i nic nie publikuje.
Workflow klonuje `gh-pages` (nie force-pushuje), żeby nie skasować strony, `CNAME`
i `hwl-os.gpg`.

## 1. Co istnieje w repozytorium

```
hwl-os/          obrazy systemu (mkosi) — 4 linie
  mkosi.conf             wspólna baza
  mkosi.extra/           branding, pacman.conf, skel (rice + tapeta)
  mkosi.finalize         konto, locale, strefa, usługi, nazwa linii
  foal/ gaming/ office/ cyber/   konfiguracje linii
hwl-iso/         profil archiso → bootowalne ISO netinstall
hwl-installer/   instalator TUI (Rust + ratatui), 34 kroki
hwl-pkgs/        PKGBUILD-y: hwl-keyring, hwl-mirrorlist, talus-monitor,
                 hwl-installer, onlyoffice-bin
Plans.md         plan v2: decyzje, polityka ISO, monetyzacja, sprzęt
Point rewards for AI.md    rejestr nagród (suma 7.5)
```

## 2. Artefakty zbudowane dziś

| Artefakt | Rozmiar | Status |
|---|---|---|
| `foal/…raw.zst` | 2.10 GiB | ✔ build OK, warstwa HWL zweryfikowana montowaniem |
| `gaming/…raw.zst` | 3.5 GB | ✔ build OK |
| `office/…raw.zst` | 2.9 GB | ✔ build OK, `PRETTY_NAME` zweryfikowany montowaniem |
| `cyber/…raw.zst` | 3.7 GB | ✔ build OK |
| `hwl-pkgs/hwl-keyring/*.pkg.tar.zst` | 17 KB | ✔ zbudowana |
| `hwl-pkgs/talus-monitor/*.pkg.tar.zst` | 6.7 MB | ✔ zbudowana (sumy z wydania v0.8.6) |
| `hwl-pkgs/hwl-installer/*.pkg.tar.zst` | 356 KB | ✔ zbudowana |
| `hwl-pkgs/onlyoffice-bin/*.pkg.tar.zst` | 368 MB | ✔ zbudowana z oficjalnego .deb 10.0.0-169 |
| `hwl-iso` → `hwl-os-0.1.0-x86_64.iso` | 984 MB | ✔ ISO hybrydowe (BIOS+UEFI); **boot przetestowany w QEMU do prawdziwego roota** |

ISO znajduje się w `/var/tmp/hwl-iso-out/hwl-os-0.1.0-x86_64.iso` (poza repo — artefakt, nie commitować).
UUID nośnika tego builda: `2026-12-11-10-48-50-00` (zmienia się przy każdym buildzie).

Klucz GPG repo: `HWL OS Repository Signing <dev@hartwell-labs.pl>`,
fingerprint **913F6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41**.
Klucz prywatny leży w `~/.gnupg` — **bez hasła**, to klucz deweloperski do wymiany przed
publikacją. Plik publiczny `hwl-os.gpg` jest w paczce `hwl-keyring`.

## 3. Co jest sprawdzone (dowody, nie założenia)

- FOAL: montowanie obrazu → konto `hwl` uid 1000, hash w `/etc/shadow`,
  `~/.config` z rice'em, `display-manager.service → greetd`, NetworkManager,
  `PRETTY_NAME="HWL OS 0.1.0 (FOAL)"`, hostname `hwl`, `Europe/Warsaw`, `locale-archive` 5.4 MB.
- Office: montowanie obrazu → `PRETTY_NAME="HWL OS 0.1.0 (OFFICE)"`.
- Rice: każdy znak spoza ASCII sprawdzony w `cmap` JetBrainsMono Nerd Font (12 262 glify).
- Instalator: `--list` na realnym sprzęcie (ukrywa dysk z rootem), `--dry-run -v` dla 4 linii,
  odmowa startu bez roota, kompilacja bez ostrzeżeń.
- ISO: hybrydowe (MBR + partycja EFI FAT), `BOOTx64.EFI`, wpis `hwl.conf` z poprawnymi
  ścieżkami, squashfs zawiera `hwl-installer`, `talus-tui`, rice i branding LIVE.
  Wpis loadera zweryfikowany na obu warstwach (ISO9660 i partycja EFI): odwołuje się tylko
  do istniejących plików (`vmlinuz-linux-lts`, `initramfs-linux-lts.img`) — linie initrd
  z `intel-ucode.img`/`amd-ucode.img` usunięte, bo tych plików nie ma na ISO.

## 4. Czego NIE sprawdzono

- ISO nie było bootowane z **własnego loadera** (syslinux/systemd-boot) — test w QEMU szedł
  przez `-kernel` z tymi samymi parametrami jądra; sam menedżer bootowania nie był klikany.
- Nie sprawdzono **NetworkManager** w QEMU (brak sieci w maszynie testowej, start usługi
  czekał do timeoutu).
- Instalacja nie została **wykonana** — wymagałaby skasowania dysku.
- TUI instalatora nie był **obejrzany** (brak TTY).
- Wygląd rice'a nie był **obejrzany** (brak sesji Hyprlanda).

## 5. Znane braki i pułapki

1. `VERSION` w obrazach FOAL/Gaming/Office/Cyber mówi jeszcze `(FOAL)` — finalize poprawia,
   ale obrazy nie były przebudowane po poprawce.
2. ~~Repo `[hwl]` nie istnieje na GitHub Pages~~ — **zrobione 2026-12-11**: repo podpisane,
   opublikowane na `gh-pages`, sekcja `[hwl]` odkomentowana w `mkosi.extra/etc/pacman.conf`,
   sekrety `HWL_REPO_GPG_KEY`/`HWL_REPO_GPG_KEY_ID` ustawione w repozytorium.
3. Talus jest w repo `[hwl]`; `onlyoffice-bin` (368 MB) **nie może** iść przez git (limit 100 MB
   na plik) — leży jako asset Release'a i instaluje się przez `pacman -U <url>`.
4. Instalator nie ma LUKS, dual-bootu, wyboru języka; hasło startowe = nazwa użytkownika.
5. mkosi 27: `ExtraTrees=` i `FinalizeScripts=` trzeba podawać jawnie w profilu;
   finalize dostaje katalog obrazu w `$BUILDROOT`, nie w `$1`.
6. archiso: `file_permissions` tylko dla plików z `airootfs`; na partycji EFI ISO **nie ma**
   `intel-ucode.img`/`amd-ucode.img` — wpis loadera nie może ich wymieniać.
7. **Rozwiązane 2026-12-11:** brak `mkinitcpio-archiso` w `packages.x86_64` i brak
   `airootfs/etc/mkinitcpio.conf.d/archiso.conf` → initramfs bez hooka `archiso` nie montował
   squashfs (switch-root fail). Dodano pakiet + hooki; boot w QEMU dochodzi do „Welcome to
   HWL OS 0.1.0 (LIVE)” i montuje `/dev/loop0` jako root.
8. `archisosearchuuid` działa tylko z plikiem-znacznikiem `/boot/<uuid>.uuid` — mkarchiso
   tworzy go przy buildzie ISO; przy testach trzeba brać UUID **z tego konkretnego builda**.
9. Obrazy dysku przekraczają limit 2 GiB Release'a — wydajemy tylko ISO.
10. **Rozwiązane 2026-12-12:** paczki w `[hwl]` leżały **bez podpisów** (`repo-add` podpisał
    tylko bazy), więc `SigLevel = Required` odrzucał każdą z nich — repo wyglądało na
    działające, ale nie dało się z niego zainstalować. Wszystkie paczki i bazy są podpisane,
    sprawdzone czystym `pacman -Sy`/`-Sw`/`-S externum` w osobnym rootfs (sygnatura: good,
    pakiet zainstalowany, `pacman -Q externum` → 4.4.1-1).
11. **Externum 4.4.1** jest domyślnie w każdej linii: paczka w `[hwl]` z wheelu PyPI
    (`python` w bazie), klucz repo w drzewie obrazu, `mkosi.finalize` importuje klucz do
    keyringu pacmana i instaluje paczkę z repo (`HWL_SKIP_REPO_PKGS=1` pomija ten krok).
    Obrazy **nie są jeszcze przebudowane**, więc w żadnym istniejącym `.raw` Externuma nie ma.
    Pierwszy build FOAL (2026-12-12, wieczór) wywalił się na tym kroku: w obrazie nie ma
    `/etc/pacman.d/gnupg` (mkosi weryfikuje paczki własnym keyringiem). Finalize zakłada teraz
    keyring od zera — `pacman-key --init`, `--populate archlinux`, potem nasz klucz — i sprawdza,
    że są w nim oba (test: 184 klucze, `pacman -S externum` w osobnym rootfs przechodzi).
    **Uwaga:** nieudany `mkosi -f` usunął stary `hwl-os-foal_0.1.0.raw.zst`; jedyny artefakt
    FOAL to `/var/tmp/foal.raw` z ręcznymi zmianami w chroot — nie kasować.
12. Kontrakty linii w `check-rice.py`: jądro, pakiety wymagane, pakiety zabronione i `ImageId`
    per linia + wspólny fundament (`python`, Hyprland, greetd, waybar, wofi, mako).
    Kontrakt złapał, że Gaming nie miał **żadnej przeglądarki** — dodany `firefox`.

## 6. Następne kroki (w kolejności)

1. ~~Push repo + sekrety → publikacja `[hwl]`~~ — zrobione.
2. Przebudowa czterech linii: obrazy z 2026-12-10 nie mają `[hwl]`, klucza repo ani
   Externuma. Po przebudowie sprawdzić w VM `pacman -Q externum`, `externum --version`
   i `externum run` na prostym pliku `.ext`.
3. Realna instalacja na osobnym dysku (boot z QEMU już przechodzi do roota).
4. LUKS + dual-boot w instalatorze.
5. Podpięcie `onlyoffice-bin` i `talus-monitor` do list pakietów linii Office/Gaming po publikacji repo.
