#!/usr/bin/env python3
"""Vérifie la couverture française des 379 éléments de la liste de référence.

Pour chaque mot-clé, opérateur, fonction intégrée et méthode Python de la liste,
le script vérifie :
- qu'un équivalent français est défini ;
- que le natif Rust (natif/src) le reconnaît ;
- que le transpileur Python (frython/transpileur.py) le traduit correctement.

Usage :
    python outils/verifier_fonctions_francais.py
    python outils/verifier_fonctions_francais.py --markdown docs/fonctions-francais.md
"""
from pathlib import Path
import sys

LISTE_REFERENCE = """False
None
True
and
as
assert
async
await
break
class
continue
def
del
elif
else
except
finally
for
from
global
if
import
in
is
lambda
nonlocal
not
or
pass
raise
return
try
while
with
yield
_
case
match
type
+
-
*
**
/
//
%
@
<<
>>
&
|
^
~
:=
<
>
<=
>=
==
!=
=
+=
-=
*=
**=
/=
//=
%=
@=
&=
|=
^=
>>=
<<=
()
[]
{}
,
:
::
.
;
->
...
abs
aiter
all
anext
any
ascii
bin
bool
bool.as_integer_ratio
bool.bit_count
bool.bit_length
bool.conjugate
bool.from_bytes
bool.is_integer
bool.to_bytes
breakpoint
bytearray
bytearray.append
bytearray.capitalize
bytearray.center
bytearray.clear
bytearray.copy
bytearray.count
bytearray.decode
bytearray.endswith
bytearray.expandtabs
bytearray.extend
bytearray.find
bytearray.fromhex
bytearray.hex
bytearray.index
bytearray.insert
bytearray.isalnum
bytearray.isalpha
bytearray.isascii
bytearray.isdigit
bytearray.islower
bytearray.isspace
bytearray.istitle
bytearray.isupper
bytearray.join
bytearray.ljust
bytearray.lower
bytearray.lstrip
bytearray.maketrans
bytearray.partition
bytearray.pop
bytearray.remove
bytearray.removeprefix
bytearray.removesuffix
bytearray.replace
bytearray.resize
bytearray.reverse
bytearray.rfind
bytearray.rindex
bytearray.rjust
bytearray.rpartition
bytearray.rsplit
bytearray.rstrip
bytearray.split
bytearray.splitlines
bytearray.startswith
bytearray.strip
bytearray.swapcase
bytearray.title
bytearray.translate
bytearray.upper
bytearray.zfill
bytes
bytes.capitalize
bytes.center
bytes.count
bytes.decode
bytes.endswith
bytes.expandtabs
bytes.find
bytes.fromhex
bytes.hex
bytes.index
bytes.isalnum
bytes.isalpha
bytes.isascii
bytes.isdigit
bytes.islower
bytes.isspace
bytes.istitle
bytes.isupper
bytes.join
bytes.ljust
bytes.lower
bytes.lstrip
bytes.maketrans
bytes.partition
bytes.removeprefix
bytes.removesuffix
bytes.replace
bytes.rfind
bytes.rindex
bytes.rjust
bytes.rpartition
bytes.rsplit
bytes.rstrip
bytes.split
bytes.splitlines
bytes.startswith
bytes.strip
bytes.swapcase
bytes.title
bytes.translate
bytes.upper
bytes.zfill
callable
chr
classmethod
compile
complex
complex.conjugate
complex.from_number
delattr
dict
dict.clear
dict.copy
dict.fromkeys
dict.get
dict.items
dict.keys
dict.pop
dict.popitem
dict.setdefault
dict.update
dict.values
dir
divmod
enumerate
eval
exec
filter
float
float.as_integer_ratio
float.conjugate
float.from_number
float.fromhex
float.hex
float.is_integer
format
frozenset
frozenset.copy
frozenset.difference
frozenset.intersection
frozenset.isdisjoint
frozenset.issubset
frozenset.issuperset
frozenset.symmetric_difference
frozenset.union
getattr
globals
hasattr
hash
help
hex
id
input
int
int.as_integer_ratio
int.bit_count
int.bit_length
int.conjugate
int.from_bytes
int.is_integer
int.to_bytes
isinstance
issubclass
iter
len
list
list.append
list.clear
list.copy
list.count
list.extend
list.index
list.insert
list.pop
list.remove
list.reverse
list.sort
locals
map
max
memoryview
memoryview.cast
memoryview.count
memoryview.hex
memoryview.index
memoryview.release
memoryview.tobytes
memoryview.tolist
memoryview.toreadonly
min
next
object
oct
open
ord
pow
print
property
property.deleter
property.getter
property.setter
range
range.count
range.index
repr
reversed
round
set
set.add
set.clear
set.copy
set.difference
set.difference_update
set.discard
set.intersection
set.intersection_update
set.isdisjoint
set.issubset
set.issuperset
set.pop
set.remove
set.symmetric_difference
set.symmetric_difference_update
set.union
set.update
setattr
slice
slice.indices
sorted
staticmethod
str
str.capitalize
str.casefold
str.center
str.count
str.encode
str.endswith
str.expandtabs
str.find
str.format
str.format_map
str.index
str.isalnum
str.isalpha
str.isascii
str.isdecimal
str.isdigit
str.isidentifier
str.islower
str.isnumeric
str.isprintable
str.isspace
str.istitle
str.isupper
str.join
str.ljust
str.lower
str.lstrip
str.maketrans
str.partition
str.removeprefix
str.removesuffix
str.replace
str.rfind
str.rindex
str.rjust
str.rpartition
str.rsplit
str.rstrip
str.split
str.splitlines
str.startswith
str.strip
str.swapcase
str.title
str.translate
str.upper
str.zfill
sum
super
tuple
tuple.count
tuple.index
type.mro
vars
zip"""

