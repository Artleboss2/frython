# -*- coding: utf-8 -*-
"""
Frython™ — Vidéo publicitaire « keynote » (28,0 s exactes, 5 scènes, formats horizontal et vertical).
Rendu : Python + Pillow (supersampling 2x + LANCZOS) + NumPy + MoviePy + edge-tts.

Utilisation :
    python video/generer_video_promo.py                      # 1920x1080, 60 fps
    python video/generer_video_promo.py --format vertical    # 1080x1920, 60 fps
    python video/generer_video_promo.py --format both        # les deux formats
    python video/generer_video_promo.py --fps 30             # rendu rapide
    python video/generer_video_promo.py --regenerer-voix

Le script génère les 5 voix off françaises avec edge-tts (fr-FR-HenriNeural, pitch +4 Hz, volume +10 %,
débit réglé par scène, post-traitement énergique), vérifie que chaque voix tient dans sa scène,
puis assemble la vidéo au minutage strict de la spec : scènes 0–4,5–10–18–23–28 s et repères SFX
0,0 / 4,2 / 9,8 / 14,5 / 21,0 / 23,8 s. Les animations utilisent ease_out_expo / ease_in_out_cubic.
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import math
import re
import subprocess
import sys
import time
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont
from scipy.io import wavfile
from scipy.ndimage import gaussian_filter1d

# ---------------------------------------------------------------------------
# Constantes générales
# ---------------------------------------------------------------------------
DOSSIER_VIDEO = Path(__file__).resolve().parent
RACINE = DOSSIER_VIDEO.parent
ASSETS = DOSSIER_VIDEO / "assets"
AUDIO = ASSETS / "audio"
FONTS = ASSETS / "fonts"
ICONE_512 = RACINE / "docs" / "assets" / "img" / "icone-512.png"
MARQUE_SVG = ASSETS / "mark-github.svg"
BUILD = DOSSIER_VIDEO / ".build"
SORTIE_DEFAUT = DOSSIER_VIDEO / "frython_promo_apple_style.mp4"
SORTIE_DEFAUT_VERTICAL = DOSSIER_VIDEO / "frython_promo_vertical.mp4"
FORMATS = {"horizontal": (1920, 1080), "vertical": (1080, 1920)}
FORMAT = "horizontal"

W, H = FORMATS[FORMAT]
SR = 48000
SS = 2  # supersampling des textes / formes

NOIR = "#050507"
CENTRE = "#12121A"
BLANC = "#F5F5F7"
GRIS = "#86868B"
ORANGE = "#FF6B00"
ORANGE_CLAIR = "#FF9E42"
BLEU = "#0055A4"
BLEU_CLAIR = "#7CC4FF"
ROUGE = "#EF4135"
ROUGE_CLAIR = "#FF8A7E"
CPYTHON = "#3A3A3C"
VERT_CODE = "#A6E3A1"
JAUNE_CODE = "#FFD479"

# Voix énergique : pitch plus haut, volume renforcé, débit réglé par scène (voir "rate"),
# puis égalisation de présence + compression + limiteur appliqués au décodage.
VOIX_CFG = {
    "voice_name": "fr-FR-HenriNeural",
    "pitch": "+4Hz",
    "volume": "+10%",
}
FILTRE_VOIX = (
    "highpass=f=75,equalizer=f=180:t=q:w=0.9:g=1.5,equalizer=f=3200:t=q:w=1.1:g=3.0,"
    "equalizer=f=8500:t=q:w=1.4:g=1.8,acompressor=threshold=-20dB:ratio=3:attack=10:release=150:makeup=3dB,"
    "alimiter=limit=0.97:attack=5:release=50"
)

# Prononciation : « Fry ton » (deux mots) fait dire le « fry » anglais suivi de « ton » ;
# « Art le boss 2 » est épelé tel quel. Les textes à l'écran restent « Frython™ » et « Artleboss2 ».
SCENES_VOIX = [
    {
        "id": "scene1",
        "titre": "L'Accroche & La Mission",
        "rate": "+14%",
        "texte": "Pourquoi programmer en anglais quand on peut dominer le code en français ?",
    },
    {
        "id": "scene2",
        "titre": "Révélation du Produit (Frython™)",
        "rate": "+32%",
        "texte": "Voici Fry ton 3.4 : recodé en Rust, natif, autonome et cent pour cent français !",
    },
    {
        "id": "scene3",
        "titre": "La Claque des Benchmarks (Race Chart)",
        "rate": "+36%",
        "texte": "Fry ton 3.4 pulvérise CPython 3.14 : 47 fois plus rapide sur l'image, 178 fois sur Fibonacci !",
    },
    {
        "id": "scene4",
        "titre": "L'Écosystème Complet",
        "rate": "+34%",
        "texte": "Des mots-clés aux erreurs, tout est traduit. Les francophones arrivent dans le code !",
    },
    {
        "id": "scene5",
        "titre": "Outro & GitHub Call-to-Action",
        "rate": "+30%",
        "texte": "Rejoignez-nous sur GitHub : Art le boss 2, slash, Fry ton !",
    },
]

# Minutage strict de la spec JSON d'origine : 5 scènes, 28,0 s exactes.
DURES = [4.5, 5.5, 8.0, 5.0, 5.0]
DEBUTS = [0.0, 4.5, 10.0, 18.0, 23.0]
TOTAL = 28.0
LEADS = [0.35, 0.35, 0.35, 0.35, 0.30]   # début de la voix dans la scène (s)
QUEUES = [0.45, 0.35, 0.40, 0.35, 0.60]  # respiration minimale après la voix (s)
DUREE_TRANS = 0.45
TOLERANCE_VOIX = 0.06  # marge de mesure avant de refuser une voix trop longue

# Repères SFX de la spec JSON d'origine (secondes absolues).
CUES_SFX = [
    ("sub_bass", 0.0, 0.62),
    ("whoosh", 4.2, 0.55),
    ("glitch_tick", 9.8, 0.42),
    ("boom", 14.5, 0.86),
    ("shimmer", 21.0, 0.42),
    ("chime", 23.8, 0.55),
]

BENCHMARKS = [
    {"label": "boucle (10M itér.)", "fry": 0.41, "cpy": 3.66, "speedup": "8,8×"},
    {"label": "crible (n=6M)", "fry": 0.67, "cpy": 4.12, "speedup": "6,2×"},
    {"label": "comprehension (36M)", "fry": 0.37, "cpy": 4.22, "speedup": "11,3×"},
    {"label": "matrices (260×260)", "fry": 0.73, "cpy": 5.02, "speedup": "6,9×"},
    {"label": "journal (2M lignes)", "fry": 0.34, "cpy": 3.66, "speedup": "10,8×"},
    {"label": "empreintes (50k SHA)", "fry": 2.86, "cpy": 10.91, "speedup": "3,8×"},
    {"label": "images (20× 640x480)", "fry": 0.12, "cpy": 5.54, "speedup": "47×", "highlight": True},
    {"label": "fibonacci (fib 35)", "fry": 0.015, "cpy": 2.69, "speedup": "178×", "highlight_super": True},
]

LIGNES_CODE = [
    "déf salut(nom):",
    "    si nom == 'France':",
    "        afficher('L'avenir du code est ici.')",
]

CTX: dict = {}

# ---------------------------------------------------------------------------
# Easing (aucune animation linéaire)
# ---------------------------------------------------------------------------
def clamp01(x: float) -> float:
    return 0.0 if x < 0.0 else 1.0 if x > 1.0 else float(x)


def ease_out_expo(t: float) -> float:
    t = clamp01(t)
    return 1.0 if t >= 1.0 else 1.0 - 2.0 ** (-10.0 * t)


def ease_in_out_cubic(t: float) -> float:
    t = clamp01(t)
    return 4.0 * t * t * t if t < 0.5 else 1.0 - ((-2.0 * t + 2.0) ** 3) / 2.0


def ease_out_back(t: float, c1: float = 1.45) -> float:
    t = clamp01(t)
    c3 = c1 + 1.0
    return 1.0 + c3 * ((t - 1.0) ** 3) + c1 * ((t - 1.0) ** 2)


def ease_in_out_sine(t: float) -> float:
    t = clamp01(t)
    return -(math.cos(math.pi * t) - 1.0) / 2.0


@lru_cache(maxsize=512)
def hex_rgba(c, alpha: int = 255):
    if isinstance(c, (tuple, list)):
        if len(c) == 3:
            return (int(c[0]), int(c[1]), int(c[2]), alpha)
        if len(c) == 4:
            return (int(c[0]), int(c[1]), int(c[2]), int(c[3] * alpha / 255))
    s = str(c).lstrip("#")
    if len(s) == 3:
        s = "".join(ch * 2 for ch in s)
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), alpha)


@lru_cache(maxsize=128)
def melange_couleurs(c1: str, c2: str, x: float):
    a = hex_rgba(c1)
    b = hex_rgba(c2)
    x = clamp01(x)
    return tuple(int(round(a[i] + (b[i] - a[i]) * x)) for i in range(3))


# ---------------------------------------------------------------------------
# Polices (Inter / Space Grotesk / JetBrains Mono, fallback polices système)
# ---------------------------------------------------------------------------
DOSSIERS_POLICES_SYSTEME = [
    Path("C:/Windows/Fonts"),
    Path("/System/Library/Fonts/Supplemental"),
    Path("/Library/Fonts"),
    Path("/usr/share/fonts/truetype/dejavu"),
    Path("/usr/share/fonts/truetype/liberation"),
    Path("/usr/share/fonts/truetype/noto"),
    Path("/usr/share/fonts/truetype/noto-emoji"),
]


def _chercher_police_systeme(noms):
    for dossier in DOSSIERS_POLICES_SYSTEME:
        for nom in noms:
            p = dossier / nom
            if p.exists():
                return p
    return None


def _police_repli(taille: int, poids: int, italique: bool, mono: bool = False):
    """Police système de repli (Windows, macOS, Linux) puis police par défaut de Pillow."""
    if mono:
        noms = ["consolab.ttf", "consola.ttf", "DejaVuSansMono-Bold.ttf", "DejaVuSansMono.ttf",
                "LiberationMono-Bold.ttf", "LiberationMono.ttf", "Menlo.ttc", "Courier New Bold.ttf", "Courier New.ttf"]
    elif italique:
        noms = ["segoeuii.ttf", "seguisbi.ttf", "Arial Italic.ttf", "Arial.ttf",
                "DejaVuSans-Oblique.ttf", "DejaVuSans.ttf", "LiberationSans-Italic.ttf", "LiberationSans-Regular.ttf"]
    elif poids >= 600:
        noms = ["segoeuib.ttf", "seguisb.ttf", "Arial Bold.ttf", "Arial.ttf",
                "DejaVuSans-Bold.ttf", "DejaVuSans.ttf", "LiberationSans-Bold.ttf", "LiberationSans-Regular.ttf"]
    else:
        noms = ["segoeui.ttf", "seguisb.ttf", "Arial.ttf", "DejaVuSans.ttf", "LiberationSans-Regular.ttf"]
    p = _chercher_police_systeme(noms)
    if p is not None:
        try:
            return ImageFont.truetype(str(p), taille)
        except Exception:
            pass
    try:
        return ImageFont.load_default(size=taille)
    except TypeError:
        return ImageFont.load_default()


@lru_cache(maxsize=None)
def police(famille: str, taille: int, poids: int = 600, italique: bool = False):
    """Charge une police : TTF fournis dans video/assets/fonts, sinon repli système multi-OS."""
    taille = max(4, int(round(taille)))
    poids = int(poids)
    if famille == "emoji":
        p = _chercher_police_systeme(["seguiemj.ttf", "NotoColorEmoji.ttf", "Apple Color Emoji.ttc"])
        if p is None:
            return None
        try:
            return ImageFont.truetype(str(p), taille)
        except Exception:
            return None
    p = None
    axes = None
    if famille == "inter":
        p = FONTS / ("Inter-Italique.ttf" if italique else "Inter.ttf")
        if p.exists():
            axes = [min(32, max(14, taille * 0.6)), max(100, min(900, poids))]
        else:
            p = None
    elif famille == "space":
        p = FONTS / "SpaceGrotesk.ttf"
        if p.exists():
            axes = [max(300, min(700, poids))]
        else:
            p = None
    elif famille == "mono":
        p = FONTS / "JetBrainsMono.ttf"
        if p.exists():
            axes = [max(100, min(800, poids))]
        else:
            p = None
    if p is None:
        return _police_repli(taille, poids, italique, mono=(famille == "mono"))
    try:
        f = ImageFont.truetype(str(p), taille)
    except Exception:
        return _police_repli(taille, poids, italique, mono=(famille == "mono"))
    if axes:
        try:
            f.set_variation_by_axes(axes)
        except Exception:
            pass
    return f


EMOJI_RE = re.compile(r"[\U0001F000-\U0001FAFF\u2600-\u27BF][\uFE0F\u200D\U0001F000-\U0001FAFF\u2600-\u27BF]*")


def _decouper_emoji(texte: str):
    morceaux = []
    pos = 0
    for m in EMOJI_RE.finditer(texte):
        if m.start() > pos:
            morceaux.append((False, texte[pos:m.start()]))
        morceaux.append((True, m.group(0)))
        pos = m.end()
    if pos < len(texte):
        morceaux.append((False, texte[pos:]))
    return morceaux


def seg(texte: str, famille: str = "inter", taille: float = 48, poids: int = 600,
        couleur=BLANC, italique: bool = False, esp: float = 0.0, dy: float = 0.0):
    """Segment de texte riche (hashable, pour le cache)."""
    return (texte, famille, float(taille), int(poids), couleur, bool(italique), float(esp), float(dy))


# ---------------------------------------------------------------------------
# Texte riche : rendu 2x supersample puis réduction LANCZOS
# ---------------------------------------------------------------------------
def _degrade_image(couleurs, largeur: int, hauteur: int) -> Image.Image:
    stops = [hex_rgba(c) for c in couleurs]
    if len(stops) == 1:
        arr = np.empty((hauteur, largeur, 3), dtype=np.uint8)
        arr[:, :] = stops[0][:3]
        return Image.fromarray(arr).convert("RGBA")
    xs = np.linspace(0, len(stops) - 1, largeur)
    i0 = np.floor(xs).astype(int).clip(0, len(stops) - 2)
    f = (xs - i0)[:, None]
    c0 = np.array([stops[i][:3] for i in range(len(stops))], dtype=np.float32)
    haut = c0[i0] * (1.0 - f) + c0[i0 + 1] * f
    arr = np.broadcast_to(haut[None, :, :], (hauteur, largeur, 3))
    return Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).convert("RGBA")


def _composer_riche(segments, echelle: int = SS, rogner: bool = True, reduire: bool = True) -> Image.Image:
    runs = []
    total_w = 0.0
    top_ext = 0.0
    bot_ext = 0.0
    e = float(echelle)
    for (texte, famille, taille, poids, couleur, italique, esp, dy) in segments:
        if not texte:
            continue
        if famille == "emoji":
            sous = [("emoji", texte)]
        else:
            sous = [("emoji" if est else "texte", txt) for est, txt in _decouper_emoji(texte)]
        for genre, txt in sous:
            if not txt:
                continue
            if genre == "emoji":
                f = police("emoji", int(round(taille * e)))
                if f is not None:
                    genre_effectif = "emoji"
                else:
                    f = police(famille, int(round(taille * e)), poids, italique)
                    genre_effectif = "texte"
            else:
                f = police(famille, int(round(taille * e)), poids, italique)
                genre_effectif = "texte"
            asc, desc = f.getmetrics()
            dy_e = dy * e
            top_ext = max(top_ext, asc - dy_e)
            bot_ext = max(bot_ext, desc + dy_e)
            esp_e = esp * e
            if genre_effectif == "emoji" or esp_e == 0.0:
                adv = f.getlength(txt)
            else:
                adv = sum(f.getlength(ch) for ch in txt) + esp_e * (len(txt) - 1)
            runs.append({
                "genre": genre_effectif, "texte": txt, "font": f, "couleur": couleur,
                "esp": esp_e, "dy": dy_e, "adv": adv, "asc": asc,
            })
            total_w += adv
    largeur = max(2, int(math.ceil(total_w)) + 4)
    hauteur = max(2, int(math.ceil(top_ext + bot_ext)) + 4)
    canvas = Image.new("RGBA", (largeur, hauteur), (0, 0, 0, 0))
    draw = ImageDraw.Draw(canvas)
    x = 0.0
    base_y = top_ext + 2.0
    for run in runs:
        f = run["font"]
        y = base_y + run["dy"]
        if run["genre"] == "emoji":
            draw.text((x, y), run["texte"], font=f, embedded_color=True, anchor="ls")
            x += run["adv"]
            continue
        couleur = run["couleur"]
        if isinstance(couleur, tuple) and len(couleur) > 1 and couleur[0] == "grad":
            w_run = max(1, int(math.ceil(run["adv"])))
            masque = Image.new("L", (w_run + 4, hauteur), 0)
            dm = ImageDraw.Draw(masque)
            if run["esp"]:
                cx = 0.0
                for ch in run["texte"]:
                    dm.text((cx, y), ch, font=f, fill=255, anchor="ls")
                    cx += f.getlength(ch) + run["esp"]
            else:
                dm.text((0.0, y), run["texte"], font=f, fill=255, anchor="ls")
            grad = _degrade_image(couleur[1:], w_run + 4, hauteur)
            grad.putalpha(masque)
            poser(canvas, grad, x, 0.0, 1.0, "hg")
            x += run["adv"]
            continue
        col = hex_rgba(couleur)
        if run["esp"]:
            cx = x
            for ch in run["texte"]:
                draw.text((cx, y), ch, font=f, fill=col, anchor="ls")
                cx += f.getlength(ch) + run["esp"]
            x += run["adv"]
        else:
            draw.text((x, y), run["texte"], font=f, fill=col, anchor="ls")
            x += run["adv"]
    if rogner:
        bbox = canvas.getchannel("A").getbbox()
        if bbox:
            canvas = canvas.crop(bbox)
    if reduire and echelle > 1:
        nw = max(1, int(round(canvas.width / e)))
        nh = max(1, int(round(canvas.height / e)))
        canvas = canvas.resize((nw, nh), Image.Resampling.LANCZOS)
    return canvas


def _appliquer_lueur_sprite(sprite: Image.Image, couleur: str, rayon: float, force: float, rogner: bool = True) -> Image.Image:
    if force <= 0.004:
        return sprite
    pad = int(rayon * 2.6) + 2
    w, h = sprite.size
    canvas = Image.new("RGBA", (w + 2 * pad, h + 2 * pad), (0, 0, 0, 0))
    alpha = Image.new("L", canvas.size, 0)
    alpha.paste(sprite.getchannel("A"), (pad, pad))
    rgb = hex_rgba(couleur)[:3]
    for r, f2 in ((rayon, force), (max(1.0, rayon * 0.32), force * 0.75)):
        flou = alpha.filter(ImageFilter.GaussianBlur(r))
        lueur = Image.new("RGBA", canvas.size, rgb + (0,))
        lueur.putalpha(flou.point(lambda v, ff=f2: int(min(255, v * ff))))
        canvas.alpha_composite(lueur)
    canvas.alpha_composite(sprite, (pad, pad))
    if rogner:
        bbox = canvas.getchannel("A").getbbox()
        if bbox:
            canvas = canvas.crop(bbox)
    return canvas


@lru_cache(maxsize=1024)
def sprite_riche(segments, lueur=None, rogner: bool = True) -> Image.Image:
    img = _composer_riche(segments, SS, rogner=rogner)
    if lueur is not None:
        img = _appliquer_lueur_sprite(img, lueur[0], lueur[1], lueur[2], rogner=rogner)
    return img


# ---------------------------------------------------------------------------
# Composition & transformations
# ---------------------------------------------------------------------------
def avec_opacite(sprite: Image.Image, f: float) -> Image.Image:
    f = clamp01(f)
    if f >= 0.996:
        return sprite
    if f <= 0.004:
        return Image.new("RGBA", sprite.size, (0, 0, 0, 0))
    r, g, b, a = sprite.split()
    a = a.point(lambda v: int(v * f))
    return Image.merge("RGBA", (r, g, b, a))


def poser(dest: Image.Image, sprite: Image.Image | None, x: float, y: float,
          opacite: float = 1.0, ancre: str = "hg") -> None:
    if sprite is None or opacite <= 0.004:
        return
    if opacite < 0.996:
        sprite = avec_opacite(sprite, opacite)
    w, h = sprite.size
    if ancre == "centre":
        x -= w / 2.0
        y -= h / 2.0
    elif ancre == "haut":
        x -= w / 2.0
    elif ancre == "bas":
        x -= w / 2.0
        y -= h
    elif ancre == "gauche":
        y -= h / 2.0
    elif ancre == "droite":
        x -= w
        y -= h / 2.0
    elif ancre == "droite_haut":
        x -= w
    x = int(round(x))
    y = int(round(y))
    dw, dh = dest.size
    sx0 = max(0, -x)
    sy0 = max(0, -y)
    dx0 = max(0, x)
    dy0 = max(0, y)
    w2 = min(w - sx0, dw - dx0)
    h2 = min(h - sy0, dh - dy0)
    if w2 <= 0 or h2 <= 0:
        return
    dest.alpha_composite(sprite, dest=(dx0, dy0), source=(sx0, sy0, sx0 + w2, sy0 + h2))


_CACHE_ECHELLE: dict = {}


def echelle_sprite(sprite: Image.Image, facteur: float, filtre=Image.Resampling.LANCZOS) -> Image.Image:
    if abs(facteur - 1.0) < 0.003:
        return sprite
    nw = max(1, int(round(sprite.width * facteur)))
    nh = max(1, int(round(sprite.height * facteur)))
    if nw == sprite.width and nh == sprite.height:
        return sprite
    return sprite.resize((nw, nh), filtre)


def mettre_a_echelle(sprite: Image.Image, facteur: float, filtre=Image.Resampling.BICUBIC) -> Image.Image:
    """Version cachée pour les petits sprites animés (textes, badges, pastilles)."""
    if abs(facteur - 1.0) < 0.003:
        return sprite
    cle = (id(sprite), round(facteur, 3), filtre)
    entree = _CACHE_ECHELLE.get(cle)
    if entree is not None:
        return entree[1]
    res = echelle_sprite(sprite, facteur, Image.Resampling.LANCZOS if facteur < 1.0 else filtre)
    if len(_CACHE_ECHELLE) > 700:
        _CACHE_ECHELLE.clear()
    _CACHE_ECHELLE[cle] = (sprite, res)
    return res


def redimensionner(sprite: Image.Image, largeur: int, hauteur: int) -> Image.Image:
    largeur = max(1, int(largeur))
    hauteur = max(1, int(hauteur))
    if (largeur, hauteur) == sprite.size:
        return sprite
    return sprite.resize((largeur, hauteur), Image.Resampling.LANCZOS)


def poser_ancre(dest: Image.Image, sprite_ancre, x: float, y: float, opacite: float = 1.0,
                echelle: float = 1.0, cache: bool = False) -> None:
    img, ax, ay = sprite_ancre
    if abs(echelle - 1.0) >= 0.003:
        if cache:
            img = mettre_a_echelle(img, echelle)
        else:
            img = echelle_sprite(img, echelle)
        ax *= echelle
        ay *= echelle
    poser(dest, img, x - ax, y - ay, opacite, "hg")


def quantif(x: float, pas: float = 0.05) -> float:
    return round(clamp01(x) / pas) * pas


# ---------------------------------------------------------------------------
# Fond, grain, lueurs, particules
# ---------------------------------------------------------------------------
@lru_cache(maxsize=1)
def fond_base() -> Image.Image:
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    nx = (xx - W * 0.5) / (W * 0.5)
    ny = (yy - H * 0.47) / (H * 0.5)
    r = np.sqrt(nx * nx + ny * ny) / 1.12
    f = np.clip(1.0 - r, 0.0, 1.0) ** 1.75
    c1 = np.array([18, 18, 26], dtype=np.float32)
    arr = c1[None, None, :] * f[..., None]
    arr = np.clip(arr, 0, 255).astype(np.uint8)
    img = Image.fromarray(arr).convert("RGBA")
    return img


NOIR_RGBA = None


def noir_opaque() -> Image.Image:
    global NOIR_RGBA
    if NOIR_RGBA is None:
        NOIR_RGBA = Image.new("RGBA", (W, H), (0, 0, 0, 255))
    return NOIR_RGBA


@lru_cache(maxsize=1)
def graines():
    rng = np.random.default_rng(2026)
    out = []
    for _ in range(4):
        bruit = rng.normal(0.0, 1.0, (H, W)).astype(np.float32)
        alpha = np.clip(np.abs(bruit) * 6.2, 0.0, 14.0).astype(np.uint8)
        clair = (bruit > 0).astype(np.uint8) * 255
        arr = np.empty((H, W, 4), dtype=np.uint8)
        arr[..., 0] = clair
        arr[..., 1] = clair
        arr[..., 2] = clair
        arr[..., 3] = alpha
        out.append(Image.fromarray(arr))
    return tuple(out)


@lru_cache(maxsize=260)
def pastille_lueur(couleur: str, diametre: int, intensite: float) -> Image.Image:
    n = 256
    yy, xx = np.mgrid[-1:1:n * 1j, -1:1:n * 1j]
    r = np.sqrt(xx * xx + yy * yy)
    a = np.clip(1.0 - r, 0.0, 1.0) ** 2.3 * clamp01(intensite)
    arr = np.zeros((n, n, 4), dtype=np.uint8)
    rgb = hex_rgba(couleur)[:3]
    arr[..., 0] = rgb[0]
    arr[..., 1] = rgb[1]
    arr[..., 2] = rgb[2]
    arr[..., 3] = np.clip(a * 255.0, 0, 255).astype(np.uint8)
    diametre = max(4, int(diametre))
    return Image.fromarray(arr).resize((diametre, diametre), Image.Resampling.BICUBIC)


def lueur_fond(dest: Image.Image, cx: float, cy: float, diam: float, couleur: str,
               intensite: float, opacite: float = 1.0) -> None:
    if opacite <= 0.004 or intensite <= 0.004:
        return
    i = quantif(intensite * opacite, 0.05)
    if i <= 0:
        return
    d = max(24, int(round(diam / 32.0)) * 32)
    poser(dest, pastille_lueur(couleur, d, i), cx, cy, 1.0, "centre")


def _fabriquer_particules():
    rng = np.random.default_rng(77)
    couleurs = [ORANGE_CLAIR, BLANC, BLEU_CLAIR, ORANGE_CLAIR, GRIS]
    tailles = [10, 14, 18, 24, 32]
    alphas = [0.45, 0.65, 0.85]
    scenes = []
    for _ in range(5):
        lst = []
        for _ in range(26):
            lst.append({
                "x": float(rng.uniform(0, W)),
                "y": float(rng.uniform(0, H)),
                "taille": int(rng.choice(tailles)),
                "vx": float(rng.uniform(-10, 10)),
                "vy": float(rng.uniform(-26, -6)),
                "phase": float(rng.uniform(0, math.tau)),
                "couleur": str(rng.choice(couleurs)),
                "alpha": float(rng.choice(alphas)),
            })
        scenes.append(lst)
    return scenes


_PARTICULES = None


def champ_particules(dest: Image.Image, t: float, scene_i: int) -> None:
    global _PARTICULES
    if _PARTICULES is None:
        _PARTICULES = _fabriquer_particules()
    for p in _PARTICULES[scene_i]:
        x = (p["x"] + p["vx"] * t + 22.0 * math.sin(t * 0.45 + p["phase"])) % (W + 80) - 40
        y = (p["y"] + p["vy"] * t + 16.0 * math.cos(t * 0.38 + p["phase"])) % (H + 80) - 40
        sp = pastille_lueur(p["couleur"], p["taille"], p["alpha"])
        poser(dest, sp, x, y, 1.0, "centre")


# ---------------------------------------------------------------------------
# Cartes en verre, pilules, barres, anneaux
# ---------------------------------------------------------------------------
@lru_cache(maxsize=256)
def carte_verre(largeur: int, hauteur: int, rayon: float = 24, pad: int = 56,
                teinte: str = "verre", accent: bool = False, lueur_or: float = 0.0,
                fond_alpha: float = 0.055, bord_alpha: float = 0.14):
    """Carte glassmorphism supersamplée 2x. Retourne (sprite, pad) — contenu en (pad, pad)."""
    largeur = int(largeur)
    hauteur = int(hauteur)
    pad = int(pad)
    s = SS
    Wc = (largeur + 2 * pad) * s
    Hc = (hauteur + 2 * pad) * s
    rect = (pad * s, pad * s, (pad + largeur) * s, (pad + hauteur) * s)
    r2 = max(1, int(round(min(rayon, hauteur / 2.0) * s)))
    canvas = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))

    # ombre portée
    ombre = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    do = ImageDraw.Draw(ombre)
    do.rounded_rectangle((rect[0], rect[1] + 12 * s, rect[2], rect[3] + 12 * s), radius=r2, fill=(0, 0, 0, 150))
    canvas.alpha_composite(ombre.filter(ImageFilter.GaussianBlur(18 * s)))

    # halo orange
    halo = lueur_or if lueur_or > 0 else (0.72 if accent else 0.0)
    if halo > 0.004:
        couche = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
        dc = ImageDraw.Draw(couche)
        dc.rounded_rectangle(rect, radius=r2, outline=hex_rgba(ORANGE_CLAIR, int(220 * min(1.0, halo))), width=3 * s)
        dc.rounded_rectangle(rect, radius=r2, fill=hex_rgba(ORANGE, int(52 * min(1.0, halo))))
        canvas.alpha_composite(couche.filter(ImageFilter.GaussianBlur(16 * s)))
        if accent and halo > 0.4:
            bord = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
            ImageDraw.Draw(bord).rounded_rectangle(rect, radius=r2, fill=hex_rgba(ORANGE, int(42 * min(1.0, halo))))
            canvas.alpha_composite(bord.filter(ImageFilter.GaussianBlur(4 * s)))
            body = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
            ImageDraw.Draw(body).rounded_rectangle(rect, radius=r2, fill=(18, 12, 9, 228))
            canvas.alpha_composite(body)

    # corps
    corps = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    if teinte == "sombre":
        fill = (10, 10, 15, 238)
    else:
        fill = (255, 255, 255, int(255 * fond_alpha))
    ImageDraw.Draw(corps).rounded_rectangle(rect, radius=r2, fill=fill)
    masque = Image.new("L", (Wc, Hc), 0)
    ImageDraw.Draw(masque).rounded_rectangle(rect, radius=r2, fill=255)
    # reflet supérieur
    grad_h = int(hauteur * 0.55 * s)
    if grad_h > 2:
        arr = np.zeros((grad_h, largeur * s, 4), dtype=np.uint8)
        alpha_grad = (np.linspace(30, 0, grad_h) ** 1.0).astype(np.uint8)
        arr[..., 0:3] = 255
        arr[..., 3] = alpha_grad[:, None]
        reflet = Image.fromarray(arr)
        corps.alpha_composite(reflet, (pad * s, pad * s))
    corps.putalpha(ImageChops.multiply(corps.getchannel("A"), masque))
    canvas.alpha_composite(corps)

    # bordure
    bord = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    if accent:
        c_bord = hex_rgba(ORANGE_CLAIR, int(255 * max(0.55, min(1.0, bord_alpha * 3.2))))
    else:
        c_bord = hex_rgba("#FFFFFF", int(255 * min(0.9, bord_alpha * 1.15)))
    ImageDraw.Draw(bord).rounded_rectangle(rect, radius=r2, outline=c_bord, width=max(2, int(round(1.6 * s))))
    canvas.alpha_composite(bord)

    canvas = canvas.resize((largeur + 2 * pad, hauteur + 2 * pad), Image.Resampling.LANCZOS)
    return canvas, pad


@lru_cache(maxsize=192)
def sprite_pilule(segments, pad_x: int = 28, pad_y: int = 18, rayon: float | None = None,
                  accent: bool = False, teinte: str = "verre", lueur_or: float = 0.0,
                  fond_alpha: float = 0.055, bord_alpha: float = 0.14, pad: int = 52):
    txt = sprite_riche(segments)
    w = int(txt.width + 2 * pad_x)
    h = int(txt.height + 2 * pad_y)
    r = float(rayon) if rayon is not None else h / 2.0
    carte, pad = carte_verre(w, h, r, pad=pad, teinte=teinte, accent=accent, lueur_or=lueur_or,
                             fond_alpha=fond_alpha, bord_alpha=bord_alpha)
    carte = carte.copy()
    poser(carte, txt, pad + w / 2.0, pad + h / 2.0, 1.0, "centre")
    return carte, pad


@lru_cache(maxsize=1)
def drapeau_rond(diam: int = 26) -> Image.Image:
    s = 4
    d = diam * s
    img = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    masque = Image.new("L", (d, d), 0)
    ImageDraw.Draw(masque).ellipse((0, 0, d - 1, d - 1), fill=255)
    bandes = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    db = ImageDraw.Draw(bandes)
    for i, c in enumerate((BLEU, "#FFFFFF", ROUGE)):
        db.rectangle((int(i * d / 3), 0, int((i + 1) * d / 3), d), fill=hex_rgba(c))
    img.paste(bandes, (0, 0), masque)
    reflet = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    ImageDraw.Draw(reflet).ellipse((-d * 0.2, -d * 0.7, d * 1.2, d * 0.45), fill=(255, 255, 255, 46))
    reflet.putalpha(ImageChops.multiply(reflet.getchannel("A"), masque))
    img.alpha_composite(reflet)
    ImageDraw.Draw(img).ellipse((1, 1, d - 2, d - 2), outline=(255, 255, 255, 76), width=max(2, d // 28))
    return img.resize((diam, diam), Image.Resampling.LANCZOS)


@lru_cache(maxsize=1)
def sprite_badge_fr():
    drapeau = drapeau_rond(26)
    txt = sprite_riche((seg("FR · 100 % FRANÇAIS", "inter", 18, 700, BLANC, esp=2.6),))
    pad = 46
    pad_x, pad_y = 24, 15
    w = drapeau.width + 13 + txt.width + 2 * pad_x
    h = max(drapeau.height, txt.height) + 2 * pad_y
    carte, pad = carte_verre(w, h, h / 2.0, pad=pad, accent=False, lueur_or=0.25, fond_alpha=0.06, bord_alpha=0.16)
    carte = carte.copy()
    cy = pad + h / 2.0
    poser(carte, drapeau, pad + pad_x, cy, 1.0, "gauche")
    poser(carte, txt, pad + pad_x + drapeau.width + 13, cy, 0.95, "gauche")
    return carte, pad


@lru_cache(maxsize=1024)
def barre_arrondie(largeur: int, hauteur: int, c1: str, c2: str, alpha: int = 255) -> Image.Image:
    largeur = max(2, int(largeur))
    hauteur = int(hauteur)
    s = SS
    Wc, Hc = largeur * s, hauteur * s
    masque = Image.new("L", (Wc, Hc), 0)
    ImageDraw.Draw(masque).rounded_rectangle((0, 0, Wc - 1, Hc - 1), radius=Hc // 2, fill=255)
    grad = _degrade_image((c1, c2), Wc, Hc)
    grad.putalpha(ImageChops.multiply(masque, Image.new("L", (Wc, Hc), alpha)))
    return grad.resize((largeur, hauteur), Image.Resampling.LANCZOS)


@lru_cache(maxsize=8)
def anneau_ellipse(largeur: int, hauteur: int, epaisseur: int, couleur: str, alpha: int = 255) -> Image.Image:
    s = 2
    Wc, Hc = largeur * s, hauteur * s
    ep = max(1, int(epaisseur * s))
    img = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    ImageDraw.Draw(img).ellipse((ep, ep, Wc - ep - 1, Hc - ep - 1), outline=hex_rgba(couleur, alpha), width=ep)
    return img.resize((largeur, hauteur), Image.Resampling.LANCZOS)


@lru_cache(maxsize=1)
def anneau_or_base() -> Image.Image:
    s = 2
    taille = 512
    img = Image.new("RGBA", (taille * s, taille * s), (0, 0, 0, 0))
    marge = 26 * s
    boite = (marge, marge, taille * s - marge - 1, taille * s - marge - 1)
    # halo + anneau net
    halo = Image.new("RGBA", img.size, (0, 0, 0, 0))
    ImageDraw.Draw(halo).ellipse(boite, outline=hex_rgba(ORANGE_CLAIR, 190), width=8 * s)
    img.alpha_composite(halo.filter(ImageFilter.GaussianBlur(10 * s)))
    ImageDraw.Draw(img).ellipse(boite, outline=hex_rgba(ORANGE_CLAIR, 235), width=max(2, 2 * s))
    ImageDraw.Draw(img).ellipse((boite[0] + 7 * s, boite[1] + 7 * s, boite[2] - 7 * s, boite[3] - 7 * s),
                                 outline=(255, 255, 255, 70), width=max(2, s))
    return img.resize((taille, taille), Image.Resampling.LANCZOS)


@lru_cache(maxsize=1)
def barre_tricolore_base() -> Image.Image:
    largeur, hauteur = 520, 5
    s = SS
    Wc, Hc = largeur * s, hauteur * s
    masque = Image.new("L", (Wc, Hc), 0)
    ImageDraw.Draw(masque).rounded_rectangle((0, 0, Wc - 1, Hc - 1), radius=Hc // 2, fill=255)
    grad = _degrade_image((BLEU, "#6FB4FF", "#FFFFFF", "#FF8A7E", ROUGE), Wc, Hc)
    grad.putalpha(masque)
    base = grad.resize((largeur, hauteur), Image.Resampling.LANCZOS)
    pad = 14
    canvas = Image.new("RGBA", (largeur + 2 * pad, hauteur + 2 * pad), (0, 0, 0, 0))
    halo = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    halo.alpha_composite(base, (pad, pad))
    halo = halo.filter(ImageFilter.GaussianBlur(7))
    halo.putalpha(halo.getchannel("A").point(lambda v: int(v * 0.75)))
    canvas.alpha_composite(halo)
    canvas.alpha_composite(base, (pad, pad))
    return canvas


# ---------------------------------------------------------------------------
# Titre 3D extrudé
# ---------------------------------------------------------------------------
@lru_cache(maxsize=32)
def titre_3d(segments, profondeur: float = 12.0, lueur_rayon: float = 28.0,
             lueur_force: float = 0.72, paroi_claire: str = ORANGE,
             paroi_sombre: str = "#3A1600"):
    """Texte 3D : face dégradée + extrusion + lueur orange. Retourne (image, ax, ay) ancré au centre de la face."""
    face2 = _composer_riche(segments, SS, rogner=True, reduire=False)
    depth2 = max(1, int(round(profondeur * SS)))
    blur2 = max(1.0, lueur_rayon * SS)
    pad2 = int(blur2 * 2.4) + 6
    fw, fh = face2.size
    Wc = fw + 2 * pad2 + depth2
    Hc = fh + 2 * pad2 + depth2
    alpha = face2.getchannel("A")

    # halo orange derrière
    halo_src = Image.new("L", (Wc, Hc), 0)
    halo_src.paste(alpha, (pad2, pad2))
    halo = Image.new("RGBA", (Wc, Hc), hex_rgba(ORANGE, 0)[:3] + (0,))
    halo.putalpha(halo_src.filter(ImageFilter.GaussianBlur(blur2)).point(lambda v: int(min(255, v * lueur_force))))
    canvas = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    canvas.alpha_composite(halo)
    halo2 = Image.new("RGBA", (Wc, Hc), hex_rgba(ORANGE_CLAIR, 0)[:3] + (0,))
    halo2.putalpha(halo_src.filter(ImageFilter.GaussianBlur(max(1.0, blur2 * 0.3))).point(lambda v: int(min(255, v * lueur_force * 0.8))))
    canvas.alpha_composite(halo2)

    # extrusion (paroi)
    for d in range(depth2, 0, -1):
        x = 1.0 - d / float(depth2)
        coul = melange_couleurs(paroi_sombre, paroi_claire, x ** 0.85)
        sil = Image.new("RGBA", (fw, fh), coul + (0,))
        sil.putalpha(alpha.point(lambda v: int(v * (0.9 + 0.08 * x))))
        canvas.alpha_composite(sil, (pad2 + int(round(d * 0.34)), pad2 + d))
    canvas.alpha_composite(face2, (pad2, pad2))

    # léger liseré lumineux haut
    liseré = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    liseré.paste(face2, (pad2, pad2 - 1))
    liseré.putalpha(liseré.getchannel("A").point(lambda v: int(v * 0.35)))
    canvas.alpha_composite(liseré)

    img = canvas.resize((max(1, Wc // SS), max(1, Hc // SS)), Image.Resampling.LANCZOS)
    ax = (pad2 + fw / 2.0) / SS
    ay = (pad2 + fh / 2.0) / SS
    return img, ax, ay


# ---------------------------------------------------------------------------
# Icône vectorielle GitHub (Octocat) depuis mark-github.svg
# ---------------------------------------------------------------------------
def _arc_svg(x1, y1, rx, ry, phi, fa, fs, x2, y2):
    if rx == 0 or ry == 0:
        return [(x2, y2)]
    phi_r = math.radians(phi % 360.0)
    cphi, sphi = math.cos(phi_r), math.sin(phi_r)
    dx, dy = (x1 - x2) / 2.0, (y1 - y2) / 2.0
    x1p = cphi * dx + sphi * dy
    y1p = -sphi * dx + cphi * dy
    rx, ry = abs(rx), abs(ry)
    lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry)
    if lam > 1.0:
        sl = math.sqrt(lam)
        rx *= sl
        ry *= sl
    num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p
    den = rx * rx * y1p * y1p + ry * ry * x1p * x1p
    coef = 0.0 if den == 0 else math.sqrt(max(0.0, num / den)) * (-1.0 if fa == fs else 1.0)
    cxp = coef * (rx * y1p / ry)
    cyp = coef * (-ry * x1p / rx)
    cx = cphi * cxp - sphi * cyp + (x1 + x2) / 2.0
    cy = sphi * cxp + cphi * cyp + (y1 + y2) / 2.0
    t1 = math.atan2((y1p - cyp) / ry, (x1p - cxp) / rx)
    t2 = math.atan2((-y1p - cyp) / ry, (-x1p - cxp) / rx)
    dt = t2 - t1
    if fs == 0 and dt > 0:
        dt -= math.tau
    elif fs == 1 and dt < 0:
        dt += math.tau
    n = max(4, int(abs(dt) / 0.10))
    pts = []
    for k in range(1, n + 1):
        th = t1 + dt * k / n
        pts.append((cphi * rx * math.cos(th) - sphi * ry * math.sin(th) + cx,
                    sphi * rx * math.cos(th) + cphi * ry * math.sin(th) + cy))
    return pts


def _svg_polygones(d: str):
    tokens = re.findall(r"[MmLlHhVvCcSsQqTtAaZz]|[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?", d)
    i = 0
    cmd = None
    x = y = 0.0
    sx = sy = 0.0
    last_c = None
    last_q = None
    polys = []
    cur = []

    def num():
        nonlocal i
        v = float(tokens[i])
        i += 1
        return v

    def cubic(p0, p1, p2, p3, n=14):
        pts = []
        for k in range(1, n + 1):
            t = k / n
            mt = 1.0 - t
            pts.append((mt ** 3 * p0[0] + 3 * mt * mt * t * p1[0] + 3 * mt * t * t * p2[0] + t ** 3 * p3[0],
                        mt ** 3 * p0[1] + 3 * mt * mt * t * p1[1] + 3 * mt * t * t * p2[1] + t ** 3 * p3[1]))
        return pts

    while i < len(tokens):
        if tokens[i].isalpha():
            cmd = tokens[i]
            i += 1
        if cmd is None:
            break
        if cmd in "Zz":
            if cur:
                polys.append(cur)
                cur = []
            x, y = sx, sy
            last_c = last_q = None
            cmd = None
            continue
        rel = cmd.islower()
        C = cmd.upper()
        ox, oy = (x, y) if rel else (0.0, 0.0)
        if C == "M":
            nx, ny = num() + ox, num() + oy
            if cur:
                polys.append(cur)
            cur = [(nx, ny)]
            x, y = nx, ny
            sx, sy = nx, ny
            last_c = last_q = None
            cmd = "l" if rel else "L"
        elif C == "L":
            nx, ny = num() + ox, num() + oy
            cur.append((nx, ny))
            x, y = nx, ny
            last_c = last_q = None
        elif C == "H":
            nx = num() + (x if rel else 0.0)
            cur.append((nx, y))
            x = nx
            last_c = last_q = None
        elif C == "V":
            ny = num() + (y if rel else 0.0)
            cur.append((x, ny))
            y = ny
            last_c = last_q = None
        elif C == "C":
            x1, y1, x2, y2, nx, ny = num() + ox, num() + oy, num() + ox, num() + oy, num() + ox, num() + oy
            cur.extend(cubic((x, y), (x1, y1), (x2, y2), (nx, ny)))
            x, y = nx, ny
            last_c = (x2, y2)
            last_q = None
        elif C == "S":
            x2, y2, nx, ny = num() + ox, num() + oy, num() + ox, num() + oy
            x1, y1 = (2 * x - last_c[0], 2 * y - last_c[1]) if last_c else (x, y)
            cur.extend(cubic((x, y), (x1, y1), (x2, y2), (nx, ny)))
            x, y = nx, ny
            last_c = (x2, y2)
            last_q = None
        elif C == "Q":
            x1, y1, nx, ny = num() + ox, num() + oy, num() + ox, num() + oy
            p0 = (x, y)
            pts = []
            for k in range(1, 15):
                t = k / 14.0
                mt = 1.0 - t
                pts.append((mt * mt * p0[0] + 2 * mt * t * x1 + t * t * nx, mt * mt * p0[1] + 2 * mt * t * y1 + t * t * ny))
            cur.extend(pts)
            x, y = nx, ny
            last_q = (x1, y1)
            last_c = None
        elif C == "T":
            nx, ny = num() + ox, num() + oy
            x1, y1 = (2 * x - last_q[0], 2 * y - last_q[1]) if last_q else (x, y)
            p0 = (x, y)
            pts = []
            for k in range(1, 15):
                t = k / 14.0
                mt = 1.0 - t
                pts.append((mt * mt * p0[0] + 2 * mt * t * x1 + t * t * nx, mt * mt * p0[1] + 2 * mt * t * y1 + t * t * ny))
            cur.extend(pts)
            x, y = nx, ny
            last_q = (x1, y1)
            last_c = None
        elif C == "A":
            rx, ry, rot, fa, fs = num(), num(), num(), int(num()), int(num())
            nx, ny = num() + ox, num() + oy
            cur.extend(_arc_svg(x, y, rx, ry, rot, fa, fs, nx, ny))
            x, y = nx, ny
            last_c = last_q = None
        else:
            break
    if cur:
        polys.append(cur)
    return polys


@lru_cache(maxsize=16)
def octocat_blanc(taille: int = 92) -> Image.Image:
    try:
        svg = MARQUE_SVG.read_text(encoding="utf-8")
        d = re.search(r'd="([^"]+)"', svg).group(1)
        polys = _svg_polygones(d)
    except Exception:
        polys = []
    s = 4
    size2 = int(round(taille * s))
    img = Image.new("RGBA", (size2, size2), (0, 0, 0, 0))
    dr = ImageDraw.Draw(img)
    f = size2 / 16.0
    if polys:
        for poly in polys:
            pts = [(px * f, py * f) for px, py in poly]
            if len(pts) >= 3:
                dr.polygon(pts, fill=hex_rgba(BLANC))
    else:
        dr.ellipse((size2 * 0.1, size2 * 0.1, size2 * 0.9, size2 * 0.9), fill=hex_rgba(BLANC))
    return img.resize((taille, taille), Image.Resampling.LANCZOS)


# ---------------------------------------------------------------------------
# Logo 3D : plaque icône Frython en perspective + extrusion
# ---------------------------------------------------------------------------
_ICONE_SRC = None


def icone_source() -> Image.Image:
    global _ICONE_SRC
    if _ICONE_SRC is None:
        _ICONE_SRC = Image.open(ICONE_512).convert("RGBA").resize((512, 512), Image.Resampling.LANCZOS)
    return _ICONE_SRC


@lru_cache(maxsize=32)
def _ombre_ellipse(largeur: int, hauteur: int, alpha: int = 130) -> Image.Image:
    s = 2
    Wc, Hc = (largeur + 60) * s, (hauteur + 60) * s
    img = Image.new("RGBA", (Wc, Hc), (0, 0, 0, 0))
    ImageDraw.Draw(img).ellipse((30 * s, 30 * s, Wc - 30 * s, Hc - 30 * s), fill=(0, 0, 0, alpha))
    img = img.filter(ImageFilter.GaussianBlur(12 * s))
    return img.resize((largeur + 60, hauteur + 60), Image.Resampling.LANCZOS)


def composer_icone_3d(dest: Image.Image, cx: float, cy: float, t: float, taille: float = 224,
                      phase: float = 0.0, opacite: float = 1.0, lueur: float = 0.72) -> None:
    """Plaque Frython animée en pseudo-3D (rotation Y, roulis, extrusion, reflet, halo, Ombre)."""
    if opacite <= 0.004:
        return
    src = icone_source()
    g = int(taille * 3.3)
    gc = g // 2
    groupe = Image.new("RGBA", (g, g), (0, 0, 0, 0))

    # halo orange
    if lueur > 0.004:
        halo = pastille_lueur(ORANGE, int(round(taille * 2.7 / 32) * 32), quantif(lueur, 0.05))
        poser(groupe, halo, gc, gc, 1.0, "centre")

    # ombre au sol
    bob = 9.0 * math.sin(t * 1.05 + phase)
    ombre = _ombre_ellipse(int(taille * 1.05), int(taille * 0.20), 140)
    poser(groupe, ombre, gc, gc + taille * 0.68, 0.9, "centre")

    # anneau orbitale incliné
    anneau = anneau_ellipse(int(taille * 1.62), int(taille * 0.42), 2, ORANGE_CLAIR, 95)
    angle_anneau = 12.0 * math.sin(t * 0.45 + phase)
    anneau_r = anneau.rotate(angle_anneau, resample=Image.Resampling.BICUBIC, expand=True)
    poser(groupe, anneau_r, gc, gc + taille * 0.08, 1.0, "centre")

    # perspective : trapèze source -> rectangle
    s = 0.40 * math.sin(t * 0.80 + phase) + 0.07 * math.sin(t * 1.75 + phase * 0.6)
    yL = 22.0 + 42.0 * s
    yR = 22.0 - 42.0 * s
    xL = 8.0 + 6.0 * s
    xR = 504.0 + 6.0 * s
    quad = (xL, yL, xL, 512.0 - yL, xR, 512.0 - yR, xR, yR)
    tp = int(round(taille))
    ic = src.transform((tp, tp), Image.Transform.QUAD, quad, resample=Image.Resampling.BICUBIC)
    roulis = 4.2 * math.sin(t * 0.55 + phase * 1.5)
    ic = ic.rotate(roulis, resample=Image.Resampling.BICUBIC, expand=True)

    # extrusion : copies sombres décalées derrière
    prof = max(4, int(taille * 0.045))
    alpha_ic = ic.getchannel("A")
    for d in range(prof, 0, -1):
        x = 1.0 - d / float(prof)
        coul = melange_couleurs("#170B04", "#C24E00", x ** 0.9)
        sil = Image.new("RGBA", ic.size, coul + (0,))
        sil.putalpha(alpha_ic.point(lambda v: int(v * 0.96)))
        poser(groupe, sil, gc - ic.width / 2.0 + d * 0.36 + 2 * math.sin(t * 0.5 + phase * 0.6),
              gc + bob - ic.height / 2.0 + d, 1.0, "hg")

    # reflet spéculaire qui balaie la plaque
    arr_ic = np.asarray(ic, dtype=np.uint8).copy()
    hh, ww = arr_ic.shape[:2]
    yy, xx = np.mgrid[0:hh, 0:ww].astype(np.float32)
    u = (xx + yy * 0.6) / float(ww + hh * 0.6)
    pos_bal = ((t * 0.42 + phase * 0.17) % 1.7) - 0.35
    bande = np.exp(-((u - pos_bal) / 0.055) ** 2) * 64.0
    bande2 = np.exp(-((u - pos_bal + 0.075) / 0.02) ** 2) * 26.0
    a_spec = np.minimum(255.0, (bande + bande2) * (arr_ic[..., 3].astype(np.float32) / 255.0))
    spec = np.zeros_like(arr_ic)
    spec[..., 0:3] = 255
    spec[..., 3] = a_spec.astype(np.uint8)
    ic = Image.alpha_composite(ic, Image.fromarray(spec))

    poser(groupe, ic, gc - ic.width / 2.0 + 2 * math.sin(t * 0.5 + phase * 0.6),
          gc + bob - ic.height / 2.0, 1.0, "hg")

    poser(dest, groupe, cx - gc, cy - gc, opacite, "hg")


# ---------------------------------------------------------------------------
# Décor de la scène 3 : badges de vitesse, appel 178×, carte GitHub
# ---------------------------------------------------------------------------
def fmt_sec(x: float) -> str:
    s = f"{x:.3f}".rstrip("0").rstrip(".")
    return s.replace(".", ",") + " s"


@lru_cache(maxsize=32)
def sprite_badge_vitesse(indice: int, accent: bool) -> Image.Image:
    b = BENCHMARKS[indice]
    if accent:
        segments = (seg(b["speedup"], "inter", 40 if b.get("highlight_super") else 36, 700, ORANGE_CLAIR, esp=-0.5),)
        sp = sprite_riche(segments, lueur=(ORANGE, 10, 0.6))
    else:
        segments = (seg(b["speedup"], "inter", 31, 700, BLANC, esp=-0.3),)
        sp = sprite_riche(segments)
    return sp


@lru_cache(maxsize=1)
def sprite_appel_178():
    segments_titre = (
        seg("178×", "space", 206, 700, ("grad", "#FFD08A", ORANGE_CLAIR, ORANGE)),
    )
    titre = titre_3d(segments_titre, profondeur=14.0, lueur_rayon=34.0, lueur_force=0.7)
    txt_plus = sprite_riche((seg("PLUS RAPIDE", "inter", 40, 700, BLANC, esp=10.0),))
    txt_sub = sprite_riche((seg("0,015 s vs 2,69 s (fib 35)", "mono", 28, 500, "#C7C7CC"),))
    largeur, hauteur, pad = 1080, 440, 68
    carte, pad = carte_verre(largeur, hauteur, 44, pad=pad, teinte="sombre", accent=True, lueur_or=0.95,
                             fond_alpha=0.06, bord_alpha=0.22)
    carte = carte.copy()
    cx = pad + largeur / 2.0
    cy0 = pad
    poser_ancre(carte, titre, cx, cy0 + 128, 1.0)
    poser(carte, txt_plus, cx, cy0 + 292, 0.98, "centre")
    # séparateur dégradé
    sep = barre_arrondie(420, 3, "#FF9E42", "#FF6B00")
    sep = avec_opacite(sep, 0.65)
    poser(carte, sep, cx, cy0 + 342, 1.0, "centre")
    poser(carte, txt_sub, cx, cy0 + 388, 0.95, "centre")
    # petite étiquette en haut
    etiquette = sprite_riche((seg("FIBONACCI · FIB 35", "inter", 17, 700, ORANGE_CLAIR, esp=4.0),))
    poser(carte, etiquette, cx, cy0 + 22, 0.85, "centre")
    return carte, cx, pad + hauteur / 2.0


@lru_cache(maxsize=1)
def sprite_appel_178_vertical():
    segments_titre = (
        seg("178×", "space", 190, 700, ("grad", "#FFD08A", ORANGE_CLAIR, ORANGE)),
    )
    titre = titre_3d(segments_titre, profondeur=12.0, lueur_rayon=30.0, lueur_force=0.7)
    txt_plus = sprite_riche((seg("PLUS RAPIDE", "inter", 38, 700, BLANC, esp=9.0),))
    txt_sub = sprite_riche((seg("0,015 s vs 2,69 s (fib 35)", "mono", 26, 500, "#C7C7CC"),))
    largeur, hauteur, pad = 940, 480, 68
    carte, pad = carte_verre(largeur, hauteur, 44, pad=pad, teinte="sombre", accent=True, lueur_or=0.95,
                             fond_alpha=0.06, bord_alpha=0.22)
    carte = carte.copy()
    cx = pad + largeur / 2.0
    cy0 = pad
    etiquette = sprite_riche((seg("FIBONACCI · FIB 35", "inter", 18, 700, ORANGE_CLAIR, esp=4.0),))
    poser(carte, etiquette, cx, cy0 + 42, 0.85, "centre")
    poser_ancre(carte, titre, cx, cy0 + 148, 1.0)
    poser(carte, txt_plus, cx, cy0 + 304, 0.98, "centre")
    sep = avec_opacite(barre_arrondie(420, 3, "#FF9E42", "#FF6B00"), 0.65)
    poser(carte, sep, cx, cy0 + 350, 1.0, "centre")
    poser(carte, txt_sub, cx, cy0 + 398, 0.95, "centre")
    return carte, cx, pad + hauteur / 2.0


@lru_cache(maxsize=8)
def labels_bench_vertical(i: int):
    b = BENCHMARKS[i]
    lab = sprite_riche((seg(b["label"], "inter", 27, 600, BLANC, esp=-0.2),))
    tim = sprite_riche((seg(f"{fmt_sec(b['fry'])} vs {fmt_sec(b['cpy'])}", "mono", 18, 500, GRIS),))
    return lab, tim


@lru_cache(maxsize=1)
def sprite_surligne_row_vertical():
    return carte_verre(940, 112, 26, pad=34, teinte="verre", accent=False, lueur_or=0.65,
                       fond_alpha=0.065, bord_alpha=0.20)


@lru_cache(maxsize=1)
def sprite_track_bench_vertical():
    return barre_arrondie(912, 14, "#FFFFFF", "#FFFFFF", alpha=18)


@lru_cache(maxsize=1)
def sprite_eclat_or() -> Image.Image:
    """Halo orange plein écran pour les flashs."""
    n = 512
    yy, xx = np.mgrid[-1:1:n * 1j, -1:1:n * 1j]
    r = np.sqrt((xx * 1.05) ** 2 + (yy * 1.35) ** 2)
    a = np.clip(1.0 - r, 0.0, 1.0) ** 2.0
    arr = np.zeros((n, n, 4), dtype=np.uint8)
    rgb = hex_rgba(ORANGE)[:3]
    arr[..., 0], arr[..., 1], arr[..., 2] = rgb
    arr[..., 3] = np.clip(a * 255.0, 0, 255).astype(np.uint8)
    return Image.fromarray(arr).resize((W + 200, H + 200), Image.Resampling.BICUBIC)


@lru_cache(maxsize=8)
def tuile_octocat(taille: int = 136) -> Image.Image:
    s = SS
    d = taille * s
    img = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    ImageDraw.Draw(img).rounded_rectangle((0, 0, d - 1, d - 1), radius=int(32 * s), fill=(255, 255, 255, 22),
                                          outline=(255, 255, 255, 44), width=max(2, int(1.6 * s)))
    chat = octocat_blanc(88)
    chat2 = chat.resize((chat.width * s, chat.height * s), Image.Resampling.LANCZOS)
    img.alpha_composite(chat2, ((d - chat2.width) // 2, (d - chat2.height) // 2))
    return img.resize((taille, taille), Image.Resampling.LANCZOS)


@lru_cache(maxsize=4)
def bouton_fleche(diam: int = 76) -> Image.Image:
    s = SS
    pad = 26
    c = (diam + 2 * pad) * s
    dc = c // 2
    img = Image.new("RGBA", (c, c), (0, 0, 0, 0))
    # halo
    halo = Image.new("RGBA", (c, c), (0, 0, 0, 0))
    ImageDraw.Draw(halo).ellipse((dc - diam * s // 2, dc - diam * s // 2, dc + diam * s // 2, dc + diam * s // 2),
                                 fill=hex_rgba(ORANGE, 190))
    img.alpha_composite(halo.filter(ImageFilter.GaussianBlur(9 * s)))
    # disque dégradé
    d = diam * s
    masque = Image.new("L", (d, d), 0)
    ImageDraw.Draw(masque).ellipse((0, 0, d - 1, d - 1), fill=255)
    grad = _degrade_image((ORANGE_CLAIR, ORANGE), d, d)
    grad.putalpha(masque)
    img.alpha_composite(grad, (dc - d // 2, dc - d // 2))
    # flèche diagonale blanche
    dr = ImageDraw.Draw(img)
    lw = max(3, int(4.6 * s))
    p1 = (dc - 11 * s, dc + 11 * s)
    p2 = (dc + 11 * s, dc - 11 * s)
    p3 = (dc - 3 * s, dc - 11 * s)
    p4 = (dc + 11 * s, dc + 3 * s)
    dr.line((p1, p2), fill=hex_rgba(BLANC), width=lw)
    dr.line((p3, p2), fill=hex_rgba(BLANC), width=lw)
    dr.line((p4, p2), fill=hex_rgba(BLANC), width=lw)
    # joint rond aux extrémités
    for p in (p1, p3, p4, p2):
        rr = lw / 2.0
        dr.ellipse((p[0] - rr, p[1] - rr, p[0] + rr, p[1] + rr), fill=hex_rgba(BLANC))
    return img.resize((diam + 2 * pad, diam + 2 * pad), Image.Resampling.LANCZOS)


@lru_cache(maxsize=1)
def sprite_carte_github():
    """Carte glassmorphism GitHub 1140×216 (sprite avec pad). Centrée en (960, 660) -> coin sprite (326, 488)."""
    largeur, hauteur, pad = 1140, 216, 64
    carte, pad = carte_verre(largeur, hauteur, 44, pad=pad, teinte="verre", accent=True, lueur_or=0.42,
                             fond_alpha=0.065, bord_alpha=0.16)
    carte = carte.copy()
    cy = pad + hauteur / 2.0
    # tuile Octocat
    tuile = tuile_octocat(136)
    poser(carte, tuile, pad + 48, pad + 108, 1.0, "gauche")
    # textes
    repo = sprite_riche((
        seg("github.com/", "inter", 42, 600, "#A1A1A6"),
        seg("Artleboss2/frython", "inter", 42, 700, BLANC, esp=-0.4),
    ))
    poser(carte, repo, pad + 214, cy - 25, 1.0, "gauche")
    badge = sprite_riche((
        seg("Open Source", "inter", 21, 600, ORANGE_CLAIR, esp=1.4),
        seg("  •  ", "inter", 21, 600, GRIS),
        seg("Rust Engine", "inter", 21, 600, "#D6D6DB", esp=1.4),
        seg("  •  ", "inter", 21, 600, GRIS),
        seg("Native VM", "inter", 21, 600, "#D6D6DB", esp=1.4),
    ))
    poser(carte, badge, pad + 215, cy + 31, 0.92, "gauche")
    # bouton flèche
    bouton = bouton_fleche(76)
    poser(carte, bouton, pad + largeur - 48 - 38, cy, 1.0, "centre")
    return carte, pad


@lru_cache(maxsize=1)
def sprite_carte_github_vertical():
    """Carte GitHub 960×300 pour le format vertical. Retourne (sprite, pad, dx_bouton, dx_pulse)."""
    largeur, hauteur, pad = 960, 300, 64
    carte, pad = carte_verre(largeur, hauteur, 44, pad=pad, teinte="verre", accent=True, lueur_or=0.42,
                             fond_alpha=0.065, bord_alpha=0.16)
    carte = carte.copy()
    tuile = tuile_octocat(136)
    poser(carte, tuile, pad + 46, pad + 92, 1.0, "gauche")
    repo1 = sprite_riche((seg("github.com/", "inter", 30, 600, "#A1A1A6"),))
    poser(carte, repo1, pad + 210, pad + 66, 1.0, "gauche")
    repo2 = sprite_riche((seg("Artleboss2/frython", "inter", 38, 700, BLANC, esp=-0.4),))
    poser(carte, repo2, pad + 210, pad + 112, 1.0, "gauche")
    bouton = bouton_fleche(74)
    xb = pad + largeur - 54 - 37
    yb = pad + 92
    poser(carte, bouton, xb, yb, 1.0, "centre")
    sep = Image.new("RGBA", (largeur - 96, 1), (255, 255, 255, 24))
    carte.alpha_composite(sep, (pad + 48, pad + 182))
    badge = sprite_riche((
        seg("Open Source", "inter", 23, 600, ORANGE_CLAIR, esp=1.4),
        seg("  •  ", "inter", 23, 600, GRIS),
        seg("Rust Engine", "inter", 23, 600, "#D6D6DB", esp=1.4),
        seg("  •  ", "inter", 23, 600, GRIS),
        seg("Native VM", "inter", 23, 600, "#D6D6DB", esp=1.4),
    ))
    poser(carte, badge, pad + largeur / 2.0, pad + 230, 0.92, "centre")
    return carte, pad, xb - (pad + largeur / 2.0), 0.0


@lru_cache(maxsize=1)
def sprite_pied_outro():
    return sprite_riche((
        seg("Téléchargez ", "inter", 28, 500, GRIS),
        seg("frython.exe", "mono", 27, 600, BLANC),
        seg(" dès aujourd'hui.", "inter", 28, 500, GRIS),
    ))


@lru_cache(maxsize=1)
def sprite_eyebrow_outro():
    return sprite_riche((seg("REJOIGNEZ LE MOUVEMENT", "inter", 22, 700, GRIS, esp=5.5),))


@lru_cache(maxsize=1)
def sprite_eyebrow_eco():
    return sprite_riche((seg("ÉCOSYSTÈME COMPLET", "inter", 22, 700, GRIS, esp=5.5),))


@lru_cache(maxsize=1)
def sprite_header_bench():
    return sprite_riche((
        seg("🐓 ", "space", 52, 700, BLANC),
        seg("Frython 3.4", "space", 56, 700, BLANC, esp=-0.5),
        seg("   vs   ", "space", 40, 600, GRIS),
        seg("🐍 ", "space", 52, 700, BLANC),
        seg("CPython 3.14", "space", 56, 700, "#B8B8BF", esp=-0.5),
    ))


@lru_cache(maxsize=1)
def sprite_legende_bench():
    return sprite_riche((
        seg("● ", "inter", 17, 700, ORANGE_CLAIR),
        seg("Frython 3.4", "inter", 22, 600, "#D6D6DB"),
        seg("      ● ", "inter", 17, 700, "#8A8A92"),
        seg("CPython 3.14", "inter", 22, 600, GRIS),
        seg("      temps plus court = plus rapide", "inter", 22, 500, GRIS),
    ))


@lru_cache(maxsize=1)
def sprite_note_bench():
    return sprite_riche((seg("Benchmarks Frython 3.4 — plus court = plus rapide", "inter", 18, 500, GRIS, esp=0.4),))
# ---------------------------------------------------------------------------
# Synchronisation sur les mots prononcés
# ---------------------------------------------------------------------------
def temps_mot(scene_i: int, needle, defaut: float) -> float:
    """Instant local (dans la scène) où un mot commence, d'après les WordBoundary edge-tts."""
    if isinstance(needle, str):
        needle = [needle]
    for b in CTX.get("frontieres", [[]])[scene_i]:
        t = b["text"].lower()
        if any(n.lower() in t for n in needle):
            return CTX["leads"][scene_i] + b["offset"] - 0.04
    return defaut


