# Benchmark « textes » : dictionnaire de mots, chaînes uniques, recherches
N = 300000
mots = [f"mot-{i}-{i % 97}" pour i dans intervalle(N)]
vus = ensemble()
uniques = []
pour mot dans mots:
    si mot non dans vus:
        vus.ajouter(mot)
        uniques.ajouter(mot)
compteur = {}
pour i dans intervalle(N):
    cle = f"categorie-{i % 60000}"
    compteur[cle] = compteur.get(cle, 0) + 1
trouves = 0
pour i dans intervalle(0, N, 5000):
    cible = f"mot-{i}-{i % 97}"
    si cible dans vus:
        trouves += 1
    si cible dans uniques:
        trouves += 1
    cle = f"categorie-{i % 60000}"
    trouves += compteur.get(cle, 0) % 2
afficher(longueur(mots), longueur(vus), longueur(uniques), longueur(compteur), trouves)
