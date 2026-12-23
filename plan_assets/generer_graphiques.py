# -*- coding: utf-8 -*-
"""Génère les graphiques colorés utilisés par plan.md.

Usage : python plan_assets/generer_graphiques.py
Les images sont écrites dans plan_assets/.
"""

from pathlib import Path

import textwrap

import matplotlib

matplotlib.use("Agg")
import matplotlib.font_manager as fm
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

OUT = Path(__file__).resolve().parent
OUT.mkdir(parents=True, exist_ok=True)

for _nom in ("Segoe UI", "Calibri", "Arial", "DejaVu Sans"):
    if any(f.name == _nom for f in fm.fontManager.ttflist):
        plt.rcParams["font.family"] = _nom
        break
plt.rcParams["axes.unicode_minus"] = False

INK = "#0f172a"
MUTED = "#64748b"
GRID = "#e2e8f0"
BG = "#ffffff"
PANEL = "#f8fafc"

BLEU = "#2563eb"
VIOLET = "#7c3aed"
ORANGE = "#ea580c"
VERT = "#16a34a"
ROUGE = "#dc2626"
FUSCHIA = "#c026d3"
JAUNE = "#f59e0b"

VERSIONS = [
    ("3.5.0", BLEU, "Mémoire affinée", 10, (7, 3, 0, 0),
     "Chaînes plus légères, listes unifiées, CI garde-fou"),
    ("3.6.0", VIOLET, "Code rangé & tests béton", 10, (6, 4, 0, 0),
     "Gros fichiers découpés, manifeste des paquets, exemples testés"),
    ("3.7.0", ORANGE, "Parité au cordeau", 8, (2, 5, 1, 0),
     "variables_locales, repertoire, octets, erreurs claires"),
    ("3.8.0", VERT, "Boîte à outils du codeur", 8, (2, 3, 3, 0),
     "lint, format, débogueur, VS Code, playground, profil"),
    ("4.0.0", ROUGE, "Le grand bond", 8, (2, 4, 2, 0),
     "Décimaux compacts, Linux/macOS, paquets signés, async"),
    ("5.0.0", FUSCHIA, "Frython pour tous", 6, (0, 0, 0, 6),
     "Spécification, livre, école, registre, Linguist, IA"),
]


def titre(fig, texte, sous_titre=None):
    fig.text(0.045, 0.972, texte, fontsize=21, fontweight="bold", color=INK, ha="left", va="top")
    if sous_titre:
        fig.text(0.045, 0.912, sous_titre, fontsize=11.5, color=MUTED, ha="left", va="top")


def fr(v, dec=1):
    s = f"{v:.{dec}f}".replace(".", ",")
    return s


def graphique_scores():
    fig = plt.figure(figsize=(11.5, 6.0), dpi=150, facecolor=BG)
    titre(fig, "Résultats de l'audit 3.4.0 : ce qu'il reste à réparer",
          "Notes sur 10 par dimension · moyenne actuelle : 7,25 / 10 · objectif après ce plan : 9 / 10")
    ax = fig.add_axes([0.27, 0.215, 0.64, 0.575])
    dims = ["SPEC\nCe qui est demandé", "DESIGN\nLa conception", "CORRECTNESS\nLa justesse", "QUALITY\nLa propreté"]
    notes = [8, 7, 8, 6]
    couleurs = [VERT, JAUNE, VERT, ROUGE]
    couleurs_fond = ["#dcfce7", "#fef3c7", "#dcfce7", "#fee2e2"]
    y = list(range(len(dims)))[::-1]
    for yi, d, n, c, cf in zip(y, dims, notes, couleurs, couleurs_fond):
        ax.barh(yi, 10, height=0.58, color=cf, zorder=1)
        ax.barh(yi, n, height=0.58, color=c, zorder=2)
        ax.text(n + 0.22, yi, f"{n}/10", va="center", ha="left", fontsize=15, fontweight="bold", color=c)
    ax.axvline(9, color=INK, linestyle=(0, (3, 3)), linewidth=1.3, zorder=3)
    ax.text(9.05, 3.62, "objectif 9/10", fontsize=10, color=INK, fontweight="bold")
    ax.set_yticks(y)
    ax.set_yticklabels(dims, fontsize=11.5, color=INK, linespacing=1.3)
    ax.set_xlim(0, 10.8)
    ax.set_xticks([0, 2, 4, 6, 8, 10])
    ax.tick_params(axis="x", colors=MUTED, labelsize=10)
    ax.tick_params(axis="y", length=0)
    for s in ("top", "right", "left"):
        ax.spines[s].set_visible(False)
    ax.spines["bottom"].set_color(GRID)
    ax.grid(axis="x", color=GRID, linewidth=0.8, zorder=0)
    ax.set_axisbelow(True)

    fig.text(0.045, 0.125,
             "Ce que dit l'audit : la mémoire et la justesse sont bonnes (8/10).",
             fontsize=11.5, color=INK, fontweight="bold")
    fig.text(0.045, 0.078,
             "La conception (7/10) et surtout la propreté du code (6/10) demandent un vrai rangement.",
             fontsize=11.5, color=MUTED)
    fig.text(0.045, 0.032,
             "Source : audit Frython 3.4.0 du 21 décembre 2026 (SPEC 8, DESIGN 7, CORRECTNESS 8, QUALITY 6).",
             fontsize=9.5, color=MUTED)
    fig.savefig(OUT / "scores_audit.png", facecolor=BG)
    plt.close(fig)


