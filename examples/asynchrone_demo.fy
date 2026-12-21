# asynchrone_demo.fy — Coroutines avec asynchrone et attendre

afficher("=== Coroutines séquentielles ===")

asynchrone déf calculer_carres(n):
    résultat = [x * x pour x dans intervalle(n)]
    retourner résultat

asynchrone déf saluer_apres(nom):
    retourner "Bonjour " + nom + " !"

asynchrone déf principal():
    carres = attendre calculer_carres(6)
    message = attendre saluer_apres("Frython")
    afficher(message)
    afficher("Carrés :", carres)
    retourner somme(carres)

total = attendre principal()
afficher("Somme des carrés :", total)

afficher("\n=== Composition de coroutines ===")

asynchrone déf doubler(x):
    retourner x * 2

asynchrone déf ajouter(a, b):
    retourner a + b

asynchrone déf calcul_compose(x):
    double = attendre doubler(x)
    retourner attendre ajouter(double, 1)

pour valeur dans [1, 5, 10, 20]:
    resultat = attendre calcul_compose(valeur)
    afficher(f"f({valeur}) = {resultat}")
