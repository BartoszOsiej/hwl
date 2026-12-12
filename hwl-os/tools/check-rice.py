#!/usr/bin/env python3
"""Waliduje rice HWL OS: Hyprland (Lua), palete, glify, pakiety i motywy KDE/Qt/GTK.

Kod wyjscia 1 przy bledzie. Bez zewnetrznych zaleznosci poza fontTools
(opcjonalnie: bez niego test glifow jest pomijany).
"""
from __future__ import annotations

import configparser
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HWL = Path(__file__).resolve().parent.parent
SKEL = HWL / "mkosi.extra/etc/skel"
HYPR = SKEL / ".config/hypr"
LINES = ("foal", "gaming", "office", "cyber")

PALETTE = {
    "0c0e12", "14171d", "1c1f26", "e6e6e6", "9ba3af", "c8ccd2", "6f7784",
    "00aaff", "4dc4ff", "0077b3", "ff5555", "ff6e6e", "50fa7b", "69ff94",
    "ffb454", "ffd479", "c792ea", "d6a5ff", "8be9fd", "a4f0ff", "4b5263",
    "ffffff", "2a2f3a", "000000", "23262e", "0f1116", "1db954", "06070a",
}
# kody w formacie KDE (r,g,b) odpowiadajace palecie
PALETTE_RGB = {
    (12, 14, 18), (20, 23, 29), (6, 7, 10), (230, 230, 230), (155, 163, 175),
    (0, 170, 255), (77, 196, 255), (0, 119, 179), (255, 85, 85), (80, 250, 123),
    (255, 180, 84), (199, 146, 234), (28, 31, 38), (79, 82, 99), (35, 38, 46),
    (15, 17, 22), (200, 204, 210), (111, 119, 132), (29, 185, 84),
    (255, 255, 255), (56, 56, 56), (112, 111, 110),
}

# komenda/plik z rice'a -> pakiet, ktory go dostarcza
PROVIDES = {
    "foot": "foot", "waybar": "waybar", "wofi": "wofi", "mako": "mako",
    "hyprpaper": "hyprpaper", "hyprlock": "hyprlock", "hypridle": "hypridle",
    "cliphist": "cliphist", "wl-copy": "wl-clipboard", "wl-paste": "wl-clipboard",
    "wl-clip-persist": "wl-clip-persist", "grim": "grim", "slurp": "slurp",
    "brightnessctl": "brightnessctl", "playerctl": "playerctl",
    "pavucontrol": "pavucontrol", "yazi": "yazi", "nmtui": "networkmanager",
    "dbus-update-activation-environment": "dbus",
    "polkit-gnome-authentication-agent-1": "polkit-gnome",
    "qt6ct": "qt6ct", "gsettings": "glib2",
}

errors: list[str] = []
warnings: list[str] = []


def packages(line: str) -> set[str]:
    out: set[str] = set()
    for conf in (HWL / "mkosi.conf", HWL / line / "mkosi.conf"):
        in_pkgs = False
        for raw in conf.read_text(encoding="utf-8").splitlines():
            if raw.startswith("Packages="):
                in_pkgs = True
                continue
            if in_pkgs and raw.strip() and not raw[0].isspace():
                in_pkgs = False
            if in_pkgs and raw.startswith(" "):
                name = raw.split("#")[0].strip()
                if name:
                    out.add(name)
    return out


def check_hyprland() -> None:
    lua = HYPR / "hyprland.lua"
    legacy = HYPR / "hyprland.conf"
    if not lua.exists():
        errors.append("brak hyprland.lua")
        return
    if legacy.exists():
        errors.append("hyprland.conf obok hyprland.lua: od 0.57 legacy plik jest ignorowany")
    if not shutil.which("Hyprland"):
        warnings.append("Hyprland niedostepny — pomijam --verify-config")
        return
    env = dict(os.environ)
    env.setdefault("XDG_RUNTIME_DIR", tempfile.mkdtemp(prefix="hwl-rice-"))
    if os.geteuid() == 0:
        warnings.append("uruchomione jako root — pomijam Hyprland --verify-config "
                        "(Hyprland segfaultuje jako root; w CI uruchamiamy jako user)")
        return
    proc = subprocess.run(["Hyprland", "--verify-config", "-c", str(lua)],
                          capture_output=True, text=True, timeout=120, env=env)
    tail = proc.stdout.strip().splitlines()[-6:]
    if "config ok" not in proc.stdout:
        errors.append("Hyprland --verify-config: " + " / ".join(tail))
    for ln in proc.stdout.splitlines():
        if "unknown config key" in ln or "error" in ln.lower() and "IPC will not work" not in ln:
            errors.append("Hyprland: " + ln.strip())


