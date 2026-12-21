# fonctions_avancees.fy — Arguments flexibles, fermetures, décorateurs et récursion

afficher("=== Arguments par défaut et nommés ===")
déf presenter(nom, titre="M.", ponctuation="!"):
    retourner f"Bonjour {titre} {nom}{ponctuation}"

afficher(presenter("Dupont"))
afficher(presenter("Martin", titre="Mme"))
afficher(presenter("Durand", ponctuation=" ?"))

afficher("\n=== *args et **kwargs ===")
déf statistiques(*nombres, **options):
    si longueur(nombres) == 0:
        retourner "aucune valeur"
    unite = options.obtenir("unite", "")
    retourner f"min={minimum(nombres)}{unite} max={maximum(nombres)}{unite} somme={somme(nombres)}{unite}"

afficher(statistiques(4, 9, 2, 7))
afficher(statistiques(1.5, 2.5, unite=" kg"))

afficher("\n=== Fermeture avec nonlocal ===")
déf creer_compteur(depart=0):
    valeur = depart
    déf incrementer(pas=1):
        nonlocal valeur
        valeur += pas
        retourner valeur
    retourner incrementer

compteur = creer_compteur(10)
afficher(compteur(), compteur(5), compteur())

afficher("\n=== Décorateur ===")
déf souligner(fonction):
    déf enveloppe(*args, **kwargs):
        retourner "« " + fonction(*args, **kwargs) + " »"
    retourner enveloppe

@souligner
déf crier(texte):
    retourner texte.majuscule()

afficher(crier("vive frython"))

afficher("\n=== Lambda et ordre supérieur ===")
doubler = lambda x: x * 2
afficher("Doubler 21 :", doubler(21))
nombres = liste(intervalle(1, 8))
afficher("Carrés :", liste(mapper(lambda x: x * x, nombres)))
afficher("Pairs :", liste(filtrer(lambda x: x % 2 == 0, nombres)))

afficher("\n=== Récursion mémoïsée ===")
cache = {}
déf fibonacci(n):
    si n dans cache:
        retourner cache[n]
    si n <= 1:
        retourner n
    resultat = fibonacci(n - 1) + fibonacci(n - 2)
    cache[n] = resultat
    retourner resultat

afficher("Fibonacci 0..10 :", [fibonacci(i) pour i dans intervalle(11)])
