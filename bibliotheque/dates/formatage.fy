"""Formatage, analyse et arithmétique de dates simples."""

de dates.calendrier importer jours_dans_mois, valider_date, jours_depuis_origine


def formater_date(annee, mois, jour, court=Faux):
    """Formate une date en français ou en format court jj/mm/aaaa."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    si court:
        retourner f"{jour:02d}/{mois:02d}/{annee:04d}"
    de dates.calendrier importer nom_mois
    retourner f"{jour} {nom_mois(mois)} {annee}"


def formater_iso(annee, mois, jour):
    """Formate une date au format AAAA-MM-JJ."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    retourner f"{annee:04d}-{mois:02d}-{jour:02d}"


def analyser_iso(texte):
    """Analyse une date AAAA-MM-JJ et renvoie le triplet (année, mois, jour)."""
    morceaux = texte.supprimer_espaces().diviser("-")
    si longueur(morceaux) != 3:
        lever ErreurValeur("format attendu : AAAA-MM-JJ")
    essayer:
        annee = entier(morceaux[0])
        mois = entier(morceaux[1])
        jour = entier(morceaux[2])
    sauf ErreurValeur:
        lever ErreurValeur("format attendu : AAAA-MM-JJ")
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    retourner (annee, mois, jour)


def ajouter_jours(annee, mois, jour, nombre):
    """Ajoute un nombre (positif ou négatif) de jours à une date."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    a = annee
    m = mois
    j = jour
    pas = 1 si nombre >= 0 sinon -1
    restant = absolu(nombre)
    tantque restant > 0:
        j += pas
        si j > jours_dans_mois(a, m):
            j = 1
            m += 1
            si m > 12:
                m = 1
                a += 1
        sinonsi j < 1:
            m -= 1
            si m < 1:
                m = 12
                a -= 1
            j = jours_dans_mois(a, m)
        restant -= 1
    retourner (a, m, j)


def difference_jours(date1, date2):
    """Nombre de jours entre deux dates (date2 - date1)."""
    a1, m1, j1 = date1
    a2, m2, j2 = date2
    retourner jours_depuis_origine(a2, m2, j2) - jours_depuis_origine(a1, m1, j1)


def age(annee_naissance, mois_naissance, jour_naissance, annee_ref, mois_ref, jour_ref):
    """Âge en années révolues à la date de référence."""
    si non valider_date(annee_naissance, mois_naissance, jour_naissance):
        lever ErreurValeur("date de naissance invalide")
    si non valider_date(annee_ref, mois_ref, jour_ref):
        lever ErreurValeur("date de référence invalide")
    ans = annee_ref - annee_naissance
    si (mois_ref, jour_ref) < (mois_naissance, jour_naissance):
        ans -= 1
    retourner ans
