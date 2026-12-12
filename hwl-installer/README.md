# hwl-installer

Instalator HWL OS — netinstall, TUI w Rust (ratatui). Model `pacstrap`, nie zapis obrazu.

## Użycie

```bash
hwl-installer --list                                  # dyski nadające się na instalację
hwl-installer --dry-run --disk /dev/sda --line foal   # plan bez dotykania dysku
hwl-installer --dry-run -v --disk /dev/nvme0n1 --line gaming   # plan + pełne polecenia
hwl-installer                                         # tryb interaktywny (root)
```

Linie: `foal`, `gaming`, `office`, `cyber`.

## Co robi

1. **Partycjonowanie** — GPT: 512 MB EFI (`ef00`) + reszta jako btrfs (`8304`).
2. **btrfs** — subwolumeny `@`, `@home`, `@snapshots`, `@log`, `@cache`, montowane z `compress=zstd:3,noatime`.
3. **pacstrap** — pakiety linii z list w `data/*.pkgs` (generowane z `hwl-os/*/mkosi.conf`), wszystko z oficjalnych mirrorów Archa.
4. **Konfiguracja** — fstab po UUID, strefa czasu, locale, hostname, `PRETTY_NAME` z nazwą linii.
5. **Boot** — systemd-boot + wpis `hwl.conf` z jądrem LTS i microcode.
6. **Konto** — użytkownik `hwl` w grupie `wheel`, `%wheel` w sudoers, kopia rice'a z `/etc/skel`.
7. **Usługi** — NetworkManager, timesyncd, fstrim, greetd; snapper na `@snapshots`.

## Bezpieczeństwo

- Dysk, na którym stoi uruchomiony system, jest **wykluczony** z listy (także gdy root jest na LVM/dm).
- Instalacja startuje dopiero po wpisaniu pełnej ścieżki dysku na ekranie potwierdzenia.
- Bez roota instalator odmawia startu (tryby `--list` i `--dry-run` działają bez roota).

## Co jest sprawdzone, a co nie

**Sprawdzone:**
- kompilacja (`cargo build --release`), zero ostrzeżeń;
- `--list` na realnym sprzęcie: poprawnie pokazuje tylko dysk bez systemu, ukrywa dysk z rootem i `/boot`;
- `--dry-run -v` dla wszystkich linii: 34 kroki, poprawne nazwy partycji (`/dev/nvme0n1p1`, `/dev/sda1`);
- odmowa uruchomienia bez roota (kod 1).

**Niesprawdzone:**
- **Rysowanie TUI** — nie udało się uruchomić interfejsu w tej sesji (brak prawdziwego TTY); wygląd ekranów nie był obejrzany;
- **faktyczna instalacja** — nie wykonana, bo wymagałaby skasowania dysku tej maszyny;
- `bootctl install` na realnym firmware, poprawność wpisu rozruchowego w praktyce.

## Znane ograniczenia

- Brak ekranu wyboru języka/klawiatury (na razie stałe: `pl_PL.UTF-8`, `Europe/Warsaw`, `kb_layout=pl`).
- Hasło użytkownika = nazwa użytkownika (`hwl`), do zmiany po instalacji.
- Brak szyfrowania LUKS (planowane jako opcja).
- Brak obsługi dual-boot (instalator bierze cały dysk).
