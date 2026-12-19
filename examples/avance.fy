# avance.fy — Fonctionnalités avancées : décorateurs, fermetures, compréhensions
importer temps

afficher("🚀 Frython — Fonctionnalités avancées")
afficher("=" * 45)

# ── Décorateurs ─────────────────────────────────────
afficher("\n🎨 Décorateurs:")

déf minuteur(fonction):
    déf enveloppe(*args, **kwargs):
        debut = temps.chrono()
        resultat = fonction(*args, **kwargs)
        duree = (temps.chrono() - debut) * 1000
        afficher(f"  ⏱️  fonction exécutée en {duree:.2f} ms")
        retourner resultat
    retourner enveloppe

déf memoriser(fonction):
    cache = {}
    déf enveloppe(*args):
        si args non dans cache:
            cache[args] = fonction(*args)
        retourner cache[args]
    retourner enveloppe

déf repeter(n):
    déf decorateur(fonction):
        déf enveloppe(*args, **kwargs):
            resultat = Rien
            pour _ dans intervalle(n):
                resultat = fonction(*args, **kwargs)
            retourner resultat
        retourner enveloppe
    retourner decorateur

@minuteur
déf somme_lente(n):
    retourner somme(intervalle(n))

@memoriser
@minuteur
déf fibonacci_memo(n):
    si n <= 1:
        retourner n
    retourner fibonacci_memo(n - 1) + fibonacci_memo(n - 2)

@repeter(3)
déf saluer(nom):
    afficher(f"  Bonjour, {nom}!")

resultat = somme_lente(1000000)
afficher(f"  Somme(1M) = {resultat}")

afficher()
afficher("  Fibonacci avec mémoïsation:")
pour i dans [10, 20, 30, 35]:
    afficher(f"  F({i}) = {fibonacci_memo(i)}")

afficher()
afficher("  Décorateur @repeter(3):")
saluer("Frython")

# ── Compréhensions avancées ──────────────────────────
afficher("\n🧩 Compréhensions avancées:")

matrice = [[i * j pour j dans intervalle(1, 6)] pour i dans intervalle(1, 6)]
afficher("  Table de multiplication (5x5):")
pour ligne dans matrice:
    afficher("  " + "  ".joindre([f"{n:2d}" pour n dans ligne]))

carres_dict = {n: n**2 pour n dans intervalle(1, 11)}
afficher(f"\n  Carrés (dict): {carres_dict}")

lettres_uniques = {lettre pour lettre dans "frython est magnifique" si lettre != " "}
afficher(f"  Lettres uniques: {trier(lettres_uniques)}")

# ── Exceptions et tri avec clé ───────────────────────
afficher("\n🛡️  Exceptions et tri:")
mots = ["banane", "kiwi", "fraise", "poire"]
mots.trier(key=lambda m: longueur(m))
afficher(f"  Mots triés par longueur: {mots}")

essayer:
    x = 10 // 0
sauf ErreurDivisionZero:
    afficher("  Division par zéro interceptée ✅")