def graphique_memoire():
    fig = plt.figure(figsize=(11.5, 6.4), dpi=150, facecolor=BG)
    titre(fig, "Mémoire utilisée : Frython 3.4 contre CPython 3.14.3",
          "Pic de mémoire de travail en Mo sur 8 benchmarks · moins, c'est mieux · échelle logarithmique")
    ax = fig.add_axes([0.17, 0.14, 0.79, 0.64])
    donnees = [
        ("Compréhension", 104.5, 524.0),
        ("Crible", 9.4, 55.8),
        ("Empreintes", 24.6, 28.7),
        ("Images", 7.6, 17.2),
        ("Matrices", 7.1, 14.2),
        ("Journal", 5.1, 13.2),
        ("Boucle", 3.8, 10.1),
        ("Fibonacci", 3.8, 10.1),
    ]
    labels = [d[0] for d in donnees][::-1]
    fy = [d[1] for d in donnees][::-1]
    cp = [d[2] for d in donnees][::-1]
    y = list(range(len(labels)))
    h = 0.36
    ax.barh([i + h / 2 for i in y], cp, height=h, color="#93c5fd", edgecolor="#3b82f6", linewidth=0.8,
            label="CPython 3.14.3")
    ax.barh([i - h / 2 for i in y], fy, height=h, color=ROUGE, edgecolor="#991b1b", linewidth=0.6,
            label="Frython 3.4.0")
    for i, (a, b) in enumerate(zip(fy, cp)):
        ax.text(a * 1.14, i - h / 2, f"{fr(a)} Mo", va="center", ha="left", fontsize=9.5,
                color="#991b1b", fontweight="bold")
        ax.text(b * 1.14, i + h / 2, f"{fr(b)} Mo", va="center", ha="left", fontsize=9.5,
                color="#1d4ed8")
    ax.set_xscale("log")
    ax.set_xlim(1.5, 2400)
    ax.set_xticks([2, 5, 10, 25, 50, 100, 250, 500, 1000])
    ax.set_xticklabels(["2", "5", "10", "25", "50", "100", "250", "500", "1000"], color=MUTED, fontsize=9.5)
    ax.set_yticks(y)
    ax.set_yticklabels(labels, fontsize=11, color=INK)
    ax.tick_params(axis="y", length=0)
    for s in ("top", "right", "left"):
        ax.spines[s].set_visible(False)
    ax.spines["bottom"].set_color(GRID)
    ax.grid(axis="x", color=GRID, linewidth=0.8)
    ax.set_axisbelow(True)
    ax.legend(loc="lower right", frameon=False, fontsize=10.5, ncol=2,
              bbox_to_anchor=(1.0, 1.0))
    fig.text(0.045, 0.055,
             "Compréhension : 104,5 Mo contre 524 Mo, soit 5 fois moins de mémoire que Python.",
             fontsize=11.5, color=INK, fontweight="bold")
    fig.text(0.045, 0.022,
             "Mesures du 21 décembre 2026 · Frython reste sous CPython sur les 8 benchmarks.",
             fontsize=9.5, color=MUTED)
    fig.savefig(OUT / "memoire.png", facecolor=BG)
    plt.close(fig)