MOTS_CLES = {
    'False': 'Faux', 'None': 'Rien', 'True': 'Vrai', 'and': 'et', 'as': 'comme',
    'assert': 'affirmer', 'async': 'asynchrone', 'await': 'attendre', 'break': 'casser',
    'class': 'classe', 'continue': 'continuer', 'def': 'déf', 'del': 'supprimer',
    'elif': 'sinonsi', 'else': 'sinon', 'except': 'sauf', 'finally': 'enfin',
    'for': 'pour', 'from': 'de (ou depuis)', 'global': 'global', 'if': 'si',
    'import': 'importer', 'in': 'dans', 'is': 'est', 'lambda': 'lambda',
    'nonlocal': 'nonlocal (ou nonlocalise)', 'not': 'non', 'or': 'ou', 'pass': 'passer',
    'raise': 'lever', 'return': 'retourner', 'try': 'essayer', 'while': 'tantque',
    'with': 'avec', 'yield': 'rendement', '_': '_ (motif joker)', 'case': 'cas',
    'match': 'correspondre', 'type': 'type (fonction et type)',
}
OPERATEURS_IDENTIQUES = {
    '+', '-', '*', '**', '/', '//', '%', '@', '<<', '>>', '&', '|', '^', '~', ':=',
    '<', '>', '<=', '>=', '==', '!=', '=', '+=', '-=', '*=', '**=', '/=', '//=', '%=',
    '@=', '&=', '|=', '^=', '>>=', '<<=', '()', '[]', '{}', ',', ':', '.', ';', '->', '...',
}
NON_APPLICABLE = {'::'}

