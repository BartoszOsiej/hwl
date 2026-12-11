#!/usr/bin/env python3
"""Waliduje statyczna strone: linki, CSP, sitemapa, brak zaleznosci od obcych hostow.

Uruchamiane w CI i lokalnie. Kod wyjscia 1 przy pierwszym bledzie.
"""
from __future__ import annotations

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parent.parent
SITE = "https://hwl.hartwell-labs.pl"
errors: list[str] = []


def pages() -> list[Path]:
    return sorted(p for p in ROOT.rglob("*.html") if "/tools/" not in str(p))


# Pliki publikowane na gh-pages przez workflow repo.yml, nie ze zrodel strony
REPO_SERVED = ("/x86_64/", "/hwl-os.gpg")


def served_by_repo(ref: str) -> bool:
    return any(ref == p or ref.startswith(p) for p in REPO_SERVED)


def md_twin(url_path: str) -> Path:
    """Konwencja generatora: /install/ -> install.md, / -> index.md, /pl/ -> pl.md."""
    clean = url_path.strip("/")
    return ROOT / (f"{clean}.md" if clean else "index.md")


def check_links() -> None:
    for page in pages():
        html = page.read_text(encoding="utf-8")
        refs = re.findall(r'(?:href|src)="(/[^"#?]*)"', html)
        for ref in refs:
            if ref.startswith("//"):
                continue
            target = ROOT / ref.lstrip("/")
            if ref.endswith("/"):
                target = target / "index.html"
            if not target.exists() and not served_by_repo(ref):
                errors.append(f"{page.relative_to(ROOT)}: brak celu {ref}")


def check_csp() -> None:
    for page in pages():
        html = page.read_text(encoding="utf-8")
        if "Content-Security-Policy" not in html:
            errors.append(f"{page.relative_to(ROOT)}: brak CSP")
        for host in ("fonts.googleapis.com", "fonts.gstatic.com"):
            if host in html:
                errors.append(f"{page.relative_to(ROOT)}: zewnetrzny host {host}")


def check_sitemap() -> None:
    sm = ROOT / "sitemap.xml"
    if not sm.exists():
        errors.append("brak sitemap.xml")
        return
    try:
        tree = ET.parse(sm)
    except ET.ParseError as exc:
        errors.append(f"sitemap.xml nie parsuje sie: {exc}")
        return
    ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
    for loc in tree.getroot().findall(".//s:loc", ns):
        url = (loc.text or "").strip()
        if not url.startswith(SITE):
            errors.append(f"sitemap: obcy adres {url}")
            continue
        path = urlparse(url).path
        target = ROOT / path.lstrip("/")
        if path.endswith("/"):
            target = target / "index.html"
        if not target.exists() and not served_by_repo(path):
            errors.append(f"sitemap: adres bez pliku {url}")


def check_files() -> None:
    for name in ("robots.txt", ".well-known/security.txt", "404.html",
                 "llms.txt", "llms-full.txt", "assets/fonts.css"):
        if not (ROOT / name).exists():
            errors.append(f"brak {name}")
    for page in pages():
        if page.name == "404.html":
            continue
        url_path = "/" + str(page.relative_to(ROOT))
        if url_path.endswith("/index.html"):
            url_path = url_path[: -len("index.html")]
        elif url_path.endswith("index.html"):
            url_path = url_path[: -len("index.html")]
        twin = md_twin(url_path)
        if not twin.exists():
            errors.append(f"brak blizniaka {twin.relative_to(ROOT)}")
    if not (ROOT / "pl/llms-full.txt").exists():
        errors.append("brak pl/llms-full.txt")


def main() -> int:
    check_links()
    check_csp()
    check_sitemap()
    check_files()
    if errors:
        for err in errors:
            print(f"FAIL {err}")
        return 1
    print(f"OK {len(pages())} stron, linki, CSP, sitemap i pliki maszynowe")
    return 0


if __name__ == "__main__":
    sys.exit(main())
