# exceptions_demo.fy — Gestion des erreurs et exceptions en Frython

afficher("=== Division sécurisée ===")
déf diviser(a, b):
    si b == 0:
        lever ErreurDivisionZero("division par zéro")
    retourner a / b

pour couple dans [(10, 2), (7, 0), (9, 3)]:
    reussi = Faux
    essayer:
        resultat = diviser(couple[0], couple[1])
        reussi = Vrai
    sauf ErreurDivisionZero comme erreur:
        afficher(f"{couple[0]} / {couple[1]} → erreur : {erreur}")
    si reussi:
        afficher(f"{couple[0]} / {couple[1]} = {resultat}")

afficher("\n=== Plusieurs types d'erreurs ===")
essayer:
    valeurs = {"a": 1}
    afficher(valeurs["b"])
sauf ErreurCle comme erreur:
    afficher("Clé absente :", erreur)

essayer:
    afficher(entier("abc"))
sauf (ErreurValeur, ErreurType) comme erreur:
    afficher("Conversion impossible :", erreur)

afficher("\n=== Bloc finalement ===")
déf verifier_age(age):
    essayer:
        si age < 0:
            lever ErreurValeur("un âge ne peut pas être négatif")
        si age < 18:
            retourner "mineur"
        retourner "majeur"
    sauf ErreurValeur comme erreur:
        afficher("Erreur :", erreur)
        retourner "invalide"
    finalement:
        afficher(f"Vérification terminée pour {age}")

pour age_test dans [15, 25, -3]:
    afficher("→", verifier_age(age_test))

afficher("\n=== Assertions ===")
essayer:
    affirmer(2 + 2 == 5, "2 + 2 doit valoir 5")
sauf ErreurAssertion comme erreur:
    afficher("Assertion échouée :", erreur)

afficher("\n=== Lever une erreur avec un message ===")
essayer:
    lever ErreurValeur("stock insuffisant pour café")
sauf ErreurValeur comme erreur:
    afficher("Stock :", erreur)
