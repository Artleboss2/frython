# Benchmark « textes » : dictionnaire de mots, chaînes uniques, recherches
N = 300000
mots = [f"mot-{i}-{i % 97}" for i in range(N)]
vus = set()
uniques = []
for mot in mots:
    if mot not in vus:
        vus.add(mot)
        uniques.append(mot)
compteur = {}
for i in range(N):
    cle = f"categorie-{i % 60000}"
    compteur[cle] = compteur.get(cle, 0) + 1
trouves = 0
for i in range(0, N, 5000):
    cible = f"mot-{i}-{i % 97}"
    if cible in vus:
        trouves += 1
    if cible in uniques:
        trouves += 1
    cle = f"categorie-{i % 60000}"
    trouves += compteur.get(cle, 0) % 2
print(len(mots), len(vus), len(uniques), len(compteur), trouves)