# ---------------------------------------------------------------------------
# SCÈNE 1 — L'Accroche & La Mission
# ---------------------------------------------------------------------------
@lru_cache(maxsize=1)
def phrase_accroche_2():
    f = police("inter", 82, 700)
    prefixe = "...quand on peut dominer le code en "
    segs = (
        seg(prefixe, "inter", 82, 700, BLANC, esp=-0.8),
        seg("français", "inter", 82, 700, ("grad", BLEU, "#4C9EEB", "#FFFFFF", ROUGE_CLAIR, ROUGE), esp=-0.8),
        seg(" ?", "inter", 82, 700, BLANC, esp=-0.8),
    )
    sp = sprite_riche(segs, rogner=False)
    wpre = f.getlength(prefixe)
    wword = f.getlength("français")
    return sp, wpre, wword


@lru_cache(maxsize=1)
def phrase_accroche_vertical():
    f = police("inter", 78, 700)
    prefixe = "le code en "
    segs = (
        seg(prefixe, "inter", 78, 700, BLANC, esp=-0.6),
        seg("français", "inter", 78, 700, ("grad", BLEU, "#4C9EEB", "#FFFFFF", ROUGE_CLAIR, ROUGE), esp=-0.6),
        seg(" ?", "inter", 78, 700, BLANC, esp=-0.6),
    )
    sp = sprite_riche(segs, rogner=False)
    wpre = f.getlength(prefixe)
    wword = f.getlength("français")
    return sp, wpre, wword


