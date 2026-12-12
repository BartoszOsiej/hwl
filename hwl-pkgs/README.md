# hwl-pkgs — paczki własne HWL OS

Repo `[hwl]` zawiera **tylko to, czego nie ma w Archu** (zasada z `Plans.md` §1.3 — inaczej Pages przekroczy 1 GB).

## Paczki

| Paczka | Stan | Uwaga |
| --- | --- | --- |
| `hwl-mirrorlist` | gotowa do build | mirrory Archa; `[hwl]` dopisujemy w `/etc/pacman.conf` |
| `hwl-keyring` | **wymaga wygenerowania klucza** | `cd hwl-keyring && ./generate-key.sh` |
| `talus-monitor` | brak | binarki enterprise z release'ów Talusa (MIT/commercial) |
| `externum` | **w repo** (4.4.1) | jezyk HWL; wheel z PyPI, `arch=('any')`, podpisany; domyslnie w kazdej linii |
| `nvidia-580xx-utils`, `lib32-nvidia-580xx-utils` | brak | Maxwell = legacy 580xx; trzeba zbudować samemu |
| `heroic-games-launcher-bin` | brak | AUR, do przepakowania |

## Kolejność

1. Klucz: `cd hwl-keyring && ./generate-key.sh` (raz, lokalnie).
2. Build paczek w czystym chrootcie:
   ```bash
   sudo pacman -S --needed devtools
   cd hwl-keyring && extra-x86_64-build
   cd ../hwl-mirrorlist && extra-x86_64-build
   ```
3. Repo: `repo-add hwl-os.db.tar.zst *.pkg.tar.zst` + `gpg --detach-sign`.
4. Publikacja na gałęzi `gh-pages` w katalogu `x86_64/`.

## Czego jeszcze nie ma

- workflow GitHub Actions budujący repo i publikujący na Pages,
- paczki `talus-monitor` (binarki + `LICENSE.commercial` + `NOTICE`),
- `pacman.conf` w obrazie z sekcją `[hwl]`.
