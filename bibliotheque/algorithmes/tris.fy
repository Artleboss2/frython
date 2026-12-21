"""Algorithmes de tri classiques, sans dépendance externe."""


def tri_insertion(valeurs):
    """Tri par insertion, O(n²), stable."""
    arr = liste(valeurs)
    pour i dans intervalle(1, longueur(arr)):
        cle = arr[i]
        j = i - 1
        tantque j >= 0 et arr[j] > cle:
            arr[j + 1] = arr[j]
            j -= 1
        arr[j + 1] = cle
    retourner arr


def tri_bulles(valeurs):
    """Tri à bulles, O(n²)."""
    arr = liste(valeurs)
    n = longueur(arr)
    pour i dans intervalle(n):
        echange = Faux
        pour j dans intervalle(0, n - i - 1):
            si arr[j] > arr[j + 1]:
                arr[j], arr[j + 1] = arr[j + 1], arr[j]
                echange = Vrai
        si non echange:
            casser
    retourner arr


def tri_selection(valeurs):
    """Tri par sélection, O(n²)."""
    arr = liste(valeurs)
    n = longueur(arr)
    pour i dans intervalle(n):
        indice_min = i
        pour j dans intervalle(i + 1, n):
            si arr[j] < arr[indice_min]:
                indice_min = j
        arr[i], arr[indice_min] = arr[indice_min], arr[i]
    retourner arr


def fusionner(gauche, droite):
    """Fusionne deux listes déjà triées."""
    resultat = []
    i = 0
    j = 0
    tantque i < longueur(gauche) et j < longueur(droite):
        si gauche[i] <= droite[j]:
            resultat.ajouter(gauche[i])
            i += 1
        sinon:
            resultat.ajouter(droite[j])
            j += 1
    resultat.etendre(gauche[i:])
    resultat.etendre(droite[j:])
    retourner resultat


def tri_fusion(valeurs):
    """Tri fusion récursif, O(n log n)."""
    arr = liste(valeurs)
    si longueur(arr) <= 1:
        retourner arr
    milieu = longueur(arr) // 2
    gauche = tri_fusion(arr[:milieu])
    droite = tri_fusion(arr[milieu:])
    retourner fusionner(gauche, droite)


def partitionner(arr, debut, fin):
    """Partition Lomuto autour du pivot arr[fin]."""
    pivot = arr[fin]
    i = debut - 1
    pour j dans intervalle(debut, fin):
        si arr[j] <= pivot:
            i += 1
            arr[i], arr[j] = arr[j], arr[i]
    arr[i + 1], arr[fin] = arr[fin], arr[i + 1]
    retourner i + 1


def tri_rapide(valeurs):
    """Tri rapide récursif en place, O(n log n) en moyenne."""
    arr = liste(valeurs)
    _rapide(arr, 0, longueur(arr) - 1)
    retourner arr


def _rapide(arr, debut, fin):
    si debut < fin:
        pivot = partitionner(arr, debut, fin)
        _rapide(arr, debut, pivot - 1)
        _rapide(arr, pivot + 1, fin)
