"""Intérêts simples et composés, taxes et mensualités de prêt."""


def interet_simple(capital, taux_annuel, annees):
    """Intérêt simple gagné : capital * taux * années / 100."""
    retourner capital * taux_annuel / 100 * annees


def valeur_acquise_simple(capital, taux_annuel, annees):
    """Capital plus intérêts simples."""
    retourner capital + interet_simple(capital, taux_annuel, annees)


def interet_compose(capital, taux_annuel, annees, periodes_par_an=1):
    """Valeur acquise avec intérêts composés."""
    si capital < 0:
        lever ErreurValeur("le capital doit être positif")
    si periodes_par_an <= 0:
        lever ErreurValeur("le nombre de périodes par an doit être positif")
    taux_periode = taux_annuel / 100 / periodes_par_an
    nombre_periodes = annees * periodes_par_an
    retourner capital * (1 + taux_periode) ** nombre_periodes


def interets_gagnes_composes(capital, taux_annuel, annees, periodes_par_an=1):
    """Intérêts gagnés, capital final moins capital initial."""
    retourner interet_compose(capital, taux_annuel, annees, periodes_par_an) - capital


def montant_tva(montant_ht, taux_tva):
    """Montant de la taxe (TVA/TPS-TVQ) sur un montant hors taxes."""
    si montant_ht < 0:
        lever ErreurValeur("le montant doit être positif")
    retourner montant_ht * taux_tva / 100


def montant_ttc(montant_ht, taux_tva):
    """Montant toutes taxes comprises."""
    retourner montant_ht + montant_tva(montant_ht, taux_tva)


def montant_ht_depuis_ttc(montant_ttc, taux_tva):
    """Retrouve le montant hors taxes à partir du montant TTC."""
    si taux_tva <= -100:
        lever ErreurValeur("le taux de taxe doit être supérieur à -100")
    retourner montant_ttc / (1 + taux_tva / 100)


def mensualite_pret(capital, taux_annuel, mois):
    """Mensualité constante d'un prêt amortissable."""
    si capital <= 0:
        lever ErreurValeur("le capital doit être strictement positif")
    si mois <= 0:
        lever ErreurValeur("la durée en mois doit être strictement positive")
    si taux_annuel < 0:
        lever ErreurValeur("le taux annuel doit être positif")
    taux_mensuel = taux_annuel / 100 / 12
    si taux_mensuel == 0:
        retourner capital / mois
    facteur = (1 + taux_mensuel) ** mois
    retourner capital * taux_mensuel * facteur / (facteur - 1)