def scene1(t: float) -> Image.Image:
    frame = fond_base().copy()
    if FORMAT == "vertical":
        lueur_fond(frame, 540, 380, 1300, BLEU, 0.20)
        lueur_fond(frame, 700, 1500, 1400, ORANGE, 0.26)
        lueur_fond(frame, 120, 1300, 900, ROUGE, 0.08)
        champ_particules(frame, t, 0)

        pb = ease_out_expo(clamp01((t - 0.10) / 0.75))
        if pb > 0.004:
            badge, padb = sprite_badge_fr()
            poser(frame, badge, 540, 640 + 14 * (1 - pb), min(0.92, pb), "centre")

        # Avant : « Pourquoi programmer / en anglais... »
        p1 = ease_out_expo(clamp01((t - 0.18) / 0.80))
        sortie1 = ease_in_out_cubic(clamp01((t - 1.36) / 0.28))
        if p1 > 0.004 and sortie1 < 0.996:
            sp1a = sprite_riche((seg("Pourquoi programmer", "inter", 74, 600, GRIS, esp=-0.6),))
            sp1b = sprite_riche((seg("en anglais...", "inter", 74, 600, GRIS, esp=-0.6),))
            e1 = 0.94 + 0.06 * p1
            op1 = p1 * (1 - sortie1)
            dy1 = 26 * (1 - p1) - 34 * sortie1
            poser(frame, echelle_sprite(sp1a, e1), 540, 930 + dy1, op1, "centre")
            poser(frame, echelle_sprite(sp1b, e1), 540, 1046 + dy1, op1, "centre")

        # Après : « ...quand on peut dominer / le code en français ? »
        p2 = ease_out_expo(clamp01((t - 1.44) / 0.70))
        if p2 > 0.004:
            sp2a = sprite_riche((seg("...quand on peut dominer", "inter", 78, 700, BLANC, esp=-0.8),))
            poser(frame, echelle_sprite(sp2a, 0.95 + 0.05 * p2), 540, 955 + 30 * (1 - p2), p2, "centre")
            sp2, wpre, wword = phrase_accroche_vertical()
            t_fr = CTX.get("t_francais", 2.6)
            imp = 0.0
            if t >= t_fr:
                u = clamp01((t - t_fr) / 0.9)
                imp = math.sin(math.pi * u) if u < 1.0 else 0.0
            e2 = 0.95 + 0.05 * p2 + 0.014 * imp
            y2 = 1074 + 30 * (1 - p2)
            word_cx = 540 + ((wpre + wword / 2.0) - sp2.width / 2.0) * e2
            if t >= t_fr:
                lueur_fond(frame, word_cx, y2, 560, "#6FB4FF", 0.30 * max(0.35, imp))
            img2 = echelle_sprite(sp2, e2)
            poser(frame, img2, 540, y2, p2, "centre")
            if t >= t_fr:
                pu = ease_out_expo(clamp01((t - t_fr) / 0.65))
                if pu > 0.01:
                    base = barre_tricolore_base()
                    cible = wword * e2 * 0.96
                    lb = max(8, int(cible * pu + 28))
                    bar = redimensionner(base, lb, max(1, int(base.height * e2)))
                    y_bar = y2 + (sp2.height * e2) / 2.0 + 14 * (1 - p2) + 2
                    poser(frame, bar, word_cx, y_bar, 0.95 * p2, "centre")
        return frame

    # halos d'ambiance (bleu / blanc / rouge en clin d'œil au drapeau)
    lueur_fond(frame, 1480 + 36 * math.sin(t * 0.3), 860, 1500, ORANGE, 0.30)
    lueur_fond(frame, 150, 190, 1250, BLEU, 0.22)
    lueur_fond(frame, 1770, 170, 1000, ROUGE, 0.10)
    champ_particules(frame, t, 0)

    # badge FR en haut
    pb = ease_out_expo(clamp01((t - 0.10) / 0.75))
    if pb > 0.004:
        badge, padb = sprite_badge_fr()
        poser(frame, badge, 960, 86 + 14 * (1 - pb), min(0.92, pb), "centre")

    # ligne 1 : « Pourquoi programmer en anglais... »
    p1 = ease_out_expo(clamp01((t - 0.18) / 0.80))
    sortie1 = ease_in_out_cubic(clamp01((t - 1.36) / 0.28))
    if p1 > 0.004 and sortie1 < 0.996:
        sp1 = sprite_riche((seg("Pourquoi programmer en anglais...", "inter", 72, 600, GRIS, esp=-0.6),))
        e1 = 0.94 + 0.06 * p1
        img1 = echelle_sprite(sp1, e1)
        poser(frame, img1, 960, 466 + 26 * (1 - p1) - 38 * sortie1, p1 * (1 - sortie1), "centre")

    # ligne 2 : « ...quand on peut dominer le code en français ? »
    p2 = ease_out_expo(clamp01((t - 1.44) / 0.70))
    if p2 > 0.004:
        sp2, wpre, wword = phrase_accroche_2()
        t_fr = CTX.get("t_francais", 2.6)
        imp = 0.0
        if t >= t_fr:
            u = clamp01((t - t_fr) / 0.9)
            imp = math.sin(math.pi * u) if u < 1.0 else 0.0
        e2 = 0.95 + 0.05 * p2 + 0.014 * imp
        y2 = 562 + 34 * (1 - p2)
        word_cx = 960 + ((wpre + wword / 2.0) - sp2.width / 2.0) * e2
        if t >= t_fr:
            lueur_fond(frame, word_cx, y2, 560, "#6FB4FF", 0.30 * max(0.35, imp))
        img2 = echelle_sprite(sp2, e2)
        poser(frame, img2, 960, y2, p2, "centre")
        if t >= t_fr:
            pu = ease_out_expo(clamp01((t - t_fr) / 0.65))
            if pu > 0.01:
                base = barre_tricolore_base()
                cible = wword * e2 * 0.96
                lb = max(8, int(cible * pu + 28))
                bar = redimensionner(base, lb, max(1, int(base.height * e2)))
                y_bar = y2 + (sp2.height * e2) / 2.0 + 14 * (1 - p2) + 2
                poser(frame, bar, word_cx, y_bar, 0.95 * p2, "centre")
    return frame