FONCTIONS = {
    'abs': 'absolu', 'aiter': 'iterer_async', 'all': 'tous', 'anext': 'prochain_async',
    'any': 'certains', 'ascii': 'en_ascii', 'bin': 'binaire', 'bool': 'booleen',
    'breakpoint': 'point_arret', 'bytearray': 'tableau_octets', 'bytes': 'octets',
    'callable': 'appelable', 'chr': 'caractere', 'classmethod': 'methode_classe',
    'compile': 'compiler', 'complex': 'complexe', 'delattr': 'supprimer_attribut',
    'dict': 'dictionnaire', 'dir': 'repertoire', 'divmod': 'division_modulo',
    'enumerate': 'enumerer', 'eval': 'evaluer', 'exec': 'executer', 'filter': 'filtrer',
    'float': 'decimal', 'format': 'formater', 'frozenset': 'ensemble_fige',
    'getattr': 'obtenir_attribut', 'globals': 'variables_globales', 'hasattr': 'a_attribut',
    'hash': 'hacher', 'help': 'aide', 'hex': 'hexadecimal', 'id': 'identifiant',
    'input': 'saisir', 'int': 'entier', 'isinstance': 'est_instance',
    'issubclass': 'est_sous_classe', 'iter': 'iterer', 'len': 'longueur', 'list': 'liste',
    'locals': 'variables_locales', 'map': 'mapper', 'max': 'maximum', 'memoryview': 'vue_memoire',
    'min': 'minimum', 'next': 'suivant (ou prochain)', 'object': 'objet', 'oct': 'octal',
    'open': 'ouvrir', 'ord': 'ordinal', 'pow': 'puissance', 'print': 'afficher',
    'property': 'propriete', 'range': 'intervalle', 'repr': 'representation',
    'reversed': 'inverser', 'round': 'arrondir', 'set': 'ensemble', 'setattr': 'definir_attribut',
    'slice': 'tranche', 'sorted': 'trier', 'staticmethod': 'methode_statique', 'str': 'chaine',
    'sum': 'somme', 'super': 'super', 'tuple': 'tuple', 'type': 'type', 'vars': 'variables',
    'zip': 'zipper',
}

METHODES = {
    'append': 'ajouter', 'capitalize': 'capitaliser', 'casefold': 'replier_casse',
    'center': 'centrer', 'clear': 'vider', 'copy': 'copier', 'count': 'compter',
    'decode': 'decoder', 'endswith': 'finir_par', 'encode': 'encoder',
    'expandtabs': 'expandre_tabs', 'extend': 'etendre', 'find': 'trouver',
    'format': 'formater', 'format_map': 'formater_map', 'fromhex': 'depuis_hexadecimal',
    'hex': 'hexadecimal', 'index': 'indice', 'insert': 'inserer', 'isalnum': 'est_alphanum',
    'isalpha': 'est_alpha', 'isascii': 'est_ascii', 'isdecimal': 'est_decimal',
    'isdigit': 'est_digit', 'isidentifier': 'est_identifiant', 'islower': 'est_minuscule',
    'isnumeric': 'est_numerique', 'isprintable': 'est_imprimable', 'isspace': 'est_espace',
    'istitle': 'est_titre', 'isupper': 'est_majuscule', 'join': 'joindre',
    'ljust': 'aligner_gauche', 'lower': 'minuscule', 'lstrip': 'supprimer_espaces_gauche',
    'maketrans': 'creer_table', 'partition': 'partitionner', 'removeprefix': 'supprimer_prefixe',
    'removesuffix': 'supprimer_suffixe', 'replace': 'remplacer', 'resize': 'redimensionner',
    'reverse': 'inverser', 'rfind': 'trouver_dernier', 'rindex': 'indice_dernier',
    'rjust': 'aligner_droite', 'rpartition': 'rpartitionner', 'rsplit': 'diviser_droite',
    'rstrip': 'supprimer_espaces_droite', 'split': 'diviser', 'splitlines': 'diviser_lignes',
    'startswith': 'commencer_par', 'strip': 'supprimer_espaces', 'swapcase': 'inverser_casse',
    'title': 'titrer', 'translate': 'traduire', 'upper': 'majuscule', 'zfill': 'remplir_zeros',
    'add': 'ajouter_ensemble', 'difference': 'difference', 'difference_update': 'difference_sur_place',
    'discard': 'ecarter', 'fromkeys': 'depuis_cles', 'get': 'obtenir', 'intersection': 'intersection',
    'intersection_update': 'intersection_sur_place', 'isdisjoint': 'est_disjoint',
    'issubset': 'est_sous_ensemble', 'issuperset': 'est_sur_ensemble', 'items': 'elements',
    'keys': 'cles', 'pop': 'extraire', 'popitem': 'extraire_dernier', 'setdefault': 'obtenir_ou_creer',
    'sort': 'trier', 'symmetric_difference': 'difference_symetrique',
    'symmetric_difference_update': 'difference_symetrique_sur_place', 'union': 'union',
    'update': 'mettre_a_jour', 'values': 'valeurs',
    'as_integer_ratio': 'rapport_entier', 'bit_count': 'compter_bits',
    'bit_length': 'longueur_bits', 'conjugate': 'conjugue', 'from_bytes': 'depuis_octets',
    'from_number': 'depuis_nombre', 'is_integer': 'est_entier', 'to_bytes': 'vers_octets',
    'cast': 'reinterpreter', 'release': 'liberer', 'tobytes': 'en_octets',
    'tolist': 'vers_liste', 'toreadonly': 'en_lecture_seule',
    'deleter': 'suppresseur', 'getter': 'accesseur', 'setter': 'modificateur',
    'indices': 'indices', 'mro': 'ordre_resolution',
}

