#!/usr/bin/env python3
"""Exécute les 49 exemples Frython et vérifie que chacun se termine sans erreur.

Usage : python outils/tester_exemples.py [--frython CHEMIN] [--exemples DOSSIER]

Les exemples interactifs reçoivent une courte saisie scriptée. Le script lance
les exemples depuis la racine du dépôt pour que `bibliotheque/` soit trouvé.
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

SAISIES_INTERACTIVES = {
    "calculatrice.fy": "1+2\nquitter\n",
    "carnet_contacts.fy": "quitter\n",
    "todo.fy": "quitter\n",
    "devine_nombre.fy": "0\n" * 7 + "n\n",
    "pendu.fy": "\n".join("abcdefghijklmnopqrstuvwxyz") + "\nn\n",
    "rpg.fy": "Test\n1\n4\n",
}


def binaire_par_defaut() -> Path:
    nom = "frython.exe" if sys.platform == "win32" else "frython"
    return ROOT / "natif" / "target" / "release" / nom


def main() -> int:
    ap = argparse.ArgumentParser(description="Exécute les 49 exemples Frython.")
    ap.add_argument("--frython", type=Path, default=binaire_par_defaut())
    ap.add_argument("--exemples", type=Path, default=ROOT / "examples")
    ap.add_argument("--timeout", type=int, default=120, help="délai maximal par exemple (s)")
    args = ap.parse_args()

    binaire = args.frython if args.frython.is_absolute() else ROOT / args.frython
    if not binaire.exists():
        print(f"Binaire introuvable : {binaire}", file=sys.stderr)
        return 2
    exemples = sorted(p for p in args.exemples.glob("*.fy"))
    if len(exemples) != 49:
        print(f"49 exemples attendus, {len(exemples)} trouvés dans {args.exemples}", file=sys.stderr)
        return 2

    echecs = []
    for exemple in exemples:
        saisie = SAISIES_INTERACTIVES.get(exemple.name, "")
        try:
            res = subprocess.run(
                [str(binaire), str(exemple)],
                cwd=ROOT,
                input=saisie.encode("utf-8"),
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=args.timeout,
            )
        except subprocess.TimeoutExpired:
            echecs.append((exemple.name, "délai dépassé"))
            print(f"ÉCHEC {exemple.name} : délai dépassé")
            continue
        if res.returncode != 0:
            erreur = res.stderr.decode("utf-8", "replace").strip().splitlines()
            detail = erreur[-1] if erreur else f"code {res.returncode}"
            echecs.append((exemple.name, detail))
            print(f"ÉCHEC {exemple.name} : {detail}")
        else:
            print(f"OK    {exemple.name}")

    print()
    print(f"{len(exemples) - len(echecs)}/{len(exemples)} exemples réussis")
    if echecs:
        print("Échecs :")
        for nom, detail in echecs:
            print(f"  - {nom} : {detail}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