# ---------------------------------------------------------------------------
# SCÈNE 2 — Révélation du Produit (Frython™)
# ---------------------------------------------------------------------------
def _segments_pilules_scene2():
    return (
        (seg("Recodé en Rust ", "inter", 26, 600, BLANC), seg("🦀", "inter", 26, 600, BLANC)),
        (seg("Exécutable natif .fy", "inter", 26, 600, BLANC),),
        (seg("Sans Python requis", "inter", 26, 600, BLANC),),
        (seg("100% Français", "inter", 26, 600, BLANC),),
    )


@lru_cache(maxsize=2)
def pilules_scene2(fmt: str = "horizontal"):
    items = _segments_pilules_scene2()
    normales, accents, largeurs = [], [], []
    for segs in items:
        n, pad = sprite_pilule(segs, pad_x=26, pad_y=17, rayon=None, accent=False, pad=48)
        a, pad_a = sprite_pilule(segs, pad_x=26, pad_y=17, rayon=None, accent=True, lueur_or=0.85, pad=48)
        normales.append(n)
        accents.append(a)
        largeurs.append(n.width - 2 * pad)
    positions = []
    if fmt == "vertical":
        # 2 x 2 centré : [Rust | natif] puis [autonome | français]
        ecart = 26
        for indices, y in (((0, 1), 950.0), ((2, 3), 1058.0)):
            total = sum(largeurs[j] for j in indices) + ecart * (len(indices) - 1)
            cur = 540.0 - total / 2.0
            for j in indices:
                positions.append((cur + largeurs[j] / 2.0, y))
                cur += largeurs[j] + ecart
    else:
        ecart = 18
        total = sum(largeurs) + ecart * (len(largeurs) - 1)
        cur = 960.0 - total / 2.0
        for w in largeurs:
            positions.append((cur + w / 2.0, 503.0))
            cur += w + ecart
    return normales, accents, tuple(positions), tuple(largeurs)


