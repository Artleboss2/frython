#!/usr/bin/env python3
"""Génère les visuels de l'installateur Frython (fond sombre, logo, décor)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageFilter

ROOT = Path(__file__).resolve().parent
ASSETS = ROOT / "assets"
ASSETS.mkdir(exist_ok=True)
LOGO = ROOT.parent / "assets" / "frython.png"
FONTS = Path("C:/Windows/Fonts")


def font(name: str, size: int) -> ImageFont.FreeTypeFont:
    for candidate in (FONTS / name, FONTS / "segoeui.ttf", FONTS / "arial.ttf"):
        if candidate.exists():
            try:
                return ImageFont.truetype(str(candidate), size)
            except OSError:
                pass
    return ImageFont.load_default()


def make_background() -> None:
    w, h = 1192, 864
    base = Image.new("RGB", (w, h), (8, 13, 24))
    px = base.load()
    for y in range(h):
        for x in range(w):
            t = x / w
            u = y / h
            r = int(8 + 8 * t + 5 * u)
            g = int(14 + 17 * t + 9 * u)
            b = int(27 + 28 * t + 20 * u)
            px[x, y] = (r, g, b)

    # Halos colorés (bleu, rouge, or) façon vitrail moderne.
    glow = Image.new("RGB", (w, h), (0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse((720, -220, 1480, 540), fill=(18, 58, 120))
    gd.ellipse((860, 520, 1500, 1160), fill=(92, 18, 30))
    gd.ellipse((420, 640, 900, 1120), fill=(30, 26, 54))
    glow = glow.filter(ImageFilter.GaussianBlur(150))
    base = Image.blend(base, Image.new("RGB", (w, h), (0, 0, 0)), 0.0)
    base = Image.eval(base, lambda v: v)
    base = Image.composite(Image.new("RGB", (w, h), (0, 0, 0)), base, Image.new("L", (w, h), 0))
    # Mélange additif simple des halos.
    bp = base.load()
    gp = glow.load()
    for y in range(h):
        for x in range(w):
            r, g, b = bp[x, y]
            gr, gg, gb = gp[x, y]
            bp[x, y] = (min(255, r + gr // 3), min(255, g + gg // 3), min(255, b + gb // 3))

    overlay = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)

    # Grille de points discrète.
    for yy in range(36, h, 36):
        for xx in range(36, w, 36):
            d.ellipse((xx, yy, xx + 2, yy + 2), fill=(255, 255, 255, 12))

    # Lignes de code français en filigrane sur la droite.
    code_font = font("consola.ttf", 19)
    lines = [
        "déf fibonacci(n):",
        "    si n < 2: retourner n",
        "    retourner fibonacci(n - 1) + fibonacci(n - 2)",
        "",
        "importer parallelisme, regex",
        "resultat = parallelisme.analyser_journal(...)",
        "empreinte = empreintes.sha256(contenu)",
        "image = image.flou(photo)",
        "afficher(\"Bonjour le monde !\")",
    ]
    y = 520
    for line in lines:
        d.text((690, y), line, font=code_font, fill=(170, 205, 255, 34))
        y += 30

    # Barre tricolore fine tout en haut.
    d.rectangle((0, 0, w // 3, 5), fill=(0, 85, 164, 220))
    d.rectangle((w // 3, 0, 2 * w // 3, 5), fill=(240, 240, 245, 210))
    d.rectangle((2 * w // 3, 0, w, 5), fill=(239, 65, 53, 220))

    base = Image.alpha_composite(base.convert("RGBA"), overlay)

    # Logo et signature à droite.
    if LOGO.exists():
        logo = Image.open(LOGO).convert("RGBA")
        target_h = 230
        ratio = target_h / logo.height
        logo = logo.resize((max(1, int(logo.width * ratio)), target_h), Image.LANCZOS)
        halo = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        hd = ImageDraw.Draw(halo)
        lx = 940
        ly = 92
        hd.ellipse((lx - 30, ly - 20, lx + logo.width + 30, ly + logo.height + 20), fill=(80, 150, 255, 60))
        halo = halo.filter(ImageFilter.GaussianBlur(45))
        base = Image.alpha_composite(base, halo)
        base.alpha_composite(logo, (lx, ly))
        d2 = ImageDraw.Draw(base)
        title_font = font("segoeuib.ttf", 56)
        d2.text((898, 356), "FRYTHON", font=title_font, fill=(244, 248, 255, 235))
        sub_font = font("segoeui.ttf", 19)
        d2.text((905, 428), "NATIF  ·  RUST  ·  FRANÇAIS", font=sub_font, fill=(255, 209, 0, 210))
        tag_font = font("segoeui.ttf", 17)
        d2.text((905, 462), "sans Python à l'exécution", font=tag_font, fill=(185, 202, 228, 170))

    # Vignette douce sur le bord gauche pour garder le texte lisible.
    vig = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    vd = ImageDraw.Draw(vig)
    for i in range(90):
        alpha = int(120 * (1 - i / 90))
        vd.rectangle((i * 4, 0, i * 4 + 3, h), fill=(4, 8, 16, alpha))
    base = Image.alpha_composite(base, vig)

    out = ASSETS / "fond.png"
    base.convert("RGB").save(out, "PNG", optimize=True)
    print(f"fond installateur : {out} ({out.stat().st_size / 1024:.0f} Ko)")


if __name__ == "__main__":
    make_background()
