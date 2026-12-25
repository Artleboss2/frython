#!/usr/bin/env python3
"""Mesure les benchmarks Frython / CPython et met à jour les tableaux publiés.

Usage : python benchmarks/mesurer.py [--essais 3]

Pour chaque benchmark, le script lance le script Frython et son équivalent
Python, garde le meilleur temps, puis remplit les tableaux du README, de
documentation.md, du site (site/pages_home.py, site/contenu_docs.py) et de
llms-full.txt. Les données de journal, images et empreintes doivent exister :
python benchmarks/preparer_donnees.py
"""
import argparse
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

BENCHMARKS = [
    ("boucle", "boucle.fy", "boucle.py"),
    ("crible", "crible.fy", "crible.py"),
    ("comprehension", "comprehension.fy", "comprehension.py"),
    ("matrices", "matrices.fy", "matrices.py"),
    ("fibonacci", "fibonacci.fy", "fibonacci.py"),
    ("journal", "journal.fy", "journal.py"),
    ("images", "images.fy", "images.py"),
    ("empreintes", "empreintes.fy", "empreintes.py"),
]


def fr(x, decimals):
    return ("%." + str(decimals) + "f") % x


def fr_comma(x, decimals):
    return fr(x, decimals).replace(".", ",")


def temps_fy(x):
    return fr_comma(x, 3 if x < 0.1 else 2)


def temps_py(x):
    return fr_comma(x, 2)


def ecart(py, fy):
    return fr_comma(py - fy, 2)


def ratio_fr(py, fy):
    r = py / fy
    return fr_comma(r, 0 if r >= 20 else 1) + "×"


def ratio_en(py, fy):
    r = py / fy
    return fr(r, 0 if r >= 20 else 1) + "x"


