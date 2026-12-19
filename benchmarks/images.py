# Benchmark : filtres d'images par lot (pixels en niveaux de gris, Python pur)
import os
import tempfile

base = os.path.join(tempfile.gettempdir(), "frython_bench")
source = os.path.join(base, "images_src")
sortie = os.path.join(base, "images_out")
os.makedirs(sortie, exist_ok=True)

nb = 0
for nom in sorted(os.listdir(source)):
    if not nom.endswith(".ppm"):
        continue
    with open(os.path.join(source, nom), "rb") as f:
        data = f.read()
    nl1 = data.find(b"\n")
    nl2 = data.find(b"\n", nl1 + 1)
    nl3 = data.find(b"\n", nl2 + 1)
    entete = data[: nl3 + 1]
    pixels = data[nl3 + 1 :]
    sortie_pixels = bytearray(len(pixels))
    for i in range(0, len(pixels), 3):
        y = (299 * pixels[i] + 587 * pixels[i + 1] + 114 * pixels[i + 2]) // 1000
        sortie_pixels[i] = y
        sortie_pixels[i + 1] = y
        sortie_pixels[i + 2] = y
    with open(os.path.join(sortie, nom), "wb") as f:
        f.write(entete)
        f.write(sortie_pixels)
    nb += 1

print(nb)
