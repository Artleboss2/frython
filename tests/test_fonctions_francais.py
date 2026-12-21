"""Tests de couverture des noms français (379 éléments de référence)."""

import importlib.util
import os
import sys
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RACINE))

from frython.transpileur import transpiler, MOTS_CLES_VERS_PYTHON


def charger_verificateur():
    chemin = RACINE / "outils" / "verifier_fonctions_francais.py"
    spec = importlib.util.spec_from_file_location("verifier_fonctions_francais", chemin)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class TestsFonctionsFrancaises(unittest.TestCase):
    def test_couverture_complete_des_379_elements(self):
        verificateur = charger_verificateur()
        resultats, manquants = verificateur.verifier(RACINE)
        self.assertEqual(len(resultats), 379)
        self.assertEqual(manquants, [])

    def test_chaque_methode_francaise_se_traduit(self):
        verificateur = charger_verificateur()
        erreurs = []
        for item in verificateur.LISTE_REFERENCE.splitlines():
            item = item.strip()
            if "." not in item:
                continue
            _, methode = item.split(".", 1)
            fr = verificateur.french_of(item)
            sortie = transpiler(f"x.{fr}()")
            if f".{methode}(" not in sortie:
                erreurs.append((item, fr, sortie))
        self.assertEqual(erreurs, [])

    def test_chaque_fonction_francaise_se_traduit(self):
        verificateur = charger_verificateur()
        manquantes = []
        for item in verificateur.LISTE_REFERENCE.splitlines():
            item = item.strip()
            if item not in verificateur.FONCTIONS:
                continue
            fr = verificateur.FONCTIONS[item].split(" ")[0]
            if fr not in MOTS_CLES_VERS_PYTHON:
                manquantes.append((item, fr))
        self.assertEqual(manquantes, [])

    def test_mots_cles_match_et_case_en_francais(self):
        source = (
            "x = 1\n"
            "correspondre x:\n"
            "    cas 1:\n"
            "        afficher('un')\n"
            "    cas _:\n"
            "        afficher('autre')\n"
        )
        code = transpiler(source)
        self.assertIn("match x:", code)
        self.assertIn("case 1:", code)
        self.assertIn("case _:", code)
        env = {}
        exec(code, env)
        self.assertIn("print", code)

    def test_programme_francais_execute_en_python(self):
        source = (
            "o = octets('abc', 'utf-8')\n"
            "affirmer o.hexadecimal() == '616263'\n"
            "affirmer o.supprimer_prefixe(octets('a', 'utf-8')) == octets('bc', 'utf-8')\n"
            "t = tableau_octets([1, 2])\n"
            "t.ajouter(3)\n"
            "affirmer t.extraire() == 3\n"
            "e = ensemble([1, 2])\n"
            "e.ajouter_ensemble(3)\n"
            "affirmer e.est_disjoint(ensemble([9]))\n"
            "affirmer (5).compter_bits() == 2\n"
            "affirmer entier.depuis_octets(octets([1, 0]), 'big') == 256\n"
            "affirmer (5).vers_octets(2, 'big') == octets([0, 5])\n"
            "affirmer (5).rapport_entier() == (5, 1)\n"
            "affirmer decimal.depuis_hexadecimal('0x1.8p+0') == 1.5\n"
            "affirmer 'a-b-c'.diviser_droite('-', 1) == ['a-b', 'c']\n"
            "affirmer '  a b '.diviser(None, 0) == ['a b ']\n"
            "affirmer '  a b '.diviser(None, 1) == ['a', 'b ']\n"
            "table = octets.creer_table(octets('ab', 'utf-8'), octets('xy', 'utf-8'))\n"
            "affirmer longueur(table) == 256\n"
            "affirmer octets('abc', 'utf-8').traduire(table) == octets('xyc', 'utf-8')\n"
            "affirmer octets('abc', 'utf-8').traduire(table, octets('b', 'utf-8')) == octets('xc', 'utf-8')\n"
            "affirmer tranche(1, 5, 2).indices(10) == (1, 5, 2)\n"
            "dictionnaire_resultat = dictionnaire.depuis_cles(['x'], 7)\n"
            "affirmer dictionnaire_resultat == {'x': 7}\n"
            "affirmer type.ordre_resolution(entier)[0] is int\n"
        )
        env = {}
        exec(transpiler(source), env)


if __name__ == "__main__":
    unittest.main()
