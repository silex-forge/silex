#!/usr/bin/env python3
"""Contrôle léger du dépôt Silex (documents seulement, aucune construction).

Vérifie :
  1. que chaque lien relatif des fichiers Markdown et HTML versés mène à un
     fichier existant (et, pour une ancre vers une page HTML, à un `id`) ;
  2. qu'aucun fichier versé ne cite un chemin absolu de machine (`/home/`)
     ni un dossier de travail local ;
  3. que la version est cohérente : `VERSION`, première entrée du
     `CHANGELOG.md`, ligne « État » du `README.md` et pied du manuel.

Usage : python3 -I outils/verifier.py   (depuis la racine du dépôt)
Sortie : une ligne par défaut ; code 1 s'il y en a au moins un.
"""

import html.parser
import pathlib
import re
import subprocess
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Textes interdits dans les fichiers versés (chemins de la machine de travail).
FORBIDDEN = [
    (re.compile(r"/home/"), "chemin absolu de machine"),
    (re.compile(r"\.super" + r"powers"), "dossier de travail local"),
]

# Fichiers exemptés du contrôle des textes interdits : ce script les cite.
FORBIDDEN_EXEMPT = {"outils/verifier.py"}

MD_LINK = re.compile(r"(?<!!)\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)|!\[[^\]]*\]\(([^)\s]+)\)")
CODE_FENCE = re.compile(r"^(```|~~~)")


def tracked_files():
    out = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=ROOT, check=True, capture_output=True,
    ).stdout.decode("utf-8")
    return [p for p in out.split("\0") if p and (ROOT / p).is_file()]


class HtmlLinks(html.parser.HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.links = []
        self.ids = set()

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if value is None:
                continue
            if name in ("href", "src"):
                self.links.append(value)
            if name in ("id", "name"):
                self.ids.add(value)


_ID_CACHE = {}


def html_ids(path):
    if path not in _ID_CACHE:
        parser = HtmlLinks()
        parser.feed(path.read_text(encoding="utf-8"))
        _ID_CACHE[path] = parser.ids
    return _ID_CACHE[path]


def md_links(text):
    links = []
    fenced = False
    for line in text.splitlines():
        if CODE_FENCE.match(line.strip()):
            fenced = not fenced
            continue
        if fenced:
            continue
        # Le code en ligne n'est pas un lien.
        line = re.sub(r"`[^`]*`", "", line)
        for m in MD_LINK.finditer(line):
            links.append(m.group(1) or m.group(2))
    return links


def check_link(src, link, errors):
    if re.match(r"^[a-z][a-z0-9+.-]*:", link, re.I) or link.startswith("//"):
        return  # lien externe (https:, mailto:…) : non vérifié ici
    target, _, anchor = link.partition("#")
    target = urllib.parse.unquote(target)
    dest = src if not target else (src.parent / target).resolve()
    if not target and not anchor:
        return
    try:
        dest.relative_to(ROOT)
    except ValueError:
        errors.append(f"{src.relative_to(ROOT)}: lien hors du dépôt : {link}")
        return
    if not dest.exists():
        errors.append(f"{src.relative_to(ROOT)}: lien mort : {link}")
        return
    if anchor and dest.suffix == ".html" and anchor not in html_ids(dest):
        errors.append(f"{src.relative_to(ROOT)}: ancre absente : {link}")


def check_version(errors):
    version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        errors.append(f"VERSION: format invalide : {version!r}")
        return
    first = re.search(r"^## (\S+) — ", (ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), re.M)
    if not first or first.group(1) != version:
        errors.append(f"CHANGELOG.md: première entrée {first and first.group(1)} ≠ VERSION {version}")
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    if f"**État : {version}" not in readme:
        errors.append(f"README.md: la ligne « État » ne cite pas {version}")
    for page in sorted((ROOT / "docs/manual").glob("*.html")):
        text = page.read_text(encoding="utf-8")
        found = set(re.findall(r'class="version">([^<]+)<', text))
        if found != {version}:
            errors.append(f"{page.relative_to(ROOT)}: version du pied {sorted(found)} ≠ {version}")
    # L'espace de travail Cargo de l'assemblage porte la même version.
    cargo = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)
    if not cargo or cargo.group(1) != version:
        errors.append(f"Cargo.toml: version {cargo and cargo.group(1)} ≠ VERSION {version}")


def main():
    errors = []
    for rel in tracked_files():
        path = ROOT / rel
        if path.suffix not in (".md", ".html", ".toml", ".py", ".sh", ".yml", ".css", ""):
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        if rel not in FORBIDDEN_EXEMPT:
            for pattern, label in FORBIDDEN:
                for n, line in enumerate(text.splitlines(), 1):
                    if pattern.search(line):
                        errors.append(f"{rel}:{n}: {label}")
        if path.suffix == ".md":
            for link in md_links(text):
                check_link(path, link, errors)
        elif path.suffix == ".html" and "/mockups/src/" not in rel:
            parser = HtmlLinks()
            parser.feed(text)
            for link in parser.links:
                check_link(path, link, errors)
    check_version(errors)
    for e in errors:
        print(e)
    print(f"{len(errors)} défaut(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
