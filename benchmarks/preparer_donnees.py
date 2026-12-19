#!/usr/bin/env python3
"""Génère les jeux de données des benchmarks Frython (journal, images, fichiers).

Usage : python benchmarks/preparer_donnees.py [--force] [--lignes N] [--images N] [--fichiers N]
Les données sont créées dans le dossier temporaire du système, sous « frython_bench ».
"""
import argparse
import os
import tempfile

BASE = os.path.join(tempfile.gettempdir(), "frython_bench")


def generer_journal(nb_lignes: int, force: bool) -> None:
    chemin = os.path.join(BASE, "journal.log")
    if os.path.exists(chemin) and not force:
        print(f"journal.log existe déjà ({os.path.getsize(chemin) / 1e6:.1f} Mo)")
        return
    ips = [f"10.{(i // 250) % 256}.{i % 250}.{(i * 7 + 3) % 250}" for i in range(400)]
    chemins = [
        "/index.html", "/api/v1/utilisateurs", "/images/logo.png", "/produits/42",
        "/recherche?q=frython", "/panier", "/contact", "/admin/statistiques",
        "/static/app.js", "/static/style.css", "/articles/introduction",
        "/telecharger/frython.exe", "/documentation", "/absent", "/vieux/lien",
    ]
    statuses = [200] * 84 + [404] * 12 + [500] * 4
    x = 0x12345678
    with open(chemin, "w", encoding="utf-8", newline="\n") as f:
        morceau = []
        for i in range(nb_lignes):
            x = (1103515245 * x + 12345) & 0x7FFFFFFF
            ip = ips[x % len(ips)]
            p = chemins[(x >> 8) % len(chemins)]
            st = statuses[(x >> 16) % len(statuses)]
            meth = "POST" if (x & 7) == 0 else "GET"
            octets = 128 + ((x >> 4) % 90000)
            sec = i % 60
            minute = (i // 60) % 60
            heure = (i // 3600) % 24
            jour = 10 + (i // 86400) % 9
            morceau.append(
                f'{ip} - - [12/Dec/2026:{heure:02d}:{minute:02d}:{sec:02d}] "{meth} {p} HTTP/1.1" {st} {octets}\n'
            )
            if len(morceau) >= 8192:
                f.write("".join(morceau))
                morceau.clear()
        if morceau:
            f.write("".join(morceau))
    print(f"journal.log : {nb_lignes} lignes ({os.path.getsize(chemin) / 1e6:.1f} Mo)")


def generer_images(nb_images: int, force: bool) -> None:
    dossier = os.path.join(BASE, "images_src")
    os.makedirs(dossier, exist_ok=True)
    marqueur = os.path.join(BASE, f".images_{nb_images}")
    if os.path.exists(marqueur) and not force:
        print(f"images : {nb_images} images déjà générées")
        return
    w, h = 640, 480
    taille = w * h * 3
    base = bytes((x * 31 + (x // 3) * 17 + ((x // 1920) * 13)) & 255 for x in range(taille))
    for i in range(nb_images):
        decalage = (i * 997) % taille
        pixels = base[decalage:] + base[:decalage]
        chemin = os.path.join(dossier, f"photo_{i:03d}.ppm")
        with open(chemin, "wb") as f:
            f.write(f"P6\n{w} {h}\n255\n".encode("ascii"))
            f.write(pixels)
    with open(marqueur, "w") as f:
        f.write(str(nb_images))
    print(f"images : {nb_images} images {w}x{h} ({nb_images * taille / 1e6:.1f} Mo)")


def generer_fichiers(nb_fichiers: int, force: bool) -> None:
    racine = os.path.join(BASE, "fichiers")
    os.makedirs(racine, exist_ok=True)
    marqueur = os.path.join(BASE, f".fichiers_{nb_fichiers}")
    if os.path.exists(marqueur) and not force:
        print(f"fichiers : {nb_fichiers} fichiers déjà générés")
        return
    modele = bytes((x * 37 + 11) & 255 for x in range(1024))
    nb_modeles = 250
    contenus = [modele[i % 1024:] + modele[: i % 1024] + bytes([i & 255]) for i in range(nb_modeles)]
    nb_dossiers = 100
    for d in range(nb_dossiers):
        os.makedirs(os.path.join(racine, f"lot_{d:03d}"), exist_ok=True)
    for i in range(nb_fichiers):
        d = i % nb_dossiers
        chemin = os.path.join(racine, f"lot_{d:03d}", f"fichier_{i:05d}.dat")
        with open(chemin, "wb") as f:
            f.write(contenus[i % nb_modeles])
    with open(marqueur, "w") as f:
        f.write(str(nb_fichiers))
    print(f"fichiers : {nb_fichiers} fichiers ({nb_fichiers * 1024 / 1e6:.1f} Mo)")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--lignes", type=int, default=2000000)
    ap.add_argument("--images", type=int, default=20)
    ap.add_argument("--fichiers", type=int, default=50000)
    args = ap.parse_args()
    os.makedirs(BASE, exist_ok=True)
    generer_journal(args.lignes, args.force)
    generer_images(args.images, args.force)
    generer_fichiers(args.fichiers, args.force)


if __name__ == "__main__":
    main()