def check_palette() -> None:
    for f in SKEL.rglob("*"):
        if not f.is_file() or f.suffix not in {".lua", ".css", ".ini", ".conf", ".config"} \
                and f.name not in {"config"}:
            continue
        text = f.read_text(encoding="utf-8", errors="replace")
        for hexv in re.findall(r"#([0-9a-fA-F]{6})\b", text):
            if hexv.lower() not in PALETTE:
                errors.append(f"{f.relative_to(HWL)}: kolor #{hexv} poza paleta")
        for rgba in re.findall(r"rgba\(([0-9a-fA-F]{6})[0-9a-fA-F]{2}\)", text):
            if rgba.lower() not in PALETTE:
                errors.append(f"{f.relative_to(HWL)}: kolor rgba({rgba}) poza paleta")
        for rgb in re.findall(r"rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})", text):
            if tuple(int(x) for x in rgb) not in PALETTE_RGB:
                errors.append(f"{f.relative_to(HWL)}: rgb{rgb} poza paleta")


def check_glyphs() -> None:
    try:
        from fontTools.ttLib import TTFont
    except ImportError:
        warnings.append("fontTools niedostepny — pomijam test glifow")
        return
    font_path = None
    for cand in ("/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf",
                 "/usr/share/fonts/jetbrains-mono-nerd/JetBrainsMonoNerdFont-Regular.ttf"):
        if Path(cand).exists():
            font_path = cand
            break
    if font_path is None:
        out = subprocess.run(["fc-list", ":family=JetBrainsMono Nerd Font", "file"],
                             capture_output=True, text=True)
        first = out.stdout.split(",")[0] if out.stdout else ""
        font_path = first if first and Path(first).exists() else None
    if font_path is None:
        warnings.append("brak fontu Nerd — pomijam test glifow")
        return
    cmap = set(TTFont(font_path, fontNumber=0).getBestCmap())
    for f in SKEL.rglob("*"):
        if not f.is_file():
            continue
        if f.suffix not in {".lua", ".css", ".ini", ".conf", ".config"} and f.name != "config":
            continue
        text = f.read_text(encoding="utf-8", errors="replace")
        missing = {ch for ch in text if ord(ch) > 127} - {chr(c) for c in cmap}
        if missing:
            errors.append(f"{f.relative_to(HWL)}: znaki poza fontem: {sorted(missing)}")


def check_themes() -> None:
    scheme = HWL / "mkosi.extra/usr/share/color-schemes/HWL.colors"
    if not scheme.exists():
        errors.append("brak HWL.colors")
    else:
        cp = configparser.ConfigParser(strict=False)
        cp.read(scheme)
        required = {
            "Colors:Window", "Colors:View", "Colors:Button", "Colors:Selection",
            "Colors:Tooltip", "Colors:Complementary", "WM", "General",
        }
        missing = required - set(cp.sections())
        if missing:
            errors.append(f"HWL.colors: brak sekcji {sorted(missing)}")
        for section in cp.sections():
            if section.startswith("ColorEffects"):
                continue  # wejscie algorytmu przygaszania, nie kolor interfejsu
            for key, value in cp.items(section):
                if re.fullmatch(r"\d{1,3},\d{1,3},\d{1,3}", value):
                    if tuple(int(x) for x in value.split(",")) not in PALETTE_RGB:
                        errors.append(f"HWL.colors [{section}] {key}={value} poza paleta")
        if cp.get("General", "ColorScheme", fallback="") != "HWL":
            errors.append("HWL.colors: ColorScheme != HWL")

    kde = SKEL / ".config/kdeglobals"
    if kde.exists():
        cp = configparser.ConfigParser(strict=False)
        cp.read(kde)
        if cp.get("General", "ColorScheme", fallback="") != "HWL":
            errors.append("kdeglobals: ColorScheme != HWL")

    qt = SKEL / ".config/qt6ct/qt6ct.conf"
    if qt.exists():
        cp = configparser.ConfigParser(strict=False)
        cp.read(qt)
        path = cp.get("Appearance", "color_scheme_path", fallback="")
        if not path or not Path(path).exists():
            if path != "/usr/share/color-schemes/HWL.colors":
                errors.append(f"qt6ct: color_scheme_path nie wskazuje HWL ({path!r})")