def graphique_route():
    fig = plt.figure(figsize=(12.5, 7.4), dpi=150, facecolor=BG)
    titre(fig, "La route : 6 versions, 50 idées",
          "Chaque version a un thème et un objectif clair. On avance dans l'ordre, sans sauter d'étape.")
    x0s = [0.045, 0.362, 0.679]
    ys = [0.43, 0.085]
    w, h = 0.282, 0.315
    for idx, (ver, col, theme, nb, prio, mots) in enumerate(VERSIONS):
        row, col_i = divmod(idx, 3)
        x0 = x0s[col_i]
        y0 = ys[row]
        carte = FancyBboxPatch((x0, y0), w, h, boxstyle="round,pad=0.004,rounding_size=0.018",
                               linewidth=1.2, edgecolor="#dbe3ee", facecolor=PANEL, transform=fig.transFigure)
        fig.patches.append(carte)
        bande = FancyBboxPatch((x0 + 0.012, y0 + 0.014), 0.012, h - 0.028,
                               boxstyle="round,pad=0.001,rounding_size=0.006",
                               linewidth=0, facecolor=col, transform=fig.transFigure)
        fig.patches.append(bande)
        fig.text(x0 + 0.036, y0 + h - 0.04, f"Étape {idx + 1}", fontsize=9.5, color=MUTED,
                 va="top", ha="left")
        pastille = FancyBboxPatch((x0 + w - 0.118, y0 + h - 0.085), 0.104, 0.052,
                                  boxstyle="round,pad=0.002,rounding_size=0.016",
                                  linewidth=0, facecolor=col, transform=fig.transFigure)
        fig.patches.append(pastille)
        fig.text(x0 + w - 0.066, y0 + h - 0.059, ver, fontsize=13.5, fontweight="bold",
                 color="white", va="center", ha="center")
        fig.text(x0 + 0.036, y0 + h - 0.115, theme, fontsize=15.5, fontweight="bold", color=INK,
                 va="top", ha="left")
        fig.text(x0 + 0.036, y0 + h - 0.178, f"{nb} idées", fontsize=12.5, color=col,
                 fontweight="bold", va="top", ha="left")
        noms = ["hautes", "moyennes", "confort", "vision"]
        morceaux = [f"{n} {nom}" for n, nom in zip(prio, noms) if n]
        fig.text(x0 + 0.036, y0 + h - 0.222, " · ".join(morceaux), fontsize=9.5, color=MUTED,
                 va="top", ha="left")
        fig.text(x0 + 0.036, y0 + 0.034, textwrap.fill(mots, 43), fontsize=9.4, color=INK, va="bottom",
                 ha="left", linespacing=1.4)
    fig.text(0.5, 0.018,
             "3.5 → 3.8 : on améliore sans casser le code existant   ·   4.0 : grand saut   ·   5.0 : Frython pour tous",
             ha="center", fontsize=10, color=MUTED)
    fig.savefig(OUT / "feuille_de_route.png", facecolor=BG)
    plt.close(fig)