@lru_cache(maxsize=1)
def titre_scene2():
    segs = (
        seg("🥐 ", "space", 98, 700, BLANC),
        seg("Frython", "space", 112, 700, ("grad", "#FFFFFF", "#FFE6CF"), esp=-1.5),
        seg("™", "inter", 38, 700, ORANGE_CLAIR, dy=-60),
        seg("  3.4", "space", 112, 700, ("grad", "#FFB25C", ORANGE), esp=-1.5),
    )
    return titre_3d(segs, profondeur=12.0, lueur_rayon=34.0, lueur_force=0.72)


MOTS_CLES_CODE = {"déf", "si", "sinon", "tantque", "pour", "retourner", "importer", "depuis", "classe", "vrai", "faux", "et", "ou", "non", "dans", "essayer", "sauf"}
FONCTIONS_CODE = {"afficher", "longueur"}


def _segments_code(texte: str):
    runs = []
    i = 0
    n = len(texte)
    attend_fonction = False
    while i < n:
        c = texte[i]
        if c.isspace():
            j = i
            while j < n and texte[j].isspace():
                j += 1
            runs.append((texte[i:j], BLANC))
            i = j
        elif c == "'":
            j = i + 1
            fin = None
            while j < n:
                if texte[j] == "'":
                    if j == n - 1 or texte[j + 1] in " ,);:]}\t":
                        fin = j
                        break
                j += 1
            if fin is None:
                tok = texte[i:]
                i = n
            else:
                tok = texte[i:fin + 1]
                i = fin + 1
            runs.append((tok, VERT_CODE))
            attend_fonction = False
        elif c.isalpha() or c == "_":
            j = i
            while j < n and (texte[j].isalnum() or texte[j] == "_"):
                j += 1
            mot = texte[i:j]
            i = j
            if mot in MOTS_CLES_CODE:
                col = ORANGE_CLAIR
                if mot in ("déf", "classe"):
                    attend_fonction = True
            elif mot in FONCTIONS_CODE:
                col = BLEU_CLAIR
                attend_fonction = False
            elif attend_fonction:
                col = BLEU_CLAIR
                attend_fonction = False
            else:
                col = BLANC
            runs.append((mot, col))
        elif c.isdigit():
            j = i
            while j < n and texte[j].isdigit():
                j += 1
            runs.append((texte[i:j], JAUNE_CODE))
            i = j
            attend_fonction = False
        else:
            runs.append((c, "#9A9AA2"))
            i += 1
    return tuple(seg(tok, "mono", 30, 500, col) for tok, col in runs if tok)


@lru_cache(maxsize=256)
def sprite_ligne_code(indice: int, prefixe: str) -> Image.Image:
    if prefixe == "":
        return Image.new("RGBA", (1, 43), (0, 0, 0, 0))
    return _composer_riche(_segments_code(prefixe), SS, rogner=False)


@lru_cache(maxsize=1)
def sprite_curseur() -> Image.Image:
    s = SS
    w, h = 14, 34
    Wc, Hc = w * s, h * s
    masque = Image.new("L", (Wc, Hc), 0)
    ImageDraw.Draw(masque).rounded_rectangle((0, 0, Wc - 1, Hc - 1), radius=3 * s, fill=255)
    grad = _degrade_image((ORANGE_CLAIR, ORANGE), Wc, Hc)
    grad.putalpha(masque)
    base = grad.resize((w, h), Image.Resampling.LANCZOS)
    canvas = Image.new("RGBA", (w + 12, h + 12), (0, 0, 0, 0))
    halo = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    halo.alpha_composite(base, (6, 6))
    halo = halo.filter(ImageFilter.GaussianBlur(4))
    halo.putalpha(halo.getchannel("A").point(lambda v: int(v * 0.8)))
    canvas.alpha_composite(halo)
    canvas.alpha_composite(base, (6, 6))
    return canvas


@lru_cache(maxsize=2)
def carte_code_entete(fmt: str = "horizontal"):
    largeur, hauteur, pad = (940 if fmt == "vertical" else 1000), 262, 56
    carte, pad = carte_verre(largeur, hauteur, 26, pad=pad, teinte="sombre", lueur_or=0.28,
                             fond_alpha=0.06, bord_alpha=0.15)
    carte = carte.copy()
    dr = ImageDraw.Draw(carte)
    # pastilles façon macOS
    for k, coul in enumerate(("#FF5F57", "#FEBC2E", "#28C840")):
        x = pad + 40 + k * 28
        y = pad + 32
        dr.ellipse((x - 7, y - 7, x + 7, y + 7), fill=hex_rgba(coul))
    # nom du fichier
    nom = sprite_riche((seg("salut.fy", "mono", 20, 500, "#B8B8BF"),))
    poser(carte, nom, pad + 150, pad + 32, 0.95, "gauche")
    # étiquette à droite
    etiq = sprite_riche((seg("FRYTHON 3.4 · .fy", "mono", 17, 600, ORANGE_CLAIR, esp=1.4),))
    poser(carte, etiq, pad + largeur - 38, pad + 32, 0.9, "droite")
    # ligne de séparation
    sep = Image.new("RGBA", (largeur, 1), (255, 255, 255, 22))
    carte.alpha_composite(sep, (pad, pad + 62))
    return carte, pad


def scene2(t: float) -> Image.Image:
    vertical = FORMAT == "vertical"
    frame = fond_base().copy()
    if vertical:
        lueur_fond(frame, 540, 400, 1300, ORANGE, 0.30)
        lueur_fond(frame, 160, 1420, 1100, BLEU, 0.14)
        lueur_fond(frame, 960, 200, 850, ROUGE, 0.07)
    else:
        lueur_fond(frame, 960, 300, 1500, ORANGE, 0.30)
        lueur_fond(frame, 180, 900, 1200, BLEU, 0.16)
        lueur_fond(frame, 1760, 180, 900, ROUGE, 0.07)
    champ_particules(frame, t, 1)

    if vertical:
        # icône 3D au-dessus du titre
        p_ic = ease_out_expo(clamp01((t - 0.10) / 0.80))
        if p_ic > 0.004:
            composer_icone_3d(frame, 540, 410, t, taille=232, phase=0.25, opacite=p_ic, lueur=0.72 * p_ic)
        p_ti = ease_out_expo(clamp01((t - 0.18) / 0.78))
        if p_ti > 0.004:
            op_ti = ease_out_expo(clamp01((t - 0.18) / 0.26))
            e_ti = 0.86 + 0.14 * p_ti
            poser_ancre(frame, titre_scene2(), 540, 680 + 22 * (1 - p_ti), op_ti, e_ti * 0.96, cache=True)
    else:
        # icône 3D
        p_ic = ease_out_expo(clamp01((t - 0.08) / 0.80))
        if p_ic > 0.004:
            composer_icone_3d(frame, 960, 168, t, taille=208, phase=0.25, opacite=p_ic, lueur=0.72 * p_ic)
        # titre 3D « 🥐 Frython™ 3.4 »
        p_ti = ease_out_expo(clamp01((t - 0.16) / 0.78))
        if p_ti > 0.004:
            op_ti = ease_out_expo(clamp01((t - 0.16) / 0.26))
            e_ti = 0.86 + 0.14 * p_ti
            poser_ancre(frame, titre_scene2(), 960, 352 + 22 * (1 - p_ti), op_ti, e_ti, cache=True)

    # pilules
    normales, accents, positions, largeurs = pilules_scene2(FORMAT)
    entrees = [0.55, 0.85, 1.15, 1.45]
    t_pulse = CTX.get("pills2_tw", [2.2, 2.6, 3.1, 3.9])
    for i in range(4):
        op_in = ease_out_expo(clamp01((t - entrees[i]) / 0.22))
        if op_in <= 0.004:
            continue
        p_in = ease_out_back(clamp01((t - entrees[i]) / 0.52))
        pulse = 0.0
        tw = t_pulse[i]
        if t >= tw:
            u = clamp01((t - tw) / 0.8)
            pulse = math.sin(math.pi * u) if u < 1.0 else 0.0
        sc = (0.68 + 0.32 * p_in) * (1.0 + 0.06 * pulse)
        px, py = positions[i]
        img = mettre_a_echelle(normales[i], round(sc, 3), Image.Resampling.BICUBIC)
        poser(frame, img, px, py, op_in, "centre")
        if pulse > 0.012:
            img_a = mettre_a_echelle(accents[i], round(sc, 3), Image.Resampling.BICUBIC)
            poser(frame, img_a, px, py, op_in * pulse, "centre")

    # carte de code avec machine à écrire
    p_ca = ease_out_expo(clamp01((t - 1.72) / 0.55))
    if p_ca > 0.004:
        op_ca = ease_out_expo(clamp01((t - 1.72) / 0.24))
        dy = 58 * (1 - p_ca)
        carte, pad = carte_code_entete(FORMAT)
        x0, y0 = (70, 1215) if vertical else (460, 622)
        poser(frame, carte, x0 - pad, y0 - pad + dy, op_ca, "hg")
        t_code = 2.12
        if t >= t_code:
            total = sum(len(l) for l in LIGNES_CODE)
            # frappe rapide puis ralentie en fin de ligne (ease_out_expo)
            if t < t_code + 1.85:
                n = int(ease_out_expo(clamp01((t - t_code) / 1.85)) * total)
            else:
                n = total
            n = max(0, min(total, n))
            cum = 0
            curseur_x, curseur_y = None, None
            for li, ligne in enumerate(LIGNES_CODE):
                reste = n - cum
                if reste <= 0:
                    break
                prefixe = ligne[:min(len(ligne), reste)]
                sp = sprite_ligne_code(li, prefixe)
                ly = y0 + 82 + li * 52
                poser(frame, sp, x0 + 42, ly, 1.0, "hg")
                if reste <= len(ligne):
                    curseur_x = x0 + 42 + sp.width + 2
                    curseur_y = ly + 3
                cum += len(ligne)
            if n > 0 and curseur_x is None:
                sp = sprite_ligne_code(len(LIGNES_CODE) - 1, LIGNES_CODE[-1])
                curseur_x = x0 + 42 + sp.width + 2
                curseur_y = y0 + 82 + (len(LIGNES_CODE) - 1) * 52 + 3
            if curseur_x is not None:
                clignote = 0.92 if (t * 2.2) % 1.0 < 0.56 else 0.18
                poser(frame, sprite_curseur(), curseur_x - 6, curseur_y - 6, clignote, "hg")
    return frame