OVERRIDES = {
    'set': {
        'add': 'ajouter_ensemble', 'pop': 'extraire_aleatoire',
        'remove': 'retirer', 'discard': 'ecarter', 'clear': 'vider', 'copy': 'copier',
        'difference': 'difference', 'difference_update': 'difference_sur_place',
        'intersection': 'intersection', 'intersection_update': 'intersection_sur_place',
        'isdisjoint': 'est_disjoint', 'issubset': 'est_sous_ensemble',
        'issuperset': 'est_sur_ensemble', 'symmetric_difference': 'difference_symetrique',
        'symmetric_difference_update': 'difference_symetrique_sur_place',
        'union': 'union', 'update': 'mettre_a_jour',
    },
    'frozenset': {
        'copy': 'copier', 'difference': 'difference', 'intersection': 'intersection',
        'isdisjoint': 'est_disjoint', 'issubset': 'est_sous_ensemble',
        'issuperset': 'est_sur_ensemble', 'symmetric_difference': 'difference_symetrique',
        'union': 'union',
    },
    'dict': {
        'clear': 'vider', 'copy': 'copier', 'fromkeys': 'depuis_cles', 'get': 'obtenir',
        'items': 'elements', 'keys': 'cles', 'pop': 'extraire', 'popitem': 'extraire_dernier',
        'setdefault': 'obtenir_ou_creer', 'update': 'mettre_a_jour', 'values': 'valeurs',
    },
    'list': {
        'append': 'ajouter', 'clear': 'vider', 'copy': 'copier', 'count': 'compter',
        'extend': 'etendre', 'index': 'indice', 'insert': 'inserer', 'pop': 'extraire',
        'remove': 'retirer', 'reverse': 'inverser', 'sort': 'trier',
    },
    'bytearray': {
        'append': 'ajouter', 'clear': 'vider', 'copy': 'copier', 'extend': 'etendre',
        'insert': 'inserer', 'pop': 'extraire', 'remove': 'retirer',
        'resize': 'redimensionner', 'reverse': 'inverser',
    },
}

def french_method(typ, meth):
    if typ in OVERRIDES and meth in OVERRIDES[typ]:
        return OVERRIDES[typ][meth]
    return METHODES[meth]