def mesurer(cmd, essais):
    meilleur = None
    for _ in range(essais):
        debut = time.perf_counter()
        p = subprocess.run(cmd, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        duree = time.perf_counter() - debut
        if p.returncode != 0:
            sys.exit("Échec de %s :\n%s" % (" ".join(cmd), p.stderr.decode("utf-8", "replace")))
        if meilleur is None or duree < meilleur:
            meilleur = duree
    return meilleur


def mesurer_tout(essais):
    binaire = ROOT / "natif" / "target" / "release" / ("frython.exe" if sys.platform == "win32" else "frython")
    if not binaire.exists():
        sys.exit("Binaire introuvable : %s (lancez cargo build --release dans natif/)" % binaire)
    resultats = {}
    for nom, fy_file, py_file in BENCHMARKS:
        t_fy = mesurer([str(binaire), "benchmarks/" + fy_file], essais)
        t_py = mesurer([sys.executable, "benchmarks/" + py_file], essais)
        resultats[nom] = {
            "fy": fr(t_fy, 4),
            "py": fr(t_py, 4),
            "fy_t": temps_fy(t_fy),
            "py_t": temps_py(t_py),
            "diff": ecart(t_py, t_fy),
            "ratio": ratio_fr(t_py, t_fy),
            "ratio_en": ratio_en(t_py, t_fy),
            "brut": (t_fy, t_py),
        }
        r = resultats[nom]
        print("%-14s Frython %s s · CPython %s s · %s s plus rapide (%s)" % (
            nom, r["fy_t"], r["py_t"], r["diff"], r["ratio"]))
    return resultats


def maj_tableau_md(chemin, resultats):
    lignes = chemin.read_text(encoding="utf-8").splitlines(keepends=True)
    vus = set()
    for i, ligne in enumerate(lignes):
        s = ligne.rstrip("\r\n")
        if not s.startswith("|") or s.count("|") != 5:
            continue
        cellules = s.split("|")
        etiquette = cellules[1]
        if "plus rapide" not in cellules[4]:
            continue
        for nom, r in resultats.items():
            if "`%s`" % nom in etiquette:
                cellules[2] = " **%s s** " % r["fy_t"]
                cellules[3] = " %s s " % r["py_t"]
                cellules[4] = " **%s s plus rapide** (%s) " % (r["diff"], r["ratio"])
                lignes[i] = "|".join(cellules) + ("\r\n" if ligne.endswith("\r\n") else "\n")
                vus.add(nom)
                break
    manquants = set(resultats) - vus
    if manquants:
        sys.exit("%s : lignes introuvables pour %s" % (chemin.name, ", ".join(sorted(manquants))))
    chemin.write_text("".join(lignes), encoding="utf-8", newline="\n")


def maj_faq_readme(chemin, resultats):
    texte = chemin.read_text(encoding="utf-8")
    r = resultats

    def d(nom):
        return r[nom]["diff"]

    nouvelle = (
        "Oui, sur les huit benchmarks comparés, avec au moins 1 seconde d'écart : "
        "boucle (%s s plus rapide), crible (%s s), compréhension (%s s), matrices (%s s), "
        "fibonacci récursif `fib(35)` (%s s, %s grâce au palier entier qui mémoïse automatiquement), "
        "journal de 2M de lignes (%s s), filtres d'images (%s s, %s) et SHA-256 de 50 000 fichiers "
        "(%s s, %s). Voir le tableau ci-dessus, mesuré face à CPython 3.14.3."
        % (d("boucle"), d("crible"), d("comprehension"), d("matrices"), d("fibonacci"),
           r["fibonacci"]["ratio"], d("journal"), d("images"), r["images"]["ratio"],
           d("empreintes"), r["empreintes"]["ratio"])
    )
    motif = re.compile(r"^Oui, sur les huit benchmarks comparés.*$", re.M)
    nouveau, n = motif.subn(lambda _: nouvelle, texte)
    if n != 1:
        sys.exit("README.md : ligne FAQ introuvable")
    chemin.write_text(nouveau, encoding="utf-8", newline="\n")


def maj_contenu_docs(chemin, resultats):
    texte = chemin.read_text(encoding="utf-8")
    for nom, r in resultats.items():
        motif = re.compile(
            r'(\["<code>' + re.escape(nom) + r'</code> — [^"]*", )'
            r'"<strong>[^"]*</strong>", "[^"]*", "[^"]*"\](,?)'
        )
        nouveau, n = motif.subn(
            lambda m: '%s"<strong>%s s</strong>", "%s s", "%s s plus rapide (%s)"]%s'
            % (m.group(1), r["fy_t"], r["py_t"], r["diff"], r["ratio"], m.group(2)),
            texte, count=1,
        )
        if n != 1:
            sys.exit("contenu_docs.py : ligne introuvable pour %s" % nom)
        texte = nouveau
    reponse = (
        "Oui sur les huit benchmarks comparés, avec au moins une seconde d'écart : boucle, crible, "
        "compréhension, matrices, fibonacci récursif <code>fib(35)</code> (%s, palier entier avec "
        "mémoïsation automatique), analyse de 2 M de lignes de journal, filtres d'images (%s) et "
        "SHA-256 de 50 000 fichiers en parallèle (%s). Voir la section Benchmarks et sa note de mesure."
        % (resultats["fibonacci"]["ratio"], resultats["images"]["ratio"], resultats["empreintes"]["ratio"])
    )
    motif = re.compile(r'\("Frython est-il plus rapide que Python \?", "Oui sur les huit benchmarks[^"]*"\),')
    texte, n = motif.subn(lambda _: '("Frython est-il plus rapide que Python ?", "%s"),' % reponse, texte)
    if n != 1:
        sys.exit("contenu_docs.py : réponse FAQ introuvable")
    chemin.write_text(texte, encoding="utf-8", newline="\n")


def maj_mentions(resultats):
    """Met à jour les mentions chiffrées de fibonacci et la FAQ de documentation.md."""
    fib = resultats["fibonacci"]
    attendus = []
    for rel, motif, remplacement in [
        (
            "README.md",
            r"(`fib\(35\)` s'exécute en \*\*)[0-9,.]+( s\*\* contre )[0-9,.]+( s pour le script Python naïf \(\*\*)[0-9,]+×(\*\*\))",
            lambda m: m.group(1) + fib["fy_t"] + m.group(2) + fib["py_t"] + m.group(3) + fib["ratio"] + m.group(4),
        ),
        (
            "README.md",
            r"(# 9227465, en )[0-9,.]+( s \()[0-9,]+× plus vite que CPython naïf, mémoïsation automatique\)",
            lambda m: m.group(1) + fib["fy_t"] + m.group(2) + fib["ratio"] + " plus vite que CPython naïf, mémoïsation automatique)",
        ),
        (
            "site/contenu_docs.py",
            r"(# 9227465, en )[0-9,.]+( s \()[0-9,]+× plus vite que CPython naïf, mémoïsation automatique\)",
            lambda m: m.group(1) + fib["fy_t"] + m.group(2) + fib["ratio"] + " plus vite que CPython naïf, mémoïsation automatique)",
        ),
        (
            "site/contenu_docs.py",
            r"(<code>fib\(35\)</code> \()[0-9,.]+ s\)",
            lambda m: m.group(1) + fib["fy_t"] + " s)",
        ),
    ]:
        attendus.append((rel, motif, remplacement))

    par_fichier = {}
    for rel, motif, remplacement in attendus:
        par_fichier.setdefault(rel, []).append((motif, remplacement))
    for rel, motifs in par_fichier.items():
        chemin = ROOT / rel
        texte = chemin.read_text(encoding="utf-8")
        for motif, remplacement in motifs:
            texte, n = re.subn(motif, remplacement, texte, count=1)
            if n != 1:
                sys.exit("%s : mention fibonacci introuvable (%s)" % (rel, motif[:50]))
        chemin.write_text(texte, encoding="utf-8", newline="\n")

    doc = ROOT / "documentation.md"
    texte = doc.read_text(encoding="utf-8")
    reponse = (
        "Oui, sur les huit benchmarks comparés, avec au moins 1 seconde d'écart : boucle, crible, "
        "compréhension, matrices, fibonacci récursif `fib(35)` (%s, palier entier avec mémoïsation "
        "automatique), analyse de 2M de lignes de journal, filtres d'images (%s) et SHA-256 de "
        "50 000 fichiers en parallèle (%s). Voir le tableau de la section 12."
        % (fib["ratio"], resultats["images"]["ratio"], resultats["empreintes"]["ratio"])
    )
    texte, n = re.subn(r"^Oui, sur les huit benchmarks comparés.*$", lambda _: reponse, texte, count=1, flags=re.M)
    if n != 1:
        sys.exit("documentation.md : réponse FAQ introuvable")
    doc.write_text(texte, encoding="utf-8", newline="\n")


def maj_pages_home(chemin, resultats):
    texte = chemin.read_text(encoding="utf-8")
    for nom, r in resultats.items():
        motif = re.compile(
            r'^(\s*\("' + re.escape(nom) + r'", ")([^"]*)(",\s*)[0-9.]+, [0-9.]+, "[^"]*", (True|False)\),\s*$',
            re.M,
        )
        nouveau, n = motif.subn(
            lambda m: '%s%s%s%s, %s, "%s plus rapide", %s),'
            % (m.group(1), m.group(2), m.group(3), r["fy"], r["py"], r["ratio"], m.group(4)),
            texte, count=1,
        )
        if n != 1:
            sys.exit("pages_home.py : ligne RUNTIME_ROWS introuvable pour %s" % nom)
        texte = nouveau

    fib = resultats["fibonacci"]
    journal = resultats["journal"]
    images = resultats["images"]
    remplacements = [
        (r'("meta": ")[0-9,]+ s · (<strong>)[^<]+(</strong> plus rapide que CPython 3\.14 \(palier entier mémoïsé\)")',
         lambda m: "%s%s s · %s%s%s" % (m.group(1), fib["fy_t"], m.group(2), fib["ratio"], m.group(3))),
        (r'("meta": ")[0-9,]+ s · (<strong>)[^<]+(</strong> plus rapide · threads natifs")',
         lambda m: "%s%s s · %s%s%s" % (m.group(1), journal["fy_t"], m.group(2), journal["ratio"], m.group(3))),
        (r'(<div class="hero-stat"><strong>)[^<]+(</strong><span>plus rapide que CPython sur fib\(35\)</span></div>)',
         lambda m: "%s%s%s" % (m.group(1), fib["ratio"], m.group(2))),
        (r'(<div class="hero-stat"><strong>)[^<]+(</strong><span>sur les filtres d\'images en niveaux de gris</span></div>)',
         lambda m: "%s%s%s" % (m.group(1), images["ratio"], m.group(2))),
        (r'(<code>fib\(35\)</code> en )[0-9,]+( s, huit benchmarks devant CPython 3\.14\.3)',
         lambda m: "%s%s%s" % (m.group(1), fib["fy_t"], m.group(2))),
    ]
    for motif_s, fonction in remplacements:
        texte, n = re.subn(motif_s, fonction, texte)
        if n != 1:
            sys.exit("pages_home.py : remplacement introuvable (%s)" % motif_s[:60])
    chemin.write_text(texte, encoding="utf-8", newline="\n")


def maj_llms_full(chemin, resultats):
    lignes = chemin.read_text(encoding="utf-8").splitlines(keepends=True)
    vus = set()
    for i, ligne in enumerate(lignes):
        brut = ligne.rstrip("\r\n")
        for nom, r in resultats.items():
            if not brut.startswith("  %s " % nom) or "Frython " not in brut:
                continue
            prefixe = brut.split("Frython ")[0]
            suffixe = "; Frython memoizes automatically)" if nom == "fibonacci" else ")"
            fy_brut, py_brut = r["brut"]
            fy_s = fr(fy_brut, 3 if fy_brut < 0.1 else 2)
            nouveaux = "%sFrython %s s   CPython %s s  (%s s faster, %s%s" % (
                prefixe, fy_s, fr(py_brut, 2), fr(py_brut - fy_brut, 2), r["ratio_en"], suffixe)
            lignes[i] = nouveaux + ("\r\n" if ligne.endswith("\r\n") else "\n")
            vus.add(nom)
            break
    manquants = set(resultats) - vus
    if manquants:
        sys.exit("llms-full.txt : lignes introuvables pour %s" % ", ".join(sorted(manquants)))
    chemin.write_text("".join(lignes), encoding="utf-8", newline="\n")


def main():
    ap = argparse.ArgumentParser(description="Mesure les benchmarks et met à jour les tableaux.")
    ap.add_argument("--essais", type=int, default=3, help="nombre d'exécutions par script (défaut : 3)")
    args = ap.parse_args()
    if args.essais < 1:
        sys.exit("--essais doit être au moins 1")

    resultats = mesurer_tout(args.essais)

    faibles = [nom for nom, r in resultats.items() if r["brut"][1] - r["brut"][0] < 1.0]
    if faibles:
        sys.exit("Écart inférieur à 1 seconde pour : %s (mettre à jour le texte « au moins 1 seconde »)" % ", ".join(faibles))

    maj_tableau_md(ROOT / "README.md", resultats)
    maj_faq_readme(ROOT / "README.md", resultats)
    maj_tableau_md(ROOT / "documentation.md", resultats)
    maj_contenu_docs(ROOT / "site" / "contenu_docs.py", resultats)
    maj_pages_home(ROOT / "site" / "pages_home.py", resultats)
    maj_llms_full(ROOT / "llms-full.txt", resultats)
    maj_mentions(resultats)
    print("Tableaux mis à jour. Relancez ensuite : python site/build_site.py")


if __name__ == "__main__":
    main()