def graphique_repartition():
    fig = plt.figure(figsize=(12.2, 6.8), dpi=150, facecolor=BG)
    titre(fig, "50 idées : d'où elles viennent et ce qu'elles valent",
          "À gauche : la source de chaque idée. À droite : son niveau de priorité.")
    ax1 = fig.add_axes([0.05, 0.25, 0.40, 0.57])
    ax2 = fig.add_axes([0.55, 0.25, 0.40, 0.57])

    src_valeurs = [7, 21, 22]
    src_labels = ["Audit 3.4.0 (direct)", "Audits antérieurs", "Feuille de route & vision"]
    src_cols = [ROUGE, JAUNE, BLEU]
    ax1.pie(src_valeurs, colors=src_cols, startangle=90, counterclock=False,
            wedgeprops=dict(width=0.30, edgecolor="white", linewidth=2))
    ax1.text(0, 0.08, "50", ha="center", va="center", fontsize=28, fontweight="bold", color=INK)
    ax1.text(0, -0.20, "idées", ha="center", va="center", fontsize=11.5, color=MUTED)
    fig.text(0.25, 0.855, "D'où viennent les idées ?", ha="center", fontsize=13, fontweight="bold", color=INK)
    for i, (lab, col) in enumerate(zip(src_labels, src_cols)):
        pct = round(src_valeurs[i] / 50 * 100)
        fig.text(0.25, 0.185 - i * 0.04, f"●  {lab} — {src_valeurs[i]} ({pct} %)",
                 ha="center", fontsize=10.5, color=col, fontweight="bold")

    prio_valeurs = [19, 19, 6, 6]
    prio_labels = ["Haute priorité", "Moyenne", "Confort", "Vision long terme"]
    prio_cols = [ROUGE, JAUNE, VERT, FUSCHIA]
    ax2.pie(prio_valeurs, colors=prio_cols, startangle=90, counterclock=False,
            wedgeprops=dict(width=0.30, edgecolor="white", linewidth=2))
    ax2.text(0, 0.08, "50", ha="center", va="center", fontsize=28, fontweight="bold", color=INK)
    ax2.text(0, -0.20, "idées", ha="center", va="center", fontsize=11.5, color=MUTED)
    fig.text(0.75, 0.855, "Quel niveau de priorité ?", ha="center", fontsize=13, fontweight="bold", color=INK)
    for i, (lab, col) in enumerate(zip(prio_labels, prio_cols)):
        pct = round(prio_valeurs[i] / 50 * 100)
        fig.text(0.75, 0.185 - i * 0.04, f"●  {lab} — {prio_valeurs[i]} ({pct} %)",
                 ha="center", fontsize=10.5, color=col, fontweight="bold")
    fig.text(0.045, 0.025,
             "Lecture : 28 idées sur 50 (56 %) viennent des audits (7 du dernier + 21 des précédents) ; 22 (44 %) préparent l'avenir.",
             fontsize=9.8, color=MUTED)
    fig.savefig(OUT / "repartition_sources.png", facecolor=BG)
    plt.close(fig)


def graphique_priorites():
    fig = plt.figure(figsize=(11.5, 5.9), dpi=150, facecolor=BG)
    titre(fig, "Priorités par version",
          "19 idées à faire en priorité, 19 importantes, 6 de confort, 6 pour la vision long terme")
    ax = fig.add_axes([0.235, 0.14, 0.70, 0.62])
    noms = ["Haute", "Moyenne", "Confort", "Vision"]
    cols = [ROUGE, JAUNE, VERT, FUSCHIA]
    versions = list(reversed(VERSIONS))
    y = list(range(len(versions)))
    for yi, (ver, col, theme, nb, prio, _) in zip(y, versions):
        gauche = 0
        for n, c in zip(prio, cols):
            if n == 0:
                continue
            ax.barh(yi, n, left=gauche, height=0.58, color=c, edgecolor="white", linewidth=1.5)
            ax.text(gauche + n / 2, yi, str(n), ha="center", va="center", fontsize=11,
                    fontweight="bold", color="white")
            gauche += n
        ax.text(gauche + 0.18, yi, f"{nb} idées", va="center", ha="left", fontsize=10.5, color=MUTED)
    ax.set_yticks(y)
    ax.set_yticklabels([f"{v[0]}  {v[2]}" for v in versions], fontsize=11, color=INK)
    for tick, v in zip(ax.get_yticklabels(), versions):
        tick.set_color(v[1])
        tick.set_fontweight("bold")
    ax.tick_params(axis="y", length=0)
    ax.set_xlim(0, 11.8)
    ax.set_xticks([])
    for s in ("top", "right", "left", "bottom"):
        ax.spines[s].set_visible(False)
    ax.grid(False)
    from matplotlib.patches import Patch
    poignees = [Patch(facecolor=c, label=n) for n, c in zip(noms, cols)]
    ax.legend(handles=poignees, loc="upper center", bbox_to_anchor=(0.5, 1.16), ncol=4,
              frameon=False, fontsize=10.5)
    fig.savefig(OUT / "priorites_versions.png", facecolor=BG)
    plt.close(fig)


if __name__ == "__main__":
    graphique_scores()
    graphique_memoire()
    graphique_route()
    graphique_repartition()
    graphique_priorites()
    print("Graphiques écrits dans", OUT)