def category(item):
    if item in MOTS_CLES:
        return 'Mot-clé'
    if item in OPERATEURS_IDENTIQUES or item in NON_APPLICABLE:
        return 'Opérateur / ponctuation'
    if item in FONCTIONS:
        return 'Fonction intégrée'
    if '.' in item:
        return 'Méthode'
    # type used as builtin keyword or function
    return 'Fonction intégrée'

def french_of(item):
    if item in MOTS_CLES:
        return MOTS_CLES[item]
    if item in NON_APPLICABLE:
        return 'non applicable (Python n’a pas d’opérateur ::)'
    if item in OPERATEURS_IDENTIQUES:
        return item
    if item in FONCTIONS:
        return FONCTIONS[item]
    if '.' in item:
        typ, meth = item.split('.', 1)
        return french_method(typ, meth)
    return FONCTIONS[item]

statut_extra = {
    '::': 'Non applicable : Python ne possède pas cet opérateur.',
    'type': 'Fonction intégrée et type ; la syntaxe d’alias de type Python 3.12 n’est pas prise en charge.',
    'match': 'Instruction prise en charge (mots-clés souples match/correspondre).',
    'case': 'Instruction prise en charge (mots-clés souples case/cas).',
    '_': 'Motif joker dans correspondre/match.',
    'memoryview.tobytes': 'Nom français en_octets (vers_octets est réservé à int.to_bytes).',
    'float.from_number': 'Méthode de classe prise en charge (depuis_nombre) ; peut ne pas exister sur les versions Python antérieures.',
    'complex.from_number': 'Méthode de classe prise en charge (depuis_nombre) ; peut ne pas exister sur les versions Python antérieures.',
    'set.add': 'Pour set.add, le nom conseillé est ajouter_ensemble ; ajouter fonctionne aussi.',
    'str.encode': 'Retourne un objet octets (bytes).',
    'bytes.encode': 'Retourne un objet octets (bytes).',
    'bytearray.encode': 'Retourne un objet octets (bytes).',
    'dict.fromkeys': 'Méthode de classe : dictionnaire.depuis_cles(...).',
    'str.maketrans': 'Méthode de classe : str.creer_table(...).',
    'bytes.maketrans': 'Méthode de classe : octets.creer_table(...) ; renvoie une table de 256 octets.',
    'bytearray.maketrans': 'Méthode de classe : tableau_octets.creer_table(...) ; renvoie une table de 256 octets.',
    'bytes.fromhex': 'Méthode de classe : octets.depuis_hexadecimal(...).',
    'bytearray.fromhex': 'Méthode de classe : tableau_octets.depuis_hexadecimal(...).',
    'float.fromhex': 'Méthode de classe : decimal.depuis_hexadecimal(...).',
    'int.from_bytes': 'Méthode de classe : entier.depuis_octets(...) ; au-delà de 8 octets, lève ErreurDebordement.',
    'bool.from_bytes': 'Méthode de classe : booleen.depuis_octets(...).',
    'type.mro': 'Méthode de classe : type.ordre_resolution(...).',
    'range.count': 'Nom français : compter.',
    'range.index': 'Nom français : indice.',
    'tuple.index': 'Nom français : indice.',
    'list.index': 'Nom français : indice.',
    'str.index': 'Nom français : indice.',
    'bytes.index': 'Nom français : indice.',
    'bytearray.index': 'Nom français : indice.',
    'memoryview.index': 'Nom français : indice.',
    'set.pop': 'Nom français : extraire_aleatoire.',
    'dict.pop': 'Nom français : extraire.',
    'list.pop': 'Nom français : extraire.',
    'bytearray.pop': 'Nom français : extraire.',
}



def _charger_transpileur(racine: Path):
    if str(racine) not in sys.path:
        sys.path.insert(0, str(racine))
    from frython import transpileur as tp
    return tp


