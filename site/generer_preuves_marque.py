# -*- coding: utf-8 -*-
"""Génère le journal horodaté des preuves d'utilisation de la marque Frython™.

Usage : python site/generer_preuves_marque.py [AAAA-MM-JJ]

Le dossier cible est trademark-evidence/<date>/ (par défaut, le dossier daté le
plus récent). Le script enregistre la date UTC, les références Git et GitHub,
les empreintes SHA-256 des captures et quelques vérifications textuelles.
"""
from __future__ import annotations

import hashlib
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(args: list[str]) -> str:
    try:
        res = subprocess.run(args, cwd=ROOT, capture_output=True)
    except OSError as exc:
        return f"(indisponible : {exc})"
    out = res.stdout or b""
    if isinstance(out, bytes):
        out = out.decode("utf-8", errors="replace")
    return out.strip()


def main() -> int:
    base_root = ROOT / "trademark-evidence"
    if len(sys.argv) > 1:
        day = sys.argv[1]
    else:
        dirs = sorted(p for p in base_root.iterdir() if p.is_dir()) if base_root.is_dir() else []
        if not dirs:
            print("Aucun dossier trademark-evidence/AAAA-MM-JJ trouvé.")
            return 1
        day = dirs[-1].name
    base = base_root / day
    base.mkdir(parents=True, exist_ok=True)
    lines: list[str] = []
    lines.append("PREUVES DATÉES — MARQUE FRYTHON™")
    lines.append("==================================")
    lines.append("Date UTC de génération : " + datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M:%S UTC"))
    lines.append("Fuseau local visé : America/Toronto (Québec), " + day)
    lines.append("Dépôt : https://github.com/Artleboss2/frython")
    lines.append("Site : https://frython.vercel.app/")
    lines.append("Titulaire revendiqué : Arthur Godart (Artleboss2), Québec, Canada")
    lines.append("")
    lines.append("COMMIT DE RÉFÉRENCE AU MOMENT DE LA GÉNÉRATION (branche main)")
    lines.append(run(["git", "log", "-1", "--format=%H %ad %s", "--date=iso"]))
    lines.append("")
    lines.append("HISTORIQUE DES VERSIONS (tags Git)")
    tags = run(["git", "tag", "-l", "v*"]).splitlines()
    def tag_key(t: str):
        return [int(x) if x.isdigit() else x for x in t.lstrip("v").replace("-", ".").split(".")]
    for t in sorted((x.strip() for x in tags if x.strip()), key=tag_key):
        lines.append(f"{t:8s} " + run(["git", "log", "-1", "--format=%h %ad", "--date=short", t]))
    lines.append("")
    lines.append("RELEASES GITHUB")
    lines.append(run(["gh", "release", "list", "--limit", "10"]))
    lines.append("")
    lines.append("CAPTURES D'ÉCRAN CONSERVÉES")
    for p in sorted(base.glob("*.png")):
        h = hashlib.sha256(p.read_bytes()).hexdigest()
        lines.append(f"- {p.name} | {p.stat().st_size} octets | SHA-256 {h}")
    lines.append("")
    lines.append("SOURCES DES CAPTURES")
    lines.append("- site-accueil.png : https://frython.vercel.app/ (site en ligne le 2026-12-20, avant déploiement du symbole ™)")
    lines.append("- github-depot.png : https://github.com/Artleboss2/frython (page publique du dépôt avant publication de TRADEMARK.md)")
    lines.append("- site-accueil-tm.png : site reconstruit localement avec Frython™")
    lines.append("- site-marques.png : page locale reconstruite « Politique de marque Frython™ »")
    lines.append("- site-accueil-live-230.png : https://frython.vercel.app/ (site en ligne après déploiement de Frython™ 2.3.0)")
    lines.append("- github-depot-tm.png : https://github.com/Artleboss2/frython (dépôt public avec TRADEMARK.md, TRADEMARK-EVIDENCE.md et release 2.3.0)")
    lines.append("- github-release-230.png : https://github.com/Artleboss2/frython/releases/tag/v2.3.0")
    lines.append("")
    lines.append("VÉRIFICATIONS TEXTUELLES")
    idx = ROOT / "docs" / "index.html"
    tm = ROOT / "docs" / "legal" / "trademarks" / "index.html"
    lines.append("- TRADEMARK.md présent à la racine : " + str((ROOT / "TRADEMARK.md").exists()))
    lines.append("- TRADEMARK-EVIDENCE.md présent à la racine : " + str((ROOT / "TRADEMARK-EVIDENCE.md").exists()))
    if idx.exists():
        lines.append("- Occurrences de Frython™ dans docs/index.html : " + str(idx.read_text(encoding="utf-8").count("Frython™")))
    if tm.exists():
        txt = tm.read_text(encoding="utf-8")
        lines.append("- Occurrences de Frython™ dans docs/legal/trademarks/index.html : " + str(txt.count("Frython™")))
        lines.append("- Lien vers TRADEMARK.md dans la page de marque : " + str("TRADEMARK.md" in txt))
    out = base / "journal-verifications.txt"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("Journal écrit :", out, f"({out.stat().st_size} octets)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
