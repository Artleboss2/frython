# Benchmark : indexation SHA-256 de 50 000 fichiers + détection de doublons (Python)
import hashlib
import os
import tempfile

base = os.path.join(tempfile.gettempdir(), "frython_bench")
racine = os.path.join(base, "fichiers")

empreintes = {}
for dossier, sous_dossiers, fichiers in os.walk(racine):
    sous_dossiers.sort()
    fichiers.sort()
    for nom in fichiers:
        chemin = os.path.join(dossier, nom)
        with open(chemin, "rb") as f:
            empreintes[chemin] = hashlib.sha256(f.read()).hexdigest()

vus = set()
doublons = 0
for h in empreintes.values():
    if h in vus:
        doublons += 1
    else:
        vus.add(h)

print(len(empreintes), doublons)
