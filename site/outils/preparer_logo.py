#!/usr/bin/env python3
"""Prépare les visuels du site : logo transparent, favicons et image Open Graph."""
from collections import deque
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / ".cloud-attachments" / "ce3369cb81f437ae08111b6006c934e10a5c0a29cee84e5e8c657fea6a36a030.png"
OUT = ROOT / "docs" / "assets" / "img"
FONTS = ROOT / "docs" / "assets" / "fonts"
OUT.mkdir(parents=True, exist_ok=True)


def fond_proche(c, tolerance=22):
    r, g, b, a = c
    if a < 10:
        return True

    def d(t):
        return (r - t[0]) ** 2 + (g - t[1]) ** 2 + (b - t[2]) ** 2

    return d((16, 16, 22)) <= 20**2 or d((26, 36, 52)) <= tolerance**2


def detacher_logo():
    im = Image.open(SOURCE).convert("RGBA")
    w, h = im.size
    px = im.load()
    vus = [[False] * w for _ in range(h)]
    file = deque()
    for x in range(w):
        for y in (0, h - 1):
            if fond_proche(px[x, y]) and not vus[y][x]:
                vus[y][x] = True
                file.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            if fond_proche(px[x, y]) and not vus[y][x]:
                vus[y][x] = True
                file.append((x, y))
    while file:
        x, y = file.popleft()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and not vus[ny][nx] and fond_proche(px[nx, ny]):
                vus[ny][nx] = True
                file.append((nx, ny))
    out = im.copy()
    op = out.load()
    for y in range(h):
        for x in range(w):
            if vus[y][x]:
                op[x, y] = (0, 0, 0, 0)
    bbox = out.getbbox()
    logo = out.crop(bbox)
    logo.save(OUT / "logo.png", optimize=True)
    up = logo.resize((logo.width * 2, logo.height * 2), Image.LANCZOS)
    up.save(OUT / "logo@2x.png", optimize=True)

    # Emblème seul : on coupe à la première ligne presque vide qui sépare
    # l'emblème du mot-symbole « Frython » (les petits artefacts isolés sont ignorés).
    alpha = logo.getchannel("A")
    coupe = logo.height
    for y in range(int(logo.height * 0.6), logo.height - 6):
        n = sum(1 for x in range(logo.width) if alpha.getpixel((x, y)) > 24)
        if n <= 5:
            coupe = y
            break
    mark = logo.crop((0, 0, logo.width, coupe))
    mark.save(OUT / "logo-mark.png", optimize=True)
    mark.resize((mark.width * 2, mark.height * 2), Image.LANCZOS).save(OUT / "logo-mark@2x.png", optimize=True)
    return logo, mark


def fond_arrondi(taille, couleur=(16, 22, 34, 255), radius_ratio=0.22):
    img = Image.new("RGBA", (taille, taille), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    r = int(taille * radius_ratio)
    d.rounded_rectangle((0, 0, taille - 1, taille - 1), radius=r, fill=couleur)
    return img


def favicons(mark):
    for taille in (32, 48, 180, 512):
        base = fond_arrondi(taille)
        marge = int(taille * (0.14 if taille >= 180 else 0.1))
        dispo = taille - 2 * marge
        ratio = min(dispo / mark.width, dispo / mark.height)
        m = mark.resize((max(1, int(mark.width * ratio)), max(1, int(mark.height * ratio))), Image.LANCZOS)
        base.alpha_composite(m, ((taille - m.width) // 2, (taille - m.height) // 2))
        d = ImageDraw.Draw(base)
        if taille >= 180:
            d.rounded_rectangle((1, 1, taille - 2, taille - 2), radius=int(taille * 0.22), outline=(212, 190, 138, 120), width=max(1, taille // 90))
        nom = f"favicon-{taille}.png" if taille in (32, 48, 180) else "icone-512.png"
        base.save(OUT / nom, optimize=True)


def police(nom, taille):
    return ImageFont.truetype(str(FONTS / nom), taille)


def image_partage(mark):
    w, h = 1200, 630
    img = Image.new("RGB", (w, h), (16, 22, 34))
    px = img.load()
    for y in range(h):
        for x in range(w):
            t = x / w
            u = y / h
            r = int(11 + 14 * t + 8 * u)
            g = int(15 + 19 * t + 11 * u)
            b = int(23 + 28 * t + 17 * u)
            px[x, y] = (r, g, b)
    d = ImageDraw.Draw(img, "RGBA")
    for x in range(0, w, 48):
        d.line((x, 0, x, h), fill=(38, 54, 80, 55), width=1)
    for y in range(0, h, 48):
        d.line((0, y, w, y), fill=(38, 54, 80, 55), width=1)
    halo = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    hd.ellipse((650, -240, 1400, 520), fill=(212, 190, 138, 36))
    hd.ellipse((-260, 330, 420, 960), fill=(38, 54, 80, 190))
    halo = halo.filter(ImageFilter.GaussianBlur(160))
    img = Image.alpha_composite(img.convert("RGBA"), halo)
    d = ImageDraw.Draw(img)

    carte = Image.new("RGBA", (250, 250), (0, 0, 0, 0))
    cd = ImageDraw.Draw(carte)
    cd.rounded_rectangle((0, 0, 249, 249), radius=32, fill=(22, 30, 46, 255), outline=(212, 190, 138, 90), width=2)
    ratio = 190 / max(mark.width, mark.height)
    m = mark.resize((int(mark.width * ratio), int(mark.height * ratio)), Image.LANCZOS)
    carte.alpha_composite(m, ((250 - m.width) // 2, (250 - m.height) // 2))
    img.alpha_composite(carte, (84, 190))

    f_titre = police("space-grotesk-700-latin.woff2", 128) if False else None
    # Pillow ne lit pas les woff2 : utilise les polices système disponibles.
    def sysfont(candidats, taille):
        for c in candidats:
            try:
                return ImageFont.truetype(c, taille)
            except OSError:
                continue
        return ImageFont.load_default()

    f_t = sysfont(["C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"], 128)
    f_s = sysfont(["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"], 40)
    f_p = sysfont(["C:/Windows/Fonts/consola.ttf", "C:/Windows/Fonts/arial.ttf"], 26)
    f_b = sysfont(["C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"], 26)
    d.text((378, 150), "Frython", font=f_t, fill=(243, 244, 246, 255))
    d.text((384, 316), "Le langage de programmation 100 % français.", font=f_s, fill=(203, 213, 225, 255))
    d.text((384, 378), "Natif en Rust · Sans Python à l'exécution", font=f_s, fill=(212, 190, 138, 255))
    pastilles = ["Sans GIL", "Sans GC", "Paquets .fy", "v2.2.1"]
    x = 384
    for p in pastilles:
        l = d.textlength(p, font=f_b)
        d.rounded_rectangle((x, 470, x + l + 44, 524), radius=27, fill=(29, 39, 59, 255), outline=(212, 190, 138, 80), width=2)
        d.text((x + 22, 480), p, font=f_b, fill=(212, 190, 138, 255))
        x += int(l) + 62
    d.rectangle((0, 0, w, 6), fill=(212, 190, 138, 255))
    d.text((84, 562), "artleboss2.github.io/frython", font=f_p, fill=(148, 163, 184, 255))
    img.convert("RGB").save(OUT / "og-image.png", optimize=True)


if __name__ == "__main__":
    logo, mark = detacher_logo()
    favicons(mark)
    image_partage(mark)
    print(f"logo {logo.size}, emblème {mark.size}, favicons et og-image générés dans {OUT}")
