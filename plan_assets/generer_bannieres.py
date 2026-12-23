# -*- coding: utf-8 -*-
"""Génère la bannière d'accueil illustrée du plan.md (dossier plan_assets/).

Usage : python plan_assets/generer_bannieres.py
"""

import os
from pathlib import Path

import matplotlib.font_manager as fm
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = Path(__file__).resolve().parent
LOGO = Image.open(OUT.parent / "assets" / "frython.png").convert("RGBA")


def _police(nom, fichiers, poids="normal"):
    try:
        return fm.findfont(fm.FontProperties(family=nom, weight=poids), fallback_to_default=False)
    except Exception:
        pass
    for chemin in fichiers:
        if Path(chemin).exists():
            return str(chemin)
    return fm.findfont(fm.FontProperties(family="DejaVu Sans", weight=poids))


def _emoji():
    windir = Path(os.environ.get("WINDIR", r"C:\Windows"))
    candidats = [windir / "Fonts" / "seguiemj.ttf", Path("/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf")]
    for chemin in candidats:
        if chemin.exists():
            return str(chemin)
    return _police("DejaVu Sans", [])


SEGOE_B = _police("Segoe UI", [r"C:\Windows\Fonts\segoeuib.ttf"], "bold")
SEGOE = _police("Segoe UI", [r"C:\Windows\Fonts\segoeui.ttf"])
EMOJI = _emoji()


def font(path, size):
    return ImageFont.truetype(path, size)


def hex_rgb(h):
    if isinstance(h, (tuple, list)):
        return tuple(h[:3])
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def degrade(w, h, c1, c2, diagonale=True):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    if diagonale:
        t = (x / max(w - 1, 1) * 0.65 + y / max(h - 1, 1) * 0.35)
    else:
        t = y / max(h - 1, 1)
    t = np.clip(t, 0, 1)
    a, b = np.array(hex_rgb(c1), dtype=np.float32), np.array(hex_rgb(c2), dtype=np.float32)
    arr = a[None, None, :] + (b - a)[None, None, :] * t[:, :, None]
    return Image.fromarray(arr.astype(np.uint8), "RGB")


def cercle_flou(base, centre, rayon, couleur, alpha=70, flou=28):
    calque = Image.new("RGBA", base.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(calque)
    x, y = centre
    d.ellipse((x - rayon, y - rayon, x + rayon, y + rayon), fill=(*hex_rgb(couleur), alpha))
    calque = calque.filter(ImageFilter.GaussianBlur(flou))
    base.alpha_composite(calque)


def pastille(draw, xy, texte, fnt, fond, texte_col="#ffffff", padding=(22, 10), radius=None):
    x, y = xy
    bbox = draw.textbbox((0, 0), texte, font=fnt)
    w = bbox[2] - bbox[0] + padding[0] * 2
    h = bbox[3] - bbox[1] + padding[1] * 2
    r = h // 2 if radius is None else radius
    draw.rounded_rectangle((x, y, x + w, y + h), radius=r, fill=hex_rgb(fond))
    draw.text((x + padding[0] - bbox[0], y + padding[1] - bbox[1]), texte, font=fnt, fill=hex_rgb(texte_col))
    return w, h


def logo_pastille(base, centre, taille, halo="#ffffff", alpha=190):
    x, y = centre
    calque = Image.new("RGBA", base.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(calque)
    r = taille // 2 + 26
    d.rounded_rectangle((x - r, y - r, x + r, y + r), radius=44, fill=(*hex_rgb(halo), alpha))
    calque = calque.filter(ImageFilter.GaussianBlur(14))
    base.alpha_composite(calque)
    lg = LOGO.resize((taille, taille), Image.LANCZOS)
    base.alpha_composite(lg, (x - taille // 2, y - taille // 2))


def points_discrets(base, pas=46, couleur="#ffffff", alpha=14):
    calque = Image.new("RGBA", base.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(calque)
    w, h = base.size
    for y in range(pas // 2, h, pas):
        for x in range(pas // 2, w, pas):
            d.ellipse((x, y, x + 2, y + 2), fill=(*hex_rgb(couleur), alpha))
    base.alpha_composite(calque)


def banniere_accueil():
    w, h = 1600, 660
    base = degrade(w, h, "#0a1a45", "#4c1d95", diagonale=True).convert("RGBA")
    calque = degrade(w, h, "#1d4ed8", "#9d174d", diagonale=True).convert("RGBA")
    masque = Image.new("L", (w, h), 0)
    md = ImageDraw.Draw(masque)
    md.ellipse((w * 0.55, -h * 0.5, w * 1.25, h * 0.9), fill=120)
    base.paste(calque, (0, 0), masque)
    points_discrets(base)
    cercle_flou(base, (1330, 360), 250, "#f59e0b", 90, 60)
    cercle_flou(base, (1150, 560), 190, "#22d3ee", 80, 60)
    cercle_flou(base, (860, 60), 160, "#a855f7", 95, 50)

    d = ImageDraw.Draw(base)
    d.rectangle((64, 62, 72, 128), fill=hex_rgb("#f59e0b"))
    d.text((92, 58), "FEUILLE DE ROUTE FRYTHON", font=font(SEGOE_B, 24), fill=hex_rgb("#fbbf24"))
    d.text((92, 94), "Décembre 2026 · après la version 3.4.0", font=font(SEGOE, 22), fill=(226, 232, 240))

    d.text((64, 178), "Plan des", font=font(SEGOE_B, 78), fill="white")
    d.text((64, 258), "prochaines versions", font=font(SEGOE_B, 78), fill="white")
    d.text((68, 362), "50 idées simples, 6 versions, 100 % en français.", font=font(SEGOE, 31), fill=(224, 231, 255))

    chips = [
        ("3.5.0", "#2563eb"), ("3.6.0", "#7c3aed"), ("3.7.0", "#ea580c"),
        ("3.8.0", "#16a34a"), ("4.0.0", "#dc2626"), ("5.0.0", "#c026d3"),
    ]
    x = 66
    for texte, col in chips:
        lw, _ = pastille(d, (x, 448), texte, font(SEGOE_B, 25), col, padding=(22, 12))
        x += lw + 14
    d.text((68, 548), "Graphiques, photos et couleurs : tout est dans le plan.", font=font(SEGOE, 23), fill=(203, 213, 225))

    d.text((1108, 92), "🚀", font=font(EMOJI, 64), embedded_color=True)
    logo_pastille(base, (1320, 350), 330, halo="#ffffff", alpha=70)
    d = ImageDraw.Draw(base)
    d.text((1218, 556), "Frython 3.4 → 5.0", font=font(SEGOE_B, 26), fill="white")
    base.convert("RGB").save(OUT / "banniere_accueil.png", optimize=True)


def main():
    banniere_accueil()
    print("Bannière écrite dans", OUT)


if __name__ == "__main__":
    main()
