# -*- mode: python ; coding: utf-8 -*-
"""
Spécification PyInstaller pour construire frython.exe (Windows).

Le code Frython est transpilé puis exécuté avec exec(). Les modules de la
bibliothèque standard sont donc importés à l'exécution : on les déclare tous
en imports cachés pour que les programmes .fy puissent faire `importer ...`.
"""

import importlib.util
import os
import re
import sys

from PyInstaller.utils.hooks import collect_submodules

PROJET = os.path.abspath(os.path.join(SPECPATH, '..'))
if PROJET not in sys.path:
    sys.path.insert(0, PROJET)

CHEMIN_INIT = os.path.join(PROJET, 'frython', '__init__.py')
with open(CHEMIN_INIT, 'r', encoding='utf-8') as fichier:
    resultat_version = re.search(r"__version__\s*=\s*'([^']+)'", fichier.read())
VERSION = resultat_version.group(1) if resultat_version else '0.0.0'

# Modules inutiles dans un exécutable de langage, ou impossibles à geler.
MODULES_EXCLUS = {
    '__phello__', 'antigravity', 'distutils', 'ensurepip', 'idlelib',
    'lib2to3', 'msilib', 'pydoc_data', 'site', 'test', 'this', 'tkinter',
    'turtle', 'turtledemo', '_tkinter',
}

hiddenimports = [
    'frython.interpreteur',
    'frython.transpileur',
    'frython.traducteur',
]

for nom in sorted(getattr(sys, 'stdlib_module_names', ())):
    if nom in MODULES_EXCLUS or nom.startswith('_'):
        continue
    try:
        spec_module = importlib.util.find_spec(nom)
    except (ImportError, ValueError):
        continue
    if spec_module is None:
        continue
    hiddenimports.append(nom)
    if spec_module.submodule_search_locations:
        hiddenimports.extend(collect_submodules(nom))

hiddenimports = sorted(set(hiddenimports))

version_info = None
if sys.platform == 'win32':
    from PyInstaller.utils.win32.versioninfo import (
        FixedFileInfo,
        StringFileInfo,
        StringStruct,
        StringTable,
        VarFileInfo,
        VarStruct,
        VSVersionInfo,
    )

    nombres = [int(n) for n in re.findall(r'\d+', VERSION)][:4]
    nombres += [0] * (4 - len(nombres))

    version_info = VSVersionInfo(
        ffi=FixedFileInfo(
            filevers=tuple(nombres),
            prodvers=tuple(nombres),
            mask=0x3F,
            flags=0x0,
            OS=0x40004,
            fileType=0x1,
            subtype=0x0,
            date=(0, 0),
        ),
        kids=[
            StringFileInfo([
                StringTable(
                    '040904B0',
                    [
                        StringStruct('CompanyName', 'La Communauté Frython'),
                        StringStruct('FileDescription', 'Frython — Python en français'),
                        StringStruct('FileVersion', VERSION),
                        StringStruct('InternalName', 'frython'),
                        StringStruct('LegalCopyright', 'MIT License'),
                        StringStruct('OriginalFilename', 'frython.exe'),
                        StringStruct('ProductName', 'Frython'),
                        StringStruct('ProductVersion', VERSION),
                    ],
                ),
            ]),
            VarFileInfo([VarStruct('Translation', [1033, 1200])]),
        ],
    )

a = Analysis(
    [os.path.join(SPECPATH, 'launcher.py')],
    pathex=[PROJET],
    binaries=[],
    datas=[],
    hiddenimports=hiddenimports,
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    noarchive=False,
)

pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name='frython',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=False,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=True,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
    icon=os.path.join(PROJET, 'assets', 'frython.ico'),
    version=version_info,
)