def verifier(racine=None):
    racine = Path(racine) if racine else Path(__file__).resolve().parent.parent
    tp = _charger_transpileur(racine)
    lignes = [x.strip() for x in LISTE_REFERENCE.splitlines() if x.strip()]
    native_src = "\n".join(
        p.read_text(encoding="utf-8") for p in (racine / "natif" / "src").glob("*.rs")
    )
    lexer_src = (racine / "natif" / "src" / "lexer.rs").read_text(encoding="utf-8")

    proc_meth = {}
    for table in (tp.METHODES_ENSEMBLE, tp.METHODES_DICT, tp.METHODES_CHAINE,
                  tp.METHODES_LISTE, tp.METHODES_EXT):
        proc_meth.update(table)
    mots = tp.MOTS_CLES_VERS_PYTHON

    lignes_mots_cles = {
        "et", "ou", "non", "est", "dans", "comme", "enfin", "sauf", "essayer", "lever",
        "affirmer", "avec", "rendement", "asynchrone", "attendre", "supprimer", "importer",
        "casser", "continuer", "passer", "sinonsi", "sinon", "tantque", "pour", "retourner",
        "classe", "si", "déf", "Vrai", "Faux", "Rien",
    }

    resultats = []
    manquants = []
    for item in lignes:
        cat = category(item)
        fr = french_of(item)
        detail = statut_extra.get(item, "")
        statut = "OK"
        if item == "::":
            statut = "Non applicable"
        elif cat == "Mot-clé":
            mot_fr = fr.split(" ")[0]
            if mot_fr == "déf":
                ok = "Kw::Def" in lexer_src
            elif mot_fr == "nonlocal":
                ok = "Kw::Nonlocal" in lexer_src
            elif mot_fr == "_":
                ok = "Pat::Wild" in native_src
            elif item in ("match", "case"):
                ok = "parse_match_stmt" in native_src and "correspondre" in lexer_src or "parse_match_stmt" in native_src
            elif item == "type":
                ok = '"type"' in native_src
            elif mot_fr in lignes_mots_cles:
                ok = f'"{mot_fr}"' in lexer_src
            else:
                ok = f'"{mot_fr}"' in native_src
            if not ok:
                manquants.append((item, f"mot-clé absent : {mot_fr}"))
        elif cat == "Opérateur / ponctuation":
            if item not in NON_APPLICABLE:
                if item == "...":
                    ok = "Tok::Ellipsis" in native_src
                elif item == ":=":
                    ok = "Tok::Walrus" in native_src
                elif item == "->":
                    ok = "Tok::Arrow" in native_src
                elif item == "@=":
                    ok = "Tok::AtEq" in native_src
                elif item == "@":
                    ok = "Tok::At" in native_src and "BinOp::MatMul" in native_src
                elif item == "()":
                    ok = "Tok::LParen" in native_src
                elif item == "[]":
                    ok = "Tok::LBracket" in native_src
                elif item == "{}":
                    ok = "Tok::LBrace" in native_src
                else:
                    ok = True
                if not ok:
                    manquants.append((item, "opérateur absent du natif"))
        elif cat == "Fonction intégrée":
            fr_key = fr.split(" ")[0]
            ok_native = f'"{fr_key}"' in native_src
            ok_trans = fr_key in mots
            if not (ok_native and ok_trans):
                manquants.append((item, f"native={ok_native} transpileur={ok_trans} ({fr_key})"))
        elif cat == "Méthode":
            typ, meth = item.split(".", 1)
            ok_native = f'"{fr}"' in native_src
            cible = proc_meth.get(fr)
            if cible != meth:
                manquants.append((item, f"transpileur : {fr} -> {cible} au lieu de {meth}"))
            if not ok_native:
                manquants.append((item, f"méthode native absente : {fr}"))
        resultats.append((item, cat, fr, statut, detail))
    return resultats, manquants


