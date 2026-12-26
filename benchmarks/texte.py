# Benchmark « textes » : 300 000 chaînes uniques, dictionnaire de 60 000 mots, recherches
N = 300000
MOTS = 60000
mots = [f"chaîne-numéro-{i}" for i in range(N)]
dictionnaire = set()
for i in range(MOTS):
    dictionnaire.add(f"chaîne-numéro-{i}")
compteur = {}
for i in range(N):
    cle = f"catégorie-{i % MOTS}"
    compteur[cle] = compteur.get(cle, 0) + 1
trouves = 0
for i in range(0, N, 5000):
    cible = f"chaîne-numéro-{i}"
    if cible in dictionnaire:
        trouves += 1
    cle = f"catégorie-{i % MOTS}"
    trouves += compteur.get(cle, 0) % 2
print(len(mots), len(dictionnaire), len(compteur), trouves)
