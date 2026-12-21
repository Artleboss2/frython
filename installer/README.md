# Installateur Windows de Frython

Ce dossier contient tout ce qu'il faut pour produire deux vrais fichiers `.exe` :

- `frython.exe` : le langage natif autonome (pas besoin de Python). Écrit en Rust dans `natif/`, compilé avec `cargo build --release`.
- `Frython-Setup-<version>.exe` : l'installateur Windows personnalisé, construit avec Inno Setup 6.6+ depuis `installer/frython.iss`.

## Interface personnalisée (Frython 2.2)

L'installateur n'utilise pas l'apparence par défaut d'Inno Setup :

- **Thème sombre moderne** : `WizardStyle=modern dark includetitlebar`, fond dégradé bleu nuit avec halos, grille, code français en filigrane et logo Frython (`assets/fond.png`).
- **Page d'accueil sur mesure** : titre Frython 2.4.0, texte français et liste des points forts (palier entier, threads sans GIL, modules natifs, paquets, sans droits administrateur).
- **Page d'options sur mesure** : cases à cocher et descriptions (PATH, association `.fy`, raccourci Bureau), reliées aux tâches d'installation via `WizardSelectTasks`.
- **Pages intégrées personnalisées** : textes et boutons adaptés (licence MIT, dossier d'installation, installation en cours, fin « Frython est prêt ! »).
- **Pages par défaut supprimées** : page des tâches standard et page de récapitulatif remplacées ; aucune image générique d'Inno Setup (`WizardImageFile=` et `WizardSmallImageFile=` vides).
- **Contenu livré** : `frython.exe`, `fryfri.exe`, icône, README, documentation, llms.txt, licence, exemples `.fy` et paquet d'exemple `bibliotheque/statistiques`.

Les visuels sont générés par :

```powershell
python installer\generer_assets.py
```

## Ce que fait l'installateur

- Installe `frython.exe` et `fryfri.exe` dans `%LOCALAPPDATA%\Programs\Frython` (pas besoin des droits administrateur).
- Ajoute ce dossier au `PATH` de l'utilisateur : la commande `frython` marche dans tout terminal.
- Associe les fichiers `.fy` à Frython (double-clic = exécution du programme).
- Ajoute des raccourcis au menu Démarrer (console REPL, exemples, documentation).
- Copie les exemples, la documentation, `llms.txt`, la licence et le paquet d'exemple `statistiques` (importable directement avec `importer statistiques`).
- Tout est retiré proprement à la désinstallation (dossier et entrée PATH).

## Construire sur Windows

Prérequis :

- [Rust](https://rustup.rs) (stable) avec les outils de compilation Visual Studio (Build Tools C++) ;
- [Inno Setup 6.6 ou plus récent](https://jrsoftware.org/isinfo.php) (`winget install -e --id JRSoftware.InnoSetup`) ;
- Python avec Pillow pour régénérer les visuels (`pip install pillow`), facultatif car `installer/assets/fond.png` est déjà fourni.

Puis, depuis la racine du dépôt :

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

Résultat :

- `installer\build\dist\frython.exe`
- `installer\build\dist\fryfri.exe`
- `installer\output\Frython-Setup-<version>.exe`

Options du script :

- `-Version 2.4.0` : force le numéro de version (sinon il est lu dans `frython\__init__.py`).
- `-SkipInstaller` : construit seulement `frython.exe`.
- `-SkipExe` : construit seulement l'installateur (il faut déjà `installer\build\dist\frython.exe` et `installer\build\dist\fryfri.exe`, à mettre à jour après une modification du Rust).

Test silencieux :

```powershell
.\installer\output\Frython-Setup-2.4.0.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /MERGETASKS="!addtopath,!associate,!desktopicon" /DIR="$env:TEMP\frython_test"
& "$env:TEMP\frython_test\frython.exe" --version
& "$env:TEMP\frython_test\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

## Automatisation

Le workflow `.github/workflows/installer.yml` installe Rust et Inno Setup sur `windows-latest`, construit les deux `.exe` à chaque tag `v*` ou manuellement, teste `frython.exe` et publie les fichiers en artefacts.
