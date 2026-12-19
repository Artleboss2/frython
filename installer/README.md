# Installateur Windows de Frython

Ce dossier contient tout ce qu'il faut pour produire deux vrais fichiers `.exe` :

- `frython.exe` : le langage natif autonome (pas besoin de Python). Écrit en Rust dans `natif/`, compilé avec `cargo build --release`.
- `Frython-Setup-<version>.exe` : l'installateur Windows, construit avec Inno Setup depuis `installer/frython.iss`.

## Ce que fait l'installateur

- Installe `frython.exe` dans `%LOCALAPPDATA%\Programs\Frython` (pas besoin des droits administrateur).
- Ajoute ce dossier au `PATH` de l'utilisateur : la commande `frython` marche dans tout terminal.
- Associe les fichiers `.fy` à Frython (double-clic = exécution du programme).
- Ajoute des raccourcis au menu Démarrer (console REPL, exemples, documentation).
- Copie les exemples, la documentation et la licence.
- Tout est retiré proprement à la désinstallation.

## Construire sur Windows

Prérequis :

- [Rust](https://rustup.rs) (stable) avec les outils de compilation Visual Studio (Build Tools C++) ;
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install -e --id JRSoftware.InnoSetup`).

Puis, depuis la racine du dépôt :

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

Résultat :

- `installer\build\dist\frython.exe`
- `installer\output\Frython-Setup-<version>.exe`

Options du script :

- `-Version 2.0.0` : force le numéro de version (sinon il est lu dans `frython\__init__.py`).
- `-SkipInstaller` : construit seulement `frython.exe`.
- `-SkipExe` : construit seulement l'installateur (il faut déjà `installer\build\dist\frython.exe`).

## Automatisation

Le workflow `.github/workflows/installer.yml` installe Rust et Inno Setup sur `windows-latest`, construit les deux `.exe` à chaque tag `v*` ou manuellement, teste `frython.exe` et publie les fichiers en artefacts.