# ---------------------------------------------------------------------------
# SCÈNE 3 — La Claque des Benchmarks (Race Chart)
# ---------------------------------------------------------------------------
@lru_cache(maxsize=16)
def labels_bench(i: int):
    b = BENCHMARKS[i]
    lab = sprite_riche((seg(b["label"], "inter", 25, 600, BLANC, esp=-0.2),))
    tim = sprite_riche((seg(f"{fmt_sec(b['fry'])} vs {fmt_sec(b['cpy'])}", "mono", 17, 500, GRIS),))
    return lab, tim


@lru_cache(maxsize=1)
def sprite_surligne_row():
    carte, pad = carte_verre(1720, 82, 22, pad=34, teinte="verre", accent=False, lueur_or=0.65,
                             fond_alpha=0.065, bord_alpha=0.20)
    return carte, pad


@lru_cache(maxsize=1)
def sprite_track_bench():
    return barre_arrondie(1000, 14, "#FFFFFF", "#FFFFFF", alpha=18)


def _largeur_barre(w: float) -> int:
    w = max(2.0, w)
    return max(2, int(round(w / 2.0)) * 2)


def _bench_rows_horizontales(frame: Image.Image, t: float, t47: float, t178: float, t_fib: float) -> None:
    track = sprite_track_bench()
    for i, b in enumerate(BENCHMARKS):
        yc = 252 + i * 92
        te = 0.20 + i * 0.05
        op_row = ease_out_expo(clamp01((t - te) / 0.28))
        if op_row <= 0.004:
            continue
        pe = ease_out_expo(clamp01((t - te) / 0.50))
        shift = 26 * (1 - pe)

        h_amt = 0.0
        if i == 6 and t >= t47:
            h_amt = ease_out_expo(clamp01((t - t47) / 0.40))
        if i == 7 and t >= t_fib:
            h_amt = ease_out_expo(clamp01((t - t_fib) / 0.36))

        if h_amt > 0.012:
            strip, pad_s = sprite_surligne_row()
            poser(frame, strip, 960 + shift, yc, op_row * min(1.0, h_amt), "centre")
            lueur_fond(frame, 548 + shift + 70, yc - 9, 520, ORANGE, 0.42 * h_amt * op_row)

        # pistes
        poser(frame, track, 548 + shift, yc - 16, op_row, "hg")
        poser(frame, track, 548 + shift, yc + 2, op_row, "hg")

        # course des barres (terminée avant l'annonce des 47× et 178×)
        t0 = 0.52 + i * 0.105
        ratio = b["fry"] / b["cpy"]
        if t >= t0:
            por = ease_out_expo(clamp01((t - t0) / 0.24))
            if por > 0.002:
                wbase = max(12.0, ratio * 1000.0)
                bo = barre_arrondie(_largeur_barre(wbase * por), 14, "#FFB25C", ORANGE)
                poser(frame, bo, 548 + shift, yc - 16, op_row, "hg")
            pgr = ease_in_out_cubic(clamp01((t - t0 - 0.05) / 0.78))
            if pgr > 0.002:
                bg_ = barre_arrondie(_largeur_barre(1000.0 * pgr), 14, "#62626A", CPYTHON)
                poser(frame, bg_, 548 + shift, yc + 2, op_row, "hg")

        # libellés + temps
        lab, tim = labels_bench(i)
        poser(frame, lab, 500 + shift, yc - 11, op_row, "droite")
        poser(frame, tim, 500 + shift, yc + 17, op_row * 0.95, "droite")

        # badge de vitesse
        t_pop = t0 + 0.38
        if t >= t_pop:
            pp = ease_out_back(clamp01((t - t_pop) / 0.42))
            op_b = ease_out_expo(clamp01((t - t_pop) / 0.16))
            sc = 0.55 + 0.45 * pp
            bn = sprite_badge_vitesse(i, False)
            if i in (6, 7):
                poser(frame, mettre_a_echelle(bn, round(sc, 3)), 1708 + shift, yc, op_b * (1 - h_amt), "centre")
                if h_amt > 0.012:
                    ba = sprite_badge_vitesse(i, True)
                    poser(frame, mettre_a_echelle(ba, round(sc * (1 + 0.03 * h_amt), 3)), 1708 + shift, yc,
                          op_b * h_amt, "centre")
            else:
                poser(frame, mettre_a_echelle(bn, round(sc, 3)), 1708 + shift, yc, op_b, "centre")


def _bench_rows_verticales(frame: Image.Image, t: float, t47: float, t178: float, t_fib: float) -> None:
    track = sprite_track_bench_vertical()
    x0, largeur = 84, 912
    for i, b in enumerate(BENCHMARKS):
        yc = 350 + i * 168
        te = 0.20 + i * 0.11
        op_row = ease_out_expo(clamp01((t - te) / 0.28))
        if op_row <= 0.004:
            continue
        pe = ease_out_expo(clamp01((t - te) / 0.50))
        shift = 26 * (1 - pe)

        h_amt = 0.0
        if i == 6 and t >= t47:
            h_amt = ease_out_expo(clamp01((t - t47) / 0.40))
        if i == 7 and t >= t_fib:
            h_amt = ease_out_expo(clamp01((t - t_fib) / 0.36))

        if h_amt > 0.012:
            strip, pad_s = sprite_surligne_row_vertical()
            poser(frame, strip, 540 + shift, yc + 4, op_row * min(1.0, h_amt), "centre")
            lueur_fond(frame, x0 + shift + 70, yc + 4, 600, ORANGE, 0.42 * h_amt * op_row)

        # pistes
        poser(frame, track, x0 + shift, yc - 8, op_row, "hg")
        poser(frame, track, x0 + shift, yc + 16, op_row, "hg")

        # course des barres
        t0 = 0.52 + i * 0.11
        ratio = b["fry"] / b["cpy"]
        if t >= t0:
            por = ease_out_expo(clamp01((t - t0) / 0.24))
            if por > 0.002:
                wbase = max(12.0, ratio * largeur)
                bo = barre_arrondie(_largeur_barre(wbase * por), 14, "#FFB25C", ORANGE)
                poser(frame, bo, x0 + shift, yc - 8, op_row, "hg")
            pgr = ease_in_out_cubic(clamp01((t - t0 - 0.05) / 0.78))
            if pgr > 0.002:
                bg_ = barre_arrondie(_largeur_barre(largeur * pgr), 14, "#62626A", CPYTHON)
                poser(frame, bg_, x0 + shift, yc + 16, op_row, "hg")

        # libellé, temps (à gauche) et badge de vitesse (à droite)
        lab, tim = labels_bench_vertical(i)
        poser(frame, lab, x0 + shift, yc - 62, op_row, "gauche")
        poser(frame, tim, x0 + shift, yc - 34, op_row * 0.95, "gauche")

        t_pop = t0 + 0.40
        if t >= t_pop:
            pp = ease_out_back(clamp01((t - t_pop) / 0.42))
            op_b = ease_out_expo(clamp01((t - t_pop) / 0.16))
            sc = 0.55 + 0.45 * pp
            bn = sprite_badge_vitesse(i, False)
            if i in (6, 7):
                poser(frame, mettre_a_echelle(bn, round(sc, 3)), 996 + shift, yc - 54, op_b * (1 - h_amt), "droite")
                if h_amt > 0.012:
                    ba = sprite_badge_vitesse(i, True)
                    poser(frame, mettre_a_echelle(ba, round(sc * (1 + 0.03 * h_amt), 3)), 996 + shift, yc - 54,
                          op_b * h_amt, "droite")
            else:
                poser(frame, mettre_a_echelle(bn, round(sc, 3)), 996 + shift, yc - 54, op_b, "droite")


def scene3(t: float) -> Image.Image:
    vertical = FORMAT == "vertical"
    frame = fond_base().copy()
    if vertical:
        lueur_fond(frame, 700, 1500, 1400, ORANGE, 0.20)
        lueur_fond(frame, 160, 380, 1100, BLEU, 0.16)
        lueur_fond(frame, 960, 200, 850, ROUGE, 0.06)
    else:
        lueur_fond(frame, 1520, 840, 1500, ORANGE, 0.20)
        lueur_fond(frame, 220, 220, 1250, BLEU, 0.16)
        lueur_fond(frame, 1700, 140, 900, ROUGE, 0.06)
    champ_particules(frame, t, 2)

    t47 = CTX.get("t47_local", 2.94)
    t178 = CTX.get("t178_local", 4.50)
    t_fib = CTX.get("t_fib_local", t178)

    # en-tête
    p_h = ease_out_expo(clamp01((t - 0.06) / 0.55))
    if p_h > 0.004:
        op_h = ease_out_expo(clamp01((t - 0.06) / 0.25))
        if vertical:
            poser(frame, echelle_sprite(sprite_header_bench(), 0.94), 540, 160 + 18 * (1 - p_h), op_h, "centre")
        else:
            poser(frame, sprite_header_bench(), 960, 92 + 18 * (1 - p_h), op_h, "centre")
    p_l = ease_out_expo(clamp01((t - 0.20) / 0.6))
    if p_l > 0.004:
        lx, ly = (540, 226) if vertical else (960, 154)
        poser(frame, sprite_legende_bench(), lx, ly + 10 * (1 - p_l), 0.92 * ease_out_expo(clamp01((t - 0.20) / 0.3)), "centre")

    # note de bas de page
    p_n = ease_out_expo(clamp01((t - 0.40) / 0.6))
    if p_n > 0.004:
        ny = 1700 if vertical else 1018
        poser(frame, sprite_note_bench(), W / 2.0, ny, 0.8 * ease_out_expo(clamp01((t - 0.40) / 0.3)), "centre")

    if vertical:
        _bench_rows_verticales(frame, t, t47, t178, t_fib)
    else:
        _bench_rows_horizontales(frame, t, t47, t178, t_fib)

    # climax : 178× PLUS RAPIDE (repère 14,5 s)
    if t >= t178:
        cx, cy = (540.0, 960.0) if vertical else (960.0, 545.0)
        dt = t - t178
        kdim = ease_out_expo(clamp01(dt / 0.34))
        frame = Image.blend(frame, noir_opaque(), 0.70 * kdim)
        fl = 1.0 - ease_out_expo(clamp01(dt / 0.8))
        if fl > 0.01:
            poser(frame, sprite_eclat_or(), cx, cy, 0.78 * fl, "centre")
        for j in range(3):
            u = clamp01((dt - j * 0.09) / 0.95)
            if 0.0 < u < 1.0:
                if vertical:
                    r = 150.0 + 700.0 * ease_out_expo(u)
                else:
                    r = 180.0 + 860.0 * ease_out_expo(u)
                op_r = ((1.0 - u) ** 1.7) * 0.9
                ring = redimensionner(anneau_or_base(), int(2 * r), int(2 * r))
                poser(frame, ring, cx, cy, op_r, "centre")
        p = ease_out_expo(clamp01(dt / 0.55))
        op = ease_out_expo(clamp01(dt / 0.16))
        sc = 0.52 + 0.48 * p
        yc = cy + 4 * math.sin(dt * 1.25)
        if vertical:
            poser_ancre(frame, sprite_appel_178_vertical(), cx, yc, opacite=op, echelle=sc, cache=False)
        else:
            poser_ancre(frame, sprite_appel_178(), cx, yc, opacite=op, echelle=sc, cache=False)
    return frame


# ---------------------------------------------------------------------------
# SCÈNE 4 — L'Écosystème Complet
# ---------------------------------------------------------------------------
TAGS4_SEGS = (
    (seg("si", "mono", 40, 600, ORANGE_CLAIR), seg(" / ", "mono", 40, 500, GRIS),
     seg("sinon", "mono", 40, 600, ORANGE_CLAIR), seg(" / ", "mono", 40, 500, GRIS),
     seg("tantque", "mono", 40, 600, ORANGE_CLAIR)),
    (seg("afficher", "mono", 40, 600, BLEU_CLAIR), seg(" / ", "mono", 40, 500, GRIS),
     seg("longueur", "mono", 40, 600, BLEU_CLAIR)),
    (seg("mathématiques", "mono", 38, 600, BLANC), seg(" / ", "mono", 38, 500, GRIS),
     seg("regex", "mono", 38, 600, BLEU_CLAIR)),
    (seg("parallélisme", "mono", 38, 600, BLANC), seg(" / ", "mono", 38, 500, GRIS),
     seg("image", "mono", 38, 600, BLEU_CLAIR)),
    (seg("ErreurValeur", "mono", 40, 600, ROUGE_CLAIR), seg(" / ", "mono", 40, 500, GRIS),
     seg("ErreurType", "mono", 40, 600, ROUGE_CLAIR)),
)

TAGS4_POS = (
    (500, 272, 0.80, 0.0, 0.16),
    (1400, 248, 0.90, 1.4, 0.30),
    (430, 468, 1.05, 2.3, 0.44),
    (1500, 492, 0.95, 3.2, 0.58),
    (960, 610, 1.15, 4.1, 0.72),
)

TAGS4_POS_VERTICAL = (
    (350, 330, 0.80, 0.0, 0.16),
    (735, 470, 0.90, 1.4, 0.30),
    (355, 690, 1.05, 2.3, 0.44),
    (735, 840, 0.95, 3.2, 0.58),
    (540, 1050, 1.15, 4.1, 0.72),
)


@lru_cache(maxsize=1)
def tags_scene4():
    out = []
    for segs in TAGS4_SEGS:
        n, pad = sprite_pilule(segs, pad_x=30, pad_y=19, rayon=28, accent=False, pad=46)
        a, pad_a = sprite_pilule(segs, pad_x=30, pad_y=19, rayon=28, accent=True, lueur_or=0.85, pad=46)
        out.append((n, a, pad))
    return tuple(out)


@lru_cache(maxsize=1)
def banniere_citation():
    return carte_verre(1740, 122, 61, pad=56, teinte="verre", accent=False, lueur_or=0.22,
                       fond_alpha=0.055, bord_alpha=0.13)


@lru_cache(maxsize=1)
def banniere_citation_vertical():
    return carte_verre(980, 280, 44, pad=56, teinte="verre", accent=False, lueur_or=0.22,
                       fond_alpha=0.055, bord_alpha=0.13)


@lru_cache(maxsize=1)
def sprite_citation():
    for taille in (46, 44, 42, 40):
        segs = (
            seg("« ", "inter", taille, 600, ORANGE_CLAIR),
            seg("Les Français ne sont pas oubliés dans le code : ", "inter", taille, 600, BLANC, italique=True),
            seg("ils arrivent.", "inter", taille, 700, ("grad", "#7CC4FF", "#FFFFFF", ROUGE_CLAIR), italique=True),
            seg(" »", "inter", taille, 600, ORANGE_CLAIR),
        )
        sp = sprite_riche(segs)
        if sp.width <= 1700:
            return sp
    return sp