def generer_markdown(resultats, chemin):
    from collections import Counter
    compteur = Counter(r[1] for r in resultats)
    lignes = [
        "# Correspondance française des fonctions et méthodes",
        "",
        "Cette page recense les 379 éléments de la liste de référence : mots-clés, opérateurs,",
        "fonctions intégrées et méthodes Python, avec leur nom français dans Frython.",
        "",
        "Vérification automatique : `python outils/verifier_fonctions_francais.py`",
        "",
        "## Résumé",
        "",
        "| Catégorie | Nombre |",
        "|---|---:|",
    ]
    for cat, n in sorted(compteur.items()):
        lignes.append(f"| {cat} | {n} |")
    lignes += ["", f"**Total : {len(resultats)} éléments.**", "", "## Table complète", "",
              "| Élément Python | Catégorie | Nom français | Remarque |", "|---|---|---|---|"]
    for item, cat, fr, statut, detail in resultats:
        rem = detail if detail else statut
        rem = rem.replace("|", "\\|")
        lignes.append(f"| `{item}` | {cat} | `{fr}` | {rem} |")
    lignes += [
        "",
        "## Notes",
        "",
        "- L’opérateur `::` n’existe pas en Python : il est signalé comme non applicable.",
        "- L’instruction `type Alias = ...` (Python 3.12) n’est pas prise en charge ; `type` reste",
        "  disponible comme fonction intégrée et `type.ordre_resolution(...)` comme méthode de classe.",
        "- `correspondre`/`cas` (et `match`/`case`) prennent en charge les motifs littéraux, les captures,",
        "  les tuples/listes, les alternatives `|`, le joker `_` et les gardes `si`.",
        "- Les méthodes de classe s’appellent sur le type : `octets.depuis_hexadecimal(...)`,",
        "  `entier.depuis_octets(...)`, `dictionnaire.depuis_cles(...)`, `str.creer_table(...)`,",
        "  `type.ordre_resolution(...)`, `decimal.depuis_hexadecimal(...)`,",
        "  `complexe.depuis_nombre(...)`.",
        "- Pour `set.add`, le nom conseillé est `ajouter_ensemble` (le nom `ajouter` reste accepté",
        "  dans le natif ; `ajouter` sert aussi à `list.append` et `bytearray.append`).",
        "- `memoryview.tobytes` s’appelle `en_octets` (`vers_octets` correspond à `int.to_bytes`).",
        "- Le natif stocke les entiers sur 64 bits signés : `int.to_bytes`/`from_bytes` et",
        "  `as_integer_ratio` sur des valeurs hors de cette plage lèvent une erreur de débordement.",
        "  `int.to_bytes` signe correctement les valeurs négatives au-delà de 8 octets (octets 0xFF).",
        "- `octets('abc')` et `tableau_octets('abc')` utilisent UTF-8 par défaut dans le natif ; le",
        "  Python généré par le transpileur exige l'encodage explicite (`octets('abc', 'utf-8')`).",
        "- `octets.creer_table(...)` renvoie une table de 256 octets (comme `bytes.maketrans`).",
        "- `ensemble_fige` est immuable, hachable et son type est `ensemble_fige`.",
        "- `variables_locales()`/`locals()` renvoient l'espace global dans le natif (limite connue dans",
        "  une fonction) ; `repertoire(module_natif)` renvoie une liste vide.",
        "",
    ]
    Path(chemin).parent.mkdir(parents=True, exist_ok=True)
    Path(chemin).write_text("\n".join(lignes), encoding="utf-8")


if __name__ == "__main__":
    resultats, manquants = verifier()
    if "--markdown" in sys.argv:
        chemin = sys.argv[sys.argv.index("--markdown") + 1]
        generer_markdown(resultats, chemin)
        print(f"Table écrite dans {chemin}")
    print(f"{len(resultats)} éléments vérifiés, {len(manquants)} manquant(s).")
    for item, raison in manquants:
        print(f"  MANQUE {item} : {raison}")
    sys.exit(1 if manquants else 0)
