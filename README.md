# HWL OS

Dystrybucja Linuksa oparta na Arch Linuksie, rozwijana w [Hartwell Labs](https://hartwell-labs.pl).
Cztery linie na wspólnym fundamencie, instalator netinstall i własne, podpisane
repozytorium paczek. **Zero AUR w produkcji.**

Strona i repozytorium paczek: **https://hwl.hartwell-labs.pl**
ISO i OnlyOffice: [Releases](https://github.com/BartoszOsiej/hwl/releases)

## Linie

| Linia | Jądro | Do czego |
|---|---|---|
| **FOAL** | `linux-lts` | Codzienny system, projektowany pod 8 GB RAM. Hyprland, bez balastu gamingowego. |
| **Gaming** | `linux-zen` | Steam, Lutris, RetroArch, Wine, gamescope, gamemode, MangoHud, PipeWire niskich opóźnień. |
| **Office** | `linux-lts` | Dokumenty, druk, skan, OCR, poczta, RDP. Fonty o metrykach Worda, OnlyOffice jako nasza paczka. |
| **Cybersecurity** | `linux-lts` | Nmap, Wireshark, Metasploit, hashcat, Ghidra, aircrack-ng, tor, KeePassXC, lynis. |

W każdej linii ten sam pulpit (Hyprland), ten sam rice z `/etc/skel`, ta sama struktura
btrfs i ten sam instalator. Różni się zestaw paczek, nie skróty klawiszowe.

## Instalacja w skrócie

```bash
# 1. ISO (984 MB, BIOS + UEFI)
curl -LO https://github.com/BartoszOsiej/hwl/releases/latest/download/hwl-os-0.1.0-x86_64.iso
sudo dd if=hwl-os-0.1.0-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync

# 2. po zbootowaniu — najpierw plan, potem instalacja
hwl-installer --list
hwl-installer --dry-run -v --disk /dev/nvme0n1 --line foal
hwl-installer

# 3. po instalacji: hasło i repozytorium
passwd
sudo pacman-key --recv-keys 913F6098D9F6C0FA186904402379EFF13B2A5F41
sudo pacman-key --lsign-key 913F6098D9F6C0FA186904402379EFF13B2A5F41
```

Wpis do `/etc/pacman.conf`:

```ini
[hwl]
SigLevel = Required DatabaseOptional
Server = https://hwl.hartwell-labs.pl/$arch
```

Pełna instrukcja: https://hwl.hartwell-labs.pl/install.html

## Repozytorium `[hwl]`

Klucz: `913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41`
(`https://hwl.hartwell-labs.pl/hwl-os.gpg`)

| Paczka | Co to |
|---|---|
| `hwl-keyring` | Klucz PGP repozytorium |
| `hwl-mirrorlist` | Mirrory Archa + konwencja HWL |
| `hwl-installer` | Instalator netinstall (Rust, ratatui) |
| `talus-monitor` | Monitor systemu Talus |
| `onlyoffice-bin` | OnlyOffice Desktop Editors — **asset Release'a**, nie w repo git (368 MB vs limit 100 MB) |

Repo zawiera **tylko to, czego nie ma w Archu** — inaczej Pages przekroczyłby limity.

## Struktura projektu

```
hwl-os/          # cztery linie mkosi (configi, mkosi.extra, mkosi.finalize)
hwl-iso/         # profil archiso: ISO netinstall (BIOS + UEFI)
hwl-installer/   # instalator TUI (Rust + ratatui), źródła
hwl-pkgs/        # PKGBUILD-y paczek z [hwl]
site/            # strona hwl.hartwell-labs.pl + generator .md (llms.txt)
.github/         # CI: budowa paczek i publikacja repo
Plans.md         # plan techniczny i decyzje
STATUS.md        # stan na dziś: co sprawdzone, co nie
```

## Budowanie

Obrazy linii (mkosi, host Arch):

```bash
cd hwl-os/foal && mkosi --force     # albo gaming/office/cyber
```

ISO (archiso):

```bash
sudo mkarchiso -v -w /var/tmp/hwl-iso-work -o /var/tmp/hwl-iso-out hwl-iso
```

Strona (wymaga `pandoc`? nie — tylko Pythona 3): patrz `site/tools/`.

## Stan 0.1.0 — bez marketingowego „production ready”

Sprawdzone: boot ISO w QEMU do live roota, podpis bazy repo (`pacman -Sy` z wymaganą
weryfikacją), obrazy FOAL i Office zamontowane i sprawdzone, instalator w `--list`
i `--dry-run` na realnym sprzęcie, CI na zielono.

Nie testowane: instalacja na dysk, boot przez loader z firmware, NetworkManager
w live, wygląd TUI i rice'a na ekranie, LUKS, dual-boot.

Szczegóły i kolejność kroków: [STATUS.md](STATUS.md).

## Licencja

Kod narzędzi i konfiguracje: MIT. Paczki firm trzecich zachowują własne licencje
(Arch, OnlyOffice, Talus). Nazwa i logo Hartwell Labs nie są objęte licencją MIT.
