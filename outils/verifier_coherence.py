#!/usr/bin/env python3
"""Vérifie la cohérence des tailles, des empreintes et des liens publiés du site.

Usage : python outils/verifier_coherence.py

Contrôles toujours faits :
- les SHA-256 de site/site_core.py sont des hexadécimaux de 64 caractères ;
- chaque taille courte (« 1,51 Mo ») correspond au nombre d'octets annoncé ;
- la page docs/download/index.html publiée contient les trois empreintes ;
- les URL officielles du site utilisent https://frython.dev/.

Contrôles en plus si les fichiers de release sont présents localement :
- installer/output/SHA256SUMS.txt correspond aux trois empreintes publiées ;
- Frython-Setup-<VERSION>.exe correspond à son empreinte et à sa taille.
"""
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "site"))

import site_core  # noqa: E402


def taille_mo(octets: int) -> str:
    return ("%.2f" % (octets / 1_000_000)).replace(".", ",") + " Mo"


def main() -> int:
    erreurs = []

    def verifier(condition: bool, message: str) -> None:
        if not condition:
            erreurs.append(message)

    paires = [
        ("SETUP", site_core.SHA_SETUP, site_core.SIZE_SETUP, site_core.SIZE_SETUP_COURT),
        ("EXE", site_core.SHA_EXE, site_core.SIZE_EXE, site_core.SIZE_EXE_COURT),
        ("FRIFRI", site_core.SHA_FRIFRI, site_core.SIZE_FRIFRI, site_core.SIZE_FRIFRI_COURT),
    ]
    for nom, sha, taille, court in paires:
        verifier(bool(re.fullmatch(r"[0-9a-f]{64}", sha)), f"SHA_{nom} n'est pas un SHA-256 valide")
        m = re.fullmatch(r"([0-9,]+ Mo) \((\d[\d ]*) octets\)", taille)
        if not m:
            erreurs.append(f"SIZE_{nom} n'a pas le format attendu : {taille}")
            continue
        octets = int(m.group(2).replace(" ", ""))
        verifier(m.group(1) == court, f"SIZE_{nom}_COURT ({court}) diffère de SIZE_{nom} ({m.group(1)})")
        verifier(court == taille_mo(octets), f"SIZE_{nom}_COURT ({court}) ne correspond pas à {octets} octets ({taille_mo(octets)})")

    page = site_core.DOCS / "download" / "index.html"
    if page.exists():
        html = page.read_text(encoding="utf-8")
        for nom, sha, _, _ in paires:
            verifier(sha in html, f"docs/download/index.html ne contient pas SHA_{nom}")
    else:
        erreurs.append("docs/download/index.html est absent (lancez python site/build_site.py)")

    for fichier in (ROOT / "README.md", ROOT / "documentation.md", ROOT / "llms.txt", ROOT / "llms-full.txt", ROOT / "site" / "build_site.py", ROOT / "site" / "contenu_legal.py"):
        if fichier.exists() and "frython.vercel.app" in fichier.read_text(encoding="utf-8"):
            erreurs.append(f"{fichier.relative_to(ROOT)} contient encore l'ancienne adresse frython.vercel.app")

    sommes = ROOT / "installer" / "output" / "SHA256SUMS.txt"
    if sommes.exists():
        lignes = {}
        for ligne in sommes.read_text(encoding="utf-8").splitlines():
            morceaux = ligne.split()
            if len(morceaux) == 2:
                lignes[morceaux[1].lstrip("*")] = morceaux[0]
        attendus = {
            "frython.exe": site_core.SHA_EXE,
            "fryfri.exe": site_core.SHA_FRIFRI,
            f"Frython-Setup-{site_core.VERSION}.exe": site_core.SHA_SETUP,
        }
        for fichier, sha in attendus.items():
            verifier(lignes.get(fichier) == sha, f"SHA256SUMS.txt : empreinte différente pour {fichier}")

    setup = ROOT / "installer" / "output" / f"Frython-Setup-{site_core.VERSION}.exe"
    if setup.exists():
        donnees = setup.read_bytes()
        verifier(hashlib.sha256(donnees).hexdigest() == site_core.SHA_SETUP, "Frython-Setup : SHA-256 différent de SHA_SETUP")
        m = re.search(r"\((\d[\d ]*) octets\)", site_core.SIZE_SETUP)
        octets_annonces = int(m.group(1).replace(" ", "")) if m else -1
        verifier(octets_annonces == len(donnees),
                 f"Frython-Setup : {len(donnees)} octets, SIZE_SETUP en annonce {octets_annonces}")

    if erreurs:
        print("Cohérence : ÉCHEC")
        for e in erreurs:
            print(" -", e)
        return 1
    print("Cohérence : OK (tailles, empreintes, page de téléchargement, adresse du site)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