@lru_cache(maxsize=1)
def sprite_citation_vertical():
    """Citation sur 3 lignes centrées pour le format vertical."""
    l1 = sprite_riche((
        seg("« ", "inter", 42, 600, ORANGE_CLAIR),
        seg("Les Français ne sont pas", "inter", 42, 600, BLANC, italique=True),
    ))
    l2 = sprite_riche((seg("oubliés dans le code :", "inter", 42, 600, BLANC, italique=True),))
    l3 = sprite_riche((
        seg("ils arrivent.", "inter", 42, 700, ("grad", "#7CC4FF", "#FFFFFF", ROUGE_CLAIR), italique=True),
        seg(" »", "inter", 42, 600, ORANGE_CLAIR),
    ))
    lignes = (l1, l2, l3)
    ecart = 14
    largeur = max(im.width for im in lignes)
    hauteur = sum(im.height for im in lignes) + ecart * (len(lignes) - 1)
    canvas = Image.new("RGBA", (largeur, hauteur), (0, 0, 0, 0))
    y = 0.0
    for im in lignes:
        poser(canvas, im, (largeur - im.width) / 2.0, y, 1.0, "hg")
        y += im.height + ecart
    return canvas


def scene4(t: float) -> Image.Image:
    vertical = FORMAT == "vertical"
    frame = fond_base().copy()
    if vertical:
        lueur_fond(frame, 180, 380, 1150, BLEU, 0.20)
        lueur_fond(frame, 820, 1500, 1350, ORANGE, 0.22)
        lueur_fond(frame, 960, 180, 850, ROUGE, 0.07)
    else:
        lueur_fond(frame, 380, 280, 1300, BLEU, 0.20)
        lueur_fond(frame, 1560, 820, 1400, ORANGE, 0.22)
        lueur_fond(frame, 1760, 160, 900, ROUGE, 0.07)
    champ_particules(frame, t, 3)

    p_e = ease_out_expo(clamp01((t - 0.06) / 0.55))
    if p_e > 0.004:
        ex, ey = (540, 170) if vertical else (960, 92)
        poser(frame, sprite_eyebrow_eco(), ex, ey + 10 * (1 - p_e), 0.9 * ease_out_expo(clamp01((t - 0.06) / 0.25)), "centre")

    tags = tags_scene4()
    positions = TAGS4_POS_VERTICAL if vertical else TAGS4_POS
    t_tw = CTX.get("tags4_tw", [[0.6], [0.6], [1.6], [1.6], [0.9]])
    for i, (tx, ty, depth, phase, entree) in enumerate(positions):
        op_in = ease_out_expo(clamp01((t - entree) / 0.25))
        if op_in <= 0.004:
            continue
        p_in = ease_out_back(clamp01((t - entree) / 0.52))
        n, a, pad = tags[i]
        pulse = 0.0
        for tw in t_tw[i]:
            if t >= tw:
                u = clamp01((t - tw) / 0.8)
                if u < 1.0:
                    pulse = max(pulse, math.sin(math.pi * u))
        dx = depth * (22.0 * math.sin(0.42 * t + phase) + 7.0 * math.sin(0.9 * t + phase * 1.7))
        dy = depth * (15.0 * math.cos(0.36 * t + phase * 1.3) - 8.0)
        rot = 0.8 * depth * math.sin(0.5 * t + phase)
        sc = (0.62 + 0.38 * p_in) * (1.0 + 0.014 * depth * math.sin(0.9 * t + phase)) * (1.0 + 0.045 * pulse)
        fond_op = 0.88 + 0.12 * min(1.0, depth / 1.15)

        img = echelle_sprite(n, sc)
        if abs(rot) > 0.12:
            img = img.rotate(rot, resample=Image.Resampling.BILINEAR, expand=True)
        poser(frame, img, tx + dx, ty + dy, op_in * fond_op, "centre")
        if pulse > 0.012:
            img_a = echelle_sprite(a, sc)
            if abs(rot) > 0.12:
                img_a = img_a.rotate(rot, resample=Image.Resampling.BILINEAR, expand=True)
            poser(frame, img_a, tx + dx, ty + dy, op_in * pulse, "centre")
            lueur_fond(frame, tx + dx, ty + dy, 680, ORANGE, 0.22 * pulse * op_in)

    # citation
    t_q = CTX.get("t_quote_local", 2.63)
    if t >= t_q:
        dt = t - t_q
        pa = ease_out_expo(clamp01(dt / 0.28))
        pq = ease_out_expo(clamp01(dt / 0.70))
        if vertical:
            y_q = 1440.0
            bann, padb = banniere_citation_vertical()
            poser(frame, bann, 540, y_q, pa, "centre")
            lueur_fond(frame, 540, y_q, 1300, ORANGE, 0.24 * pa)
            qs = sprite_citation_vertical()
            cw = max(2, int(qs.width * pq))
            qc = qs.crop((0, 0, cw, qs.height))
            poser(frame, qc, 540 - qs.width / 2.0, y_q - qs.height / 2.0 + 16 * (1 - pq), pa, "hg")
            pu = ease_out_expo(clamp01((dt - 0.20) / 0.65))
            if pu > 0.01:
                base = barre_tricolore_base()
                bar = redimensionner(base, max(6, int(base.width * pu)), base.height)
                poser(frame, bar, 540, y_q + 158, 0.95 * pa, "centre")
        else:
            bann, padb = banniere_citation()
            poser(frame, bann, 960, 848, pa, "centre")
            lueur_fond(frame, 960, 848, 1500, ORANGE, 0.24 * pa)
            qs = sprite_citation()
            cw = max(2, int(qs.width * pq))
            qc = qs.crop((0, 0, cw, qs.height))
            poser(frame, qc, 960 - qs.width / 2.0, 844 + 16 * (1 - pq) - qs.height / 2.0, pa, "hg")
            pu = ease_out_expo(clamp01((dt - 0.25) / 0.7))
            if pu > 0.01:
                base = barre_tricolore_base()
                bar = redimensionner(base, max(6, int(base.width * pu)), base.height)
                poser(frame, bar, 960, 918, 0.95 * pa, "centre")
    return frame


# ---------------------------------------------------------------------------
# SCÈNE 5 — Outro & GitHub Call-to-Action
# ---------------------------------------------------------------------------
@lru_cache(maxsize=1)
def titre_outro():
    segs = (
        seg("Frython", "space", 104, 700, ("grad", "#FFFFFF", "#FFE3C7"), esp=-1.5),
        seg("™", "inter", 36, 700, ORANGE_CLAIR, dy=-52),
    )
    return titre_3d(segs, profondeur=12.0, lueur_rayon=30.0, lueur_force=0.76)


@lru_cache(maxsize=1)
def anneau_cta_base():
    return anneau_ellipse(512, 512, 5, ORANGE_CLAIR, 255)


def scene5(t: float) -> Image.Image:
    vertical = FORMAT == "vertical"
    frame = fond_base().copy()
    if vertical:
        lueur_fond(frame, 540, 700, 1400, ORANGE, 0.28)
        lueur_fond(frame, 120, 1550, 1100, BLEU, 0.16)
        lueur_fond(frame, 960, 1650, 900, ROUGE, 0.09)
    else:
        lueur_fond(frame, 960, 430, 1500, ORANGE, 0.28)
        lueur_fond(frame, 240, 840, 1250, BLEU, 0.18)
        lueur_fond(frame, 1720, 860, 1000, ROUGE, 0.09)
    champ_particules(frame, t, 4)

    p_e = ease_out_expo(clamp01((t - 0.06) / 0.55))
    if p_e > 0.004:
        ex, ey = (540, 170) if vertical else (960, 88)
        poser(frame, sprite_eyebrow_outro(), ex, ey + 10 * (1 - p_e), 0.9 * ease_out_expo(clamp01((t - 0.06) / 0.25)), "centre")

    p_ic = ease_out_expo(clamp01((t - 0.08) / 0.85))
    if p_ic > 0.004:
        if vertical:
            composer_icone_3d(frame, 540, 545, t, taille=268, phase=0.95, opacite=p_ic, lueur=0.74 * p_ic)
        else:
            composer_icone_3d(frame, 960, 232, t, taille=220, phase=0.95, opacite=p_ic, lueur=0.74 * p_ic)

    p_t = ease_out_expo(clamp01((t - 0.16) / 0.85))
    if p_t > 0.004:
        op_t = ease_out_expo(clamp01((t - 0.16) / 0.3))
        if vertical:
            poser_ancre(frame, titre_outro(), 540, 895 + 22 * (1 - p_t), op_t, 0.86 + 0.14 * p_t, cache=True)
        else:
            poser_ancre(frame, titre_outro(), 960, 420 + 22 * (1 - p_t), op_t, 0.86 + 0.14 * p_t, cache=True)

    # carte GitHub
    p_c = ease_out_expo(clamp01((t - 0.62) / 0.70))
    if p_c > 0.004:
        op_c = ease_out_expo(clamp01((t - 0.62) / 0.22))
        e_c = 0.94 + 0.06 * p_c
        t_gh = CTX.get("t_github_local", 1.09)
        if vertical:
            ycard = 1300 + 46 * (1 - p_c) + 4 * math.sin(t * 1.15 + 0.4)
            lueur_fond(frame, 540, ycard, 1300, ORANGE, 0.16, opacite=min(1.0, p_c * 1.5))
            carte, pad_c, dx_bouton, dx_pulse = sprite_carte_github_vertical()
            img_c = echelle_sprite(carte, e_c)
            poser(frame, img_c, 540, ycard, op_c, "centre")
            # pulsation quand la voix dit « GitHub »
            if t >= t_gh:
                u = clamp01((t - t_gh) / 0.9)
                pulse = math.sin(math.pi * u) if u < 1.0 else 0.0
                if pulse > 0.012:
                    poser(frame, pastille_lueur(ORANGE, 640, 0.50), 540 + dx_pulse, ycard, op_c * pulse * 0.9, "centre")
            # anneau qui pulse autour du bouton flèche
            if t > 1.25:
                u = ((t - 1.25) % 1.8) / 1.8
                r = 44.0 + 32.0 * ease_out_expo(u)
                ring = redimensionner(anneau_cta_base(), int(2 * r), int(2 * r))
                poser(frame, ring, 540 + dx_bouton * e_c, ycard, (1.0 - ease_in_out_cubic(u)) * 0.55 * op_c, "centre")
        else:
            ycard = 660 + 46 * (1 - p_c) + 4 * math.sin(t * 1.15 + 0.4)
            lueur_fond(frame, 960, ycard, 1500, ORANGE, 0.16, opacite=min(1.0, p_c * 1.5))
            carte, pad_c = sprite_carte_github()
            img_c = echelle_sprite(carte, e_c)
            poser(frame, img_c, 960, ycard, op_c, "centre")
            # pulsation quand la voix dit « GitHub »
            if t >= t_gh:
                u = clamp01((t - t_gh) / 0.9)
                pulse = math.sin(math.pi * u) if u < 1.0 else 0.0
                if pulse > 0.012:
                    poser(frame, pastille_lueur(ORANGE, 416, 0.55), 506, ycard, op_c * pulse * 0.9, "centre")
            # anneau qui pulse autour du bouton flèche
            if t > 1.25:
                u = ((t - 1.25) % 1.8) / 1.8
                r = 44.0 + 32.0 * ease_out_expo(u)
                ring = redimensionner(anneau_cta_base(), int(2 * r), int(2 * r))
                poser(frame, ring, 1446, ycard, (1.0 - ease_in_out_cubic(u)) * 0.55 * op_c, "centre")

    # légende finale
    p_f = ease_out_expo(clamp01((t - 2.30) / 0.65))
    if p_f > 0.004:
        op_f = ease_out_expo(clamp01((t - 2.30) / 0.24))
        fy = 1595 if vertical else 910
        poser(frame, sprite_pied_outro(), W / 2.0, fy + 16 * (1 - p_f), op_f, "centre")
    return frame


SCENES = (scene1, scene2, scene3, scene4, scene5)
# ---------------------------------------------------------------------------
# Transitions entre scènes
# ---------------------------------------------------------------------------
def _calque_transforme(img: Image.Image, dx: float = 0.0, dy: float = 0.0, echelle: float = 1.0,
                       opacite: float = 1.0, flou: float = 0.0):
    if opacite <= 0.004:
        return None
    im = img
    if flou > 0.25:
        im = im.filter(ImageFilter.GaussianBlur(flou))
    if abs(echelle - 1.0) > 0.001:
        im = echelle_sprite(im, echelle, Image.Resampling.LANCZOS)
    if opacite < 0.996:
        im = avec_opacite(im, opacite)
    calque = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    poser(calque, im, (W - im.width) / 2.0 + dx, (H - im.height) / 2.0 + dy, 1.0, "hg")
    return calque


def _transition(k: int, A: Image.Image, B: Image.Image, u: float) -> Image.Image:
    u = clamp01(u)
    if k == 0:  # scène 1 -> 2 : push vertical + flou, zoom through lens
        e = ease_in_out_cubic(u)
        e2 = ease_out_expo(clamp01(u * 1.35))
        sortant = _calque_transforme(A, dy=-150 * e, echelle=1.0 - 0.03 * e, opacite=(1.0 - e) ** 1.35, flou=7.5 * e)
        entrant = _calque_transforme(B, dy=90 * (1 - e2), echelle=1.08 - 0.08 * e2, opacite=ease_out_expo(clamp01(u / 0.55)))
    elif k == 1:  # scène 2 -> 3 : slide gauche expo
        e = ease_out_expo(u)
        sortant = _calque_transforme(A, dx=-280 * e, echelle=1.0 - 0.02 * e, opacite=1.0 - 0.28 * e)
        entrant = _calque_transforme(B, dx=300 * (1 - ease_out_expo(clamp01(u * 1.15))), opacite=1.0)
    elif k == 2:  # scène 3 -> 4 : zoom out + fondu (sortant effacé tôt pour éviter le chevauchement)
        e = ease_in_out_cubic(u)
        eb = ease_out_expo(u)
        sortant = _calque_transforme(A, echelle=1.0 - 0.10 * e, opacite=max(0.0, 1.0 - 1.45 * e) ** 1.5)
        entrant = _calque_transforme(B, echelle=1.07 - 0.07 * eb, opacite=ease_out_expo(clamp01(u / 0.48)))
    else:  # scène 4 -> 5 : cross dissolve avec éclat orange
        e = ease_in_out_cubic(u)
        calque = Image.blend(A, B, e)
        halo = math.sin(math.pi * u)
        if halo > 0.01:
            poser(calque, pastille_lueur(ORANGE, 1600, quantif(0.42 * halo)), W / 2.0, H / 2.0, 1.0, "centre")
        return calque
    out_img = Image.new("RGBA", (W, H), (5, 5, 7, 255))
    if sortant is not None:
        out_img.alpha_composite(sortant)
    if entrant is not None:
        out_img.alpha_composite(entrant)
    return out_img


def configurer_format(fmt: str) -> None:
    """Bascule le format de rendu (horizontal 1920x1080 / vertical 1080x1920) et vide les caches dépendants."""
    global W, H, FORMAT, NOIR_RGBA, _PARTICULES
    if fmt not in FORMATS:
        raise ValueError(f"Format inconnu : {fmt}")
    W, H = FORMATS[fmt]
    FORMAT = fmt
    NOIR_RGBA = None
    _PARTICULES = None
    _CACHE_ECHELLE.clear()
    for obj in list(globals().values()):
        if hasattr(obj, "cache_clear"):
            try:
                obj.cache_clear()
            except Exception:
                pass


