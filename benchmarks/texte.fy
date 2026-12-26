# Benchmark « textes » : 300 000 chaînes uniques, dictionnaire de 60 000 mots, recherches
N = 300000
MOTS = 60000
mots = [f"chaîne-numéro-{i}" pour i dans intervalle(N)]
dictionnaire = ensemble()
pour i dans intervalle(MOTS):
    dictionnaire.ajouter(f"chaîne-numéro-{i}")
compteur = {}
pour i dans intervalle(N):
    cle = f"catégorie-{i % MOTS}"
    compteur[cle] = compteur.get(cle, 0) + 1
trouves = 0
pour i dans intervalle(0, N, 5000):
    cible = f"chaîne-numéro-{i}"
    si cible dans dictionnaire:
        trouves += 1
    cle = f"catégorie-{i % MOTS}"
    trouves += compteur.get(cle, 0) % 2
afficher(longueur(mots), longueur(dictionnaire), longueur(compteur), trouves)