def check_paths() -> None:
    conf = (HYPR / "hyprland.lua").read_text(encoding="utf-8")
    for path in re.findall(r'"(/usr/share/[^"]+)"', conf):
        if not to_tree(path).exists():
            errors.append(f"hyprland.lua: sciezka spoza obrazu: {path}")
    paper = (HYPR / "hyprpaper.conf").read_text(encoding="utf-8")
    for path in re.findall(r"=\s*(/usr/\S+)", paper):
        if not to_tree(path).exists():
            errors.append(f"hyprpaper.conf: brak pliku {path}")
    lock = (HYPR / "hyprlock.conf").read_text(encoding="utf-8")
    for path in re.findall(r"path\s*=\s*(/usr/\S+)", lock):
        if not to_tree(path).exists():
            errors.append(f"hyprlock.conf: brak pliku {path}")


def to_tree(system_path: str) -> Path:
    """/usr/... -> hwl-os/mkosi.extra/usr/... (albo sciezka systemowa, gdy obraz nie istnieje)."""
    rel = system_path.lstrip("/")
    return HWL / "mkosi.extra" / rel


def check_packages() -> None:
    lua = (HYPR / "hyprland.lua").read_text(encoding="utf-8")
    scripts = "\n".join(p.read_text(encoding="utf-8", errors="replace")
                        for p in SKEL.rglob("*")
                        if p.is_file() and p.suffix in {".lua", ".ini", ".css", ".conf", ".config"})
    used = {}
    for token, pkg in PROVIDES.items():
        if re.search(rf"(?<![\w./-]){re.escape(token)}(?![\w./-])", lua + scripts):
            used[pkg] = token
    base = packages("foal") & packages("gaming") & packages("office") & packages("cyber")
    for pkg, token in sorted(used.items()):
        if pkg not in base:
            errors.append(f"'{token}' wymaga pakietu {pkg}, ktorego nie ma we wszystkich liniach")
    for line in LINES:
        pkgs = packages(line)
        if "ttf-jetbrains-mono-nerd" not in pkgs:
            errors.append(f"{line}: brak ttf-jetbrains-mono-nerd (ikony waybar/wofi sa puste)")
        if "breeze-icons" not in pkgs:
            errors.append(f"{line}: brak breeze-icons (motyw ikon KDE/GTK/Qt)")
        if "xdg-desktop-portal-hyprland" not in pkgs:
            errors.append(f"{line}: brak xdg-desktop-portal-hyprland")


def check_gtk() -> None:
    for v in ("3.0", "4.0"):
        ini = SKEL / f".config/gtk-{v}/settings.ini"
        if not ini.exists():
            errors.append(f"brak gtk-{v}/settings.ini")
            continue
        text = ini.read_text(encoding="utf-8")
        if "prefer-dark-theme=1" not in text:
            errors.append(f"gtk-{v}: aplikacje GTK nie sa wymuszone na ciemny motyw")


def check_greetd() -> None:
    base = HWL / "mkosi.extra/etc/greetd"
    conf = base / "config.toml"
    if not conf.exists():
        errors.append("greetd: brak /etc/greetd/config.toml")
        return
    text = conf.read_text(encoding="utf-8")
    if "cage" not in text or "regreet" not in text:
        errors.append("greetd: greeter nie startuje przez cage + regreet")
    if 'user = "greeter"' not in text:
        errors.append("greetd: greeter nie jest uruchamiany jako uzytkownik greeter")
    theme = HWL / "mkosi.extra/usr/share/themes/HWL/gtk-4.0/gtk.css"
    if not theme.exists():
        errors.append("greetd: brak motywu GTK4 HWL (login bez palety)")
    else:
        c = theme.read_text(encoding="utf-8")
        for color in ("#0c0e12", "#14171d", "#00aaff", "#e6e6e6"):
            if color not in c:
                errors.append(f"greetd: w motywie HWL brak koloru {color}")
    if "GTK_THEME=HWL" not in text:
        errors.append("greetd: greeter nie wymusza motywu HWL (libadwaita nadpisze style)")
    if not (base / "regreet.toml").exists():
        warnings.append("greetd: brak regreet.toml (domyslne tlo i font)")


def main() -> int:
    check_hyprland()
    check_palette()
    check_glyphs()
    check_themes()
    check_paths()
    check_packages()
    check_gtk()
    check_greetd()
    for w in warnings:
        print(f"WARN {w}")
    if errors:
        for e in errors:
            print(f"FAIL {e}")
        return 1
    print("OK rice: Hyprland, paleta, glify, motywy KDE/Qt/GTK, pakiety")
    return 0


if __name__ == "__main__":
    sys.exit(main())