def rendre_frame(t: float, fps: int = 60, avec_grain: bool = True) -> Image.Image:
    total = CTX["total"]
    debuts = CTX["debuts"]
    t = min(max(float(t), 0.0), total - 1e-6)
    img = None
    for k in range(4):
        b = debuts[k + 1]
        if b <= t < b + DUREE_TRANS:
            A = SCENES[k](t - debuts[k])
            B = SCENES[k + 1](t - debuts[k + 1])
            img = _transition(k, A, B, (t - b) / DUREE_TRANS)
            break
    if img is None:
        idx = 0
        for i in range(5):
            if t >= debuts[i]:
                idx = i
        img = SCENES[idx](t - debuts[idx])

    # ouverture : léger zoom arrière + fondu depuis le noir
    if t < 1.25:
        z = 1.045 - 0.045 * ease_out_expo(clamp01(t / 1.25))
        if abs(z - 1.0) > 0.0005:
            calque = Image.new("RGBA", (W, H), (0, 0, 0, 255))
            im = echelle_sprite(img, z)
            poser(calque, im, (W - im.width) / 2.0, (H - im.height) / 2.0, 1.0, "hg")
            img = calque
        fo = ease_out_expo(clamp01(t / 0.65))
        if fo < 0.996:
            img = Image.blend(noir_opaque(), img, fo)

    # grain cinématographique ~2 %
    if avec_grain:
        idx_frame = int(round(t * fps))
        # grain ~2 % : 4 trames de bruit, renouvelées 7,5 fois/s (grain fin, bitrate maîtrisé)
        img.alpha_composite(graines()[(idx_frame // 8) % 4])

    # fondu final au noir
    fin = total - 0.78
    if t > fin:
        f = 1.0 - ease_in_out_cubic(clamp01((t - fin) / 0.78))
        img = Image.blend(noir_opaque(), img, f)

    return img.convert("RGB")


# ---------------------------------------------------------------------------
# Edge-TTS : génération asynchrone des 5 voix off + mesure exacte des durées
# ---------------------------------------------------------------------------
async def _tts_async(texte: str, rate: str, chemin_mp3: Path):
    import edge_tts
    comm = edge_tts.Communicate(
        texte, VOIX_CFG["voice_name"],
        rate=rate, pitch=VOIX_CFG["pitch"], volume=VOIX_CFG["volume"],
        boundary="WordBoundary",
    )
    frontieres = []
    with open(chemin_mp3, "wb") as f:
        async for ev in comm.stream():
            if ev["type"] == "audio":
                f.write(ev["data"])
            elif ev["type"] == "WordBoundary":
                frontieres.append({
                    "offset": round(ev["offset"] / 1e7, 4),
                    "duration": round(ev["duration"] / 1e7, 4),
                    "text": ev["text"],
                })
    return frontieres


def generer_voix(texte: str, rate: str, chemin_mp3: Path):
    derniere = None
    for essai in range(3):
        try:
            return asyncio.run(_tts_async(texte, rate, chemin_mp3))
        except Exception as exc:  # réseau, service indisponible…
            derniere = exc
            print(f"  Edge-TTS : nouvel essai {essai + 1}/3 ({exc})", flush=True)
            time.sleep(2 + 2 * essai)
    raise RuntimeError(f"Edge-TTS a échoué : {derniere}")


def decoder_vers_wav(source: Path, cible: Path, filtre: str | None = None) -> None:
    cmd = ["ffmpeg", "-y", "-v", "error", "-i", str(source)]
    if filtre:
        cmd += ["-af", filtre]
    cmd += ["-ar", str(SR), "-ac", "2", "-c:a", "pcm_s16le", str(cible)]
    subprocess.run(cmd, check=True)


def lire_wav(chemin: Path):
    sr, data = wavfile.read(str(chemin))
    if data.dtype == np.int16:
        arr = data.astype(np.float32) / 32768.0
    elif data.dtype == np.int32:
        arr = data.astype(np.float32) / 2147483648.0
    else:
        arr = data.astype(np.float32)
    if arr.ndim == 1:
        arr = np.stack([arr, arr], axis=1)
    return sr, arr


def ecrire_wav(chemin: Path, arr: np.ndarray, sr: int = SR) -> None:
    data = np.clip(arr, -1.0, 1.0)
    wavfile.write(str(chemin), sr, (data * 32767.0).astype(np.int16))


def preparer(regenerer_voix: bool = False) -> dict:
    """Génère (ou réutilise) les voix, mesure leur durée exacte et cale tout le minutage."""
    BUILD.mkdir(parents=True, exist_ok=True)
    vdir = BUILD / "voix"
    vdir.mkdir(exist_ok=True)
    frontieres = []
    durees_voix = []
    wavs_voix = []
    print("== Voix off Edge-TTS ==", flush=True)
    for i, item in enumerate(SCENES_VOIX):
        # le nom des fichiers inclut le texte + la config voix + le filtre : toute modification invalide le cache
        cfg = {**VOIX_CFG, "rate": item["rate"], "filtre": FILTRE_VOIX}
        empreinte = hashlib.sha1(
            (item["texte"] + "|" + json.dumps(cfg, sort_keys=True)).encode("utf-8")
        ).hexdigest()[:10]
        base = f"scene{i + 1}_{empreinte}"
        mp3 = vdir / f"{base}.mp3"
        js = vdir / f"{base}.json"
        wav = vdir / f"{base}.wav"
        wavs_voix.append(wav)
        if regenerer_voix or not (mp3.exists() and js.exists()):
            print(f"  synthèse scène {i + 1} ({VOIX_CFG['voice_name']}, {item['rate']})…", flush=True)
            fr = generer_voix(item["texte"], item["rate"], mp3)
            js.write_text(json.dumps(fr, ensure_ascii=False, indent=1), encoding="utf-8")
        else:
            fr = json.loads(js.read_text(encoding="utf-8"))
        if regenerer_voix or not wav.exists() or wav.stat().st_mtime < mp3.stat().st_mtime:
            decoder_vers_wav(mp3, wav, filtre=FILTRE_VOIX)
        sr, arr = lire_wav(wav)
        duree = len(arr) / float(sr)
        frontieres.append(fr)
        durees_voix.append(duree)
        print(f"  scène {i + 1} : {duree:.2f} s (débit {item['rate']}) — {item['texte']}", flush=True)

    # Minutage strict de la spec : aucune scène ne s'allonge, chaque voix doit tenir dans son créneau.
    durees = list(DURES)
    debuts = list(DEBUTS)
    total = float(TOTAL)
    if abs(sum(durees) - total) > 1e-6:
        raise RuntimeError(f"Minutage incohérent : somme des scènes = {sum(durees)} s au lieu de {total} s")
    for i, item in enumerate(SCENES_VOIX):
        creneau = durees[i] - LEADS[i] - QUEUES[i]
        if durees_voix[i] > creneau + TOLERANCE_VOIX:
            raise RuntimeError(
                f"Voix scène {i + 1} trop longue : {durees_voix[i]:.2f} s pour un créneau de {creneau:.2f} s "
                f"(débit {item['rate']}). Raccourcir le texte ou augmenter le débit."
            )

    CTX.clear()
    CTX.update({
        "frontieres": frontieres,
        "durees_voix": durees_voix,
        "leads": LEADS,
        "queues": QUEUES,
        "durees": durees,
        "debuts": debuts,
        "total": total,
        "dossier_voix": vdir,
        "wav_voix": wavs_voix,
    })

    # synchronisation fine sur les mots prononcés
    CTX["t_francais"] = temps_mot(0, ["français", "francais"], 2.6)
    CTX["pills2_tw"] = [
        temps_mot(1, ["rust"], 2.2),
        temps_mot(1, ["exécutable", "executable", "natif"], 2.6),
        temps_mot(1, ["autonome"], 3.1),
        temps_mot(1, ["français", "francais"], 3.9),
    ]
    t47 = temps_mot(2, ["47"], 2.94)
    t178 = temps_mot(2, ["178"], 4.50)
    t_fib = temps_mot(2, ["fibonacci"], t178)
    CTX["t47_local"] = t47
    CTX["t178_local"] = t178
    CTX["t_fib_local"] = min(t_fib, t178)

    tmots = temps_mot(3, ["mots-clés", "mots-cles", "mots"], 0.57)
    ter = temps_mot(3, ["erreurs"], 0.89)
    ttr = temps_mot(3, ["traduit"], 1.63)
    CTX["tags4_tw"] = [[tmots], [tmots], [ttr], [ttr], [ter]]
    t_quote = 2.63
    for j, b in enumerate(frontieres[3]):
        if "francophones" in b["text"].lower():
            offset = b["offset"]
            if j > 0 and frontieres[3][j - 1]["text"].lower().strip(".,;:!?").startswith("les"):
                offset = frontieres[3][j - 1]["offset"]
            t_quote = LEADS[3] + offset - 0.04
            break
    CTX["t_quote_local"] = max(1.2, min(t_quote, durees[3] - 2.2))
    CTX["t_github_local"] = temps_mot(4, ["github"], 1.09)

    # repères SFX fixes de la spec JSON d'origine
    cues = list(CUES_SFX)
    CTX["cues"] = cues

    print("\n== Minutage strict 28,0 s ==", flush=True)
    for i, item in enumerate(SCENES_VOIX):
        creneau = durees[i] - LEADS[i] - QUEUES[i]
        print(f"  scène {i + 1} : {debuts[i]:6.2f} → {debuts[i] + durees[i]:6.2f} s "
              f"(voix {durees_voix[i]:.2f} s / créneau {creneau:.2f} s, débit {item['rate']}) — {item['titre']}", flush=True)
    print(f"  durée totale : {total:.2f} s", flush=True)
    print("  repères : " + " | ".join(f"{n} {t:.2f}" for n, t, _ in cues), flush=True)
    print(f"  mots (locaux) : 47× {t47:.2f} | 178× {t178:.2f} (abs {debuts[2] + t178:.2f}) | citation {CTX['t_quote_local']:.2f} "
          f"(abs {debuts[3] + CTX['t_quote_local']:.2f}) | GitHub {CTX['t_github_local']:.2f}", flush=True)
    return CTX


# ---------------------------------------------------------------------------
# Mixage audio : voix (prioritaire) + musique duckée + SFX + loudness -15 LUFS
# ---------------------------------------------------------------------------
def etendre_musique(mus: np.ndarray, n: int, fondu_s: float = 1.0) -> np.ndarray:
    """Boucle la musique avec un fondu croisé equal-power si la vidéo dépasse sa durée."""
    if len(mus) >= n:
        return mus[:n]
    f = min(int(fondu_s * SR), max(1, len(mus) // 4))
    t = np.linspace(0.0, 1.0, f, dtype=np.float32)
    a = np.cos(t * math.pi / 2.0)[:, None].astype(np.float32)
    b = np.sin(t * math.pi / 2.0)[:, None].astype(np.float32)
    out = mus.astype(np.float32).copy()
    while len(out) < n:
        racine = out[-f:] * a + mus[:f] * b
        out = np.concatenate([out[:-f], racine, mus[f:]], axis=0)
    return out[:n]


def mixer_audio(ctx: dict) -> Path:
    total = float(ctx["total"])
    n = int(round(total * SR))
    print("\n== Mixage audio ==", flush=True)
    voix = np.zeros((n, 2), dtype=np.float32)
    for i in range(5):
        sr, arr = lire_wav(ctx["wav_voix"][i])
        pic = float(np.max(np.abs(arr))) or 1.0
        arr = (arr / pic * 0.88).astype(np.float32)
        debut = int(round((ctx["debuts"][i] + ctx["leads"][i]) * SR))
        fin = min(n, debut + len(arr))
        voix[debut:fin] += arr[:fin - debut]
        rms = float(np.sqrt(np.mean(arr ** 2)))
        print(f"  voix scène {i + 1} : {len(arr) / SR:.2f} s, pic 0.88, RMS {20 * math.log10(max(rms, 1e-6)):.1f} dBFS", flush=True)

    # enveloppe de présence vocale lissée (100 Hz) -> ducking de la musique
    mono = np.abs(voix).max(axis=1)
    nb_blocs = n // 480
    blocs = mono[:nb_blocs * 480].reshape(nb_blocs, 480).mean(axis=1)
    env = gaussian_filter1d(blocs.astype(np.float32), sigma=1.6, mode="nearest")
    pres = np.clip(env / 0.012, 0.0, 1.0)
    x_blocs = np.arange(len(pres), dtype=np.float32) * 480 + 240
    pres = np.interp(np.arange(n, dtype=np.float32), x_blocs, pres).astype(np.float32)
    duck = 1.0 - 0.54 * pres

    # musique de fond
    mp3_musique = AUDIO / "musique.mp3"
    wav_musique = BUILD / "musique.wav"
    decoder_vers_wav(mp3_musique, wav_musique)
    _, mus = lire_wav(wav_musique)
    mus = etendre_musique(mus.astype(np.float32), n)
    rms_mus = float(np.sqrt(np.mean(mus ** 2))) or 1.0
    cible_rms = 0.085
    mus = mus * (cible_rms / rms_mus)
    fondu = np.ones(n, dtype=np.float32)
    n_in, n_out = int(0.8 * SR), int(1.8 * SR)
    t_in = np.linspace(0.0, 1.0, n_in, dtype=np.float32)
    fondu[:n_in] = np.array([ease_in_out_sine(float(v)) for v in t_in], dtype=np.float32)
    t_out = np.linspace(0.0, 1.0, n_out, dtype=np.float32)
    fondu[-n_out:] = np.array([1.0 - ease_in_out_cubic(float(v)) for v in t_out], dtype=np.float32)
    mus = mus * (fondu * duck)[:, None]
    print(f"  musique : {cible_rms:.3f} RMS (ducking -{20 * math.log10(1 / 0.46):.1f} dB sous la voix), fondu 0,8 s / 1,8 s", flush=True)

    # effets sonores
    sfx = np.zeros((n, 2), dtype=np.float32)
    for nom, t_cue, pic_cible in ctx["cues"]:
        f = AUDIO / f"{nom}.mp3"
        if not f.exists():
            print(f"  SFX manquant : {nom}", flush=True)
            continue
        wav_sfx = BUILD / f"sfx_{nom}.wav"
        decoder_vers_wav(f, wav_sfx)
        _, arr = lire_wav(wav_sfx)
        pk = float(np.max(np.abs(arr))) or 1.0
        arr = (arr / pk * pic_cible).astype(np.float32)
        deb = int(round(t_cue * SR))
        if deb < 0:
            arr = arr[-deb:]
            deb = 0
        fin = min(n, deb + len(arr))
        if fin > deb:
            sfx[deb:fin] += arr[:fin - deb]
        print(f"  SFX {nom:12s} à {t_cue:6.2f} s (pic {pic_cible:.2f})", flush=True)

    mix = voix + mus + sfx
    pic = float(np.max(np.abs(mix))) or 1.0
    if pic > 0.985:
        mix *= 0.985 / pic
    avant = BUILD / "mixage_avant.wav"
    master = BUILD / "mixage_master.wav"
    ecrire_wav(avant, mix)

    cmd = ["ffmpeg", "-y", "-v", "error", "-i", str(avant), "-af", "loudnorm=I=-15:TP=-1.0:LRA=9",
           "-ar", str(SR), "-ac", "2", "-c:a", "pcm_s16le", str(master)]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        print("  loudnorm indisponible, master = mixage avant :", res.stderr[:200], flush=True)
        master = avant
    ctx["master_audio"] = master
    print(f"  master : {master}", flush=True)
    return master


# ---------------------------------------------------------------------------
# Assemblage final avec MoviePy
# ---------------------------------------------------------------------------
def assembler_video(ctx: dict, fps: int, sortie: Path) -> Path:
    from moviepy import AudioFileClip, VideoClip

    sortie = Path(sortie)
    sortie.parent.mkdir(parents=True, exist_ok=True)
    total = float(ctx["total"])
    etat = {"n": 0, "t0": time.time()}
    print(f"\n== Rendu vidéo {W}x{H} @ {fps} fps — {total:.2f} s ({int(round(total * fps))} images) ==", flush=True)

    def make_frame(t: float):
        img = rendre_frame(t, fps=fps)
        etat["n"] += 1
        if etat["n"] % 180 == 0:
            ecoule = time.time() - etat["t0"]
            print(f"  rendu {t:5.1f}/{total:.1f} s — {etat['n'] / max(ecoule, 1e-3):.1f} img/s", flush=True)
        return np.asarray(img, dtype=np.uint8)

    clip = VideoClip(make_frame, duration=total)
    audio = AudioFileClip(str(ctx["master_audio"]))
    clip = clip.with_audio(audio)
    clip.write_videofile(
        str(sortie), fps=fps, codec="libx264", audio_codec="aac", audio_bitrate="256k",
        preset="fast", threads=8,
        ffmpeg_params=[
            "-crf", "22", "-maxrate", "10M", "-bufsize", "20M", "-pix_fmt", "yuv420p",
            "-movflags", "+faststart", "-profile:v", "high", "-level", "4.2",
            "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709",
        ],
        logger=None,
    )
    clip.close()
    audio.close()
    duree_rendu = time.time() - etat["t0"]
    print(f"  terminé en {duree_rendu:.1f} s — {etat['n'] / max(duree_rendu, 1e-3):.1f} img/s — {sortie} "
          f"({sortie.stat().st_size / 1e6:.1f} Mo)", flush=True)
    return sortie


def main(argv=None) -> int:
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
        sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    parser = argparse.ArgumentParser(description="Vidéo publicitaire Frython™ — style keynote Apple")
    parser.add_argument("--format", choices=["horizontal", "vertical", "both"], default="horizontal",
                        help="horizontal 1920x1080 (défaut), vertical 1080x1920, ou les deux")
    parser.add_argument("--fps", type=int, default=60, choices=[30, 60],
                        help="60 images/s (défaut) ou 30 pour un rendu rapide")
    parser.add_argument("--sortie", default=None, help="Fichier MP4 de sortie (format unique uniquement)")
    parser.add_argument("--regenerer-voix", action="store_true", help="Reforcer la synthèse Edge-TTS")
    args = parser.parse_args(argv)
    if args.sortie and args.format == "both":
        parser.error("--sortie n'est pas compatible avec --format both")

    t0 = time.time()
    ctx = preparer(regenerer_voix=args.regenerer_voix)
    mixer_audio(ctx)
    formats = ["horizontal", "vertical"] if args.format == "both" else [args.format]
    for fmt in formats:
        configurer_format(fmt)
        if args.sortie:
            sortie = Path(args.sortie)
        else:
            sortie = SORTIE_DEFAUT_VERTICAL if fmt == "vertical" else SORTIE_DEFAUT
        assembler_video(ctx, args.fps, sortie)
    print(f"\nDurée totale de génération : {time.time() - t0:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
