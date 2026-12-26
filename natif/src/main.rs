//! Frython 2 — langage de programmation natif en français.

mod ast;
mod builtins;
mod crypto;
mod diagnostic;
mod ext_bytes;
mod ext_str;
mod extensions;
mod image;
mod interp;
mod intvm;
mod lexer;
mod parser;
mod regex;
mod resolver;
mod stdlib;
#[allow(dead_code)]
mod telechargement;
mod value;
mod vm;

use ast::Stmt;
use interp::Interpreter;
use parser::parse_source;
use std::cmp::Ordering;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use value::Value;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "Frython {version} — langage de programmation natif en français

UTILISATION :
  frython fichier.fy            Exécute un programme Frython
  frython -c \"afficher('Bonjour')\"  Exécute du code direct
  frython                       Lance la console interactive
  frython --mots-cles          Affiche les mots-clés et fonctions
  frython --install NOM        Installe un paquet du dépôt fryfri (télécharge fryfri.exe s'il manque, sans .fy)
  frython --ajouter-paquet D   Installe un paquet local (.fy ou dossier avec __init__.fy)
  frython --paquets            Liste les paquets installés et les chemins de recherche
  frython --retirer-paquet N   Désinstalle un paquet
  frython --update              Met à jour frython.exe et fryfri.exe depuis GitHub Releases
  frython --version             Affiche la version
  frython --aide                Affiche cette aide

Le langage est compilé en code natif (Rust), sans Python :
  si, sinonsi, sinon, tantque, pour ... dans, casser, continuer, passer
  déf, retourner, classe, soi, lambda, essayer, sauf, enfin, lever, affirmer
  importer, de ... importer, comme
  Vrai, Faux, Rien, et, ou, non, est, dans, non dans
  afficher, saisir, longueur, intervalle, liste, tuple, dictionnaire, ensemble,
  chaine, entier, decimal, booleen, type, trier, somme, maximum, minimum,
  mapper, filtrer, enumerer, zipper, ouvrir, arrondir, absolu, tous, aucun
  modules natifs : mathématiques/math, aleatoire/random, temps/time, systeme/sys,
    regex/re, empreintes/hashlib (SHA-256), fichiers/os, image (PPM),
    parallelisme/threading (threads natifs sans GIL)
  paquets : importez vos fichiers .fy et dossiers avec __init__.fy
    (dossier du script, dossier courant, FRYTHONPATH, ~/.frython/paquets)

Extensions de fichiers : .fy",
        version = VERSION
    );
}

fn print_keywords() {
    println!(
        "Mots-clés Frython :
  si / sinonsi / sinon      conditions
  tantque                   boucle conditionnelle
  pour ... dans ...         boucle sur un itérable
  casser / continuer / passer
  déf / retourner           fonctions
  classe / soi              classes et objets
  lambda                    fonction anonyme
  essayer / sauf / enfin / lever / affirmer
  importer / de ... importer / comme
  Vrai / Faux / Rien        valeurs spéciales
  et / ou / non / est / dans / non dans

Fonctions natives :
  afficher, saisir, longueur, intervalle, liste, tuple, dictionnaire, ensemble,
  chaine, repr, entier, decimal, booleen, type, enumerer, zipper, mapper, filtrer,
  trier, inverser, somme, maximum, minimum, absolu, arrondir, tous, aucun, certains,
  suivant, iter, ouvrir, aide, sortir, puissance, divmod, caractere, ordinal, super

Modules :
  mathématiques (math.racine_carree, cos, sin, log, pi, ...)
  aleatoire (aleatoire.aleatoire, entier, choisir, melanger, uniforme, graine)
  temps (temps.temps, dormir, chrono)
  systeme (systeme.arguments, systeme.sortir)
  regex / re (compiler, chercher, correspond, trouver_tous, remplacer, diviser)
  empreintes / hashlib (sha256, sha256_fichier)
  fichiers / os (parcourir, lister, existe, taille, nom, extension, lire_texte,
    ecrire_texte, creer_dossier, effacer, joindre, dossier_temporaire, dossier_personnel)
  image (charger, enregistrer, largeur, hauteur, niveaux_gris, flou, contours)
  parallelisme / threading (nb_coeurs, empreintes_fichiers, analyser_journal,
    traiter_images)
  Paquets : importer paquet, de paquet.module importer fonction, comme alias.
  Installez un paquet avec : frython --ajouter-paquet chemin"
    );
}

fn paquets_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".frython").join("paquets")
}

const MAX_FICHIERS_PAQUET: usize = 1000;

/// Vrai pour un lien symbolique ou un point de réparation Windows (jonction…).
fn est_lien_ou_reparse(meta: &std::fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}

/// Copie un dossier de paquet en refusant les liens symboliques et les
/// fichiers spéciaux (sécurité : rien ne doit sortir du dossier source).
fn copier_dossier(src: &Path, dst: &Path, compteur: &mut usize) -> Result<(), String> {
    std::fs::create_dir_all(dst)
        .map_err(|e| format!("impossible de créer « {} » : {}", dst.display(), e))?;
    let rd = std::fs::read_dir(src)
        .map_err(|e| format!("impossible de lire « {} » : {}", src.display(), e))?;
    for ent in rd {
        let ent = ent.map_err(|e| format!("lecture de « {} » impossible : {}", src.display(), e))?;
        let p = ent.path();
        let d = dst.join(ent.file_name());
        let meta = std::fs::symlink_metadata(&p)
            .map_err(|e| format!("impossible d'inspecter « {} » : {}", p.display(), e))?;
        if est_lien_ou_reparse(&meta) {
            return Err(format!(
                "lien symbolique ou jonction refusé dans le paquet : « {} »",
                p.display()
            ));
        }
        *compteur += 1;
        if *compteur > MAX_FICHIERS_PAQUET {
            return Err(format!(
                "le paquet contient trop de fichiers (limite : {})",
                MAX_FICHIERS_PAQUET
            ));
        }
        if meta.is_dir() {
            copier_dossier(&p, &d, compteur)?;
        } else if meta.is_file() {
            std::fs::copy(&p, &d)
                .map_err(|e| format!("copie de « {} » impossible : {}", p.display(), e))?;
        } else {
            return Err(format!("type de fichier refusé dans le paquet : « {} »", p.display()));
        }
    }
    Ok(())
}

fn ajouter_paquet(chemin: &str) -> Result<String, String> {
    let src = Path::new(chemin);
    let meta = match std::fs::symlink_metadata(src) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!("chemin introuvable : « {}", chemin));
        }
        Err(e) => return Err(format!("impossible d'inspecter « {} » : {}", chemin, e)),
    };
    if est_lien_ou_reparse(&meta) {
        return Err(format!("lien symbolique ou jonction refusé : « {}", chemin));
    }
    let dest_root = paquets_dir();
    std::fs::create_dir_all(&dest_root).map_err(|e| format!("impossible de créer « {} » : {}", dest_root.display(), e))?;
    if meta.is_dir() {
        let nom = src.file_name().and_then(|n| n.to_str()).ok_or("nom de dossier invalide")?.to_string();
        if !nom_paquet_valide(&nom) {
            return Err(format!("nom de paquet invalide : « {}", nom));
        }
        let a_init = src.join("__init__.fy").is_file();
        let a_principal = src.join(format!("{}.fy", nom)).is_file();
        if !a_init && !a_principal {
            return Err(format!(
                "le dossier « {} » doit contenir un fichier __init__.fy ou {}.fy",
                src.display(),
                nom
            ));
        }
        let dest = dest_root.join(&nom);
        if dest.exists() {
            std::fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
        }
        let mut compteur = 0;
        copier_dossier(src, &dest, &mut compteur)?;
        Ok(format!("Paquet « {} » installé dans {}", nom, dest.display()))
    } else if meta.is_file() {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "fy" {
            return Err("un paquet fichier doit avoir l'extension .fy".to_string());
        }
        let nom = src.file_stem().and_then(|n| n.to_str()).ok_or("nom de fichier invalide")?;
        if !nom_paquet_valide(nom) {
            return Err(format!("nom de paquet invalide : « {} »", nom));
        }
        let dest = dest_root.join(format!("{}.fy", nom));
        std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
        Ok(format!("Module « {} » installé dans {}", nom, dest.display()))
    } else {
        Err(format!("chemin introuvable : « {} »", chemin))
    }
}

fn lister_paquets() {
    println!("Chemins de recherche des paquets :");
    println!("  1. dossier du script et dossier courant");
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            println!("  2. {} (dossier « bibliotheque »)", d.display());
        }
    }
    if let Ok(fp) = std::env::var("FRYTHONPATH") {
        println!("  3. FRYTHONPATH = {}", fp);
    }
    let root = paquets_dir();
    println!("  4. {}", root.display());
    println!("Paquets installés :");
    let mut trouves = 0;
    if let Ok(rd) = std::fs::read_dir(&root) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let nom_dossier = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if p.join("__init__.fy").is_file()
                    || p.join(format!("{}.fy", nom_dossier)).is_file()
                {
                    println!("  - {} (paquet)", nom_dossier);
                    trouves += 1;
                }
            } else if p.extension().and_then(|e| e.to_str()) == Some("fy") {
                if let Some(n) = p.file_stem() {
                    println!("  - {} (module)", n.to_string_lossy());
                    trouves += 1;
                }
            }
        }
    }
    if trouves == 0 {
        println!("  (aucun)");
    }
}

fn run_source(interp: &mut Interpreter, source: &str, filename: &str) -> i32 {
    match interp.run(source, filename) {
        Ok(()) => 0,
        Err(msg) => {
            eprintln!("{}", msg);
            1
        }
    }
}

fn has_open_brackets(s: &str) -> bool {
    let mut depth = 0i32;
    let mut in_str: Option<char> = None;
    let mut escaped = false;
    for c in s.chars() {
        if let Some(q) = in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                in_str = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => in_str = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '#' => break,
            _ => {}
        }
    }
    depth > 0
}

fn repl(interp: &mut Interpreter) {
    println!("🐓 Frython {} — console interactive (tapez « quitter() » pour sortir)", VERSION);
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let mut buffer = String::new();
    let mut block_mode = false;
    loop {
        let prompt = if buffer.is_empty() { "🐓 >>> " } else { "...     " };
        print!("{}", prompt);
        let _ = std::io::stdout().flush();
        let Some(Ok(line)) = lines.next() else {
            println!();
            break;
        };
        if buffer.is_empty() {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            if matches!(t, "quitter()" | "quitter" | "sortir()" | "exit()") {
                println!("Au revoir! 👋");
                break;
            }
            if t.ends_with(':') {
                block_mode = true;
            }
        } else if block_mode && line.trim().is_empty() {
            // Fin du bloc saisi.
        } else {
            buffer.push('\n');
            buffer.push_str(&line);
            continue;
        }
        if block_mode && !line.trim().is_empty() && buffer.is_empty() {
            buffer.push_str(&line);
            continue;
        }
        if !block_mode {
            if buffer.is_empty() {
                buffer.push_str(&line);
            } else {
                buffer.push('\n');
                buffer.push_str(&line);
            }
            if has_open_brackets(&buffer) {
                continue;
            }
        }
        let source = std::mem::take(&mut buffer);
        block_mode = false;
        if source.trim().is_empty() {
            continue;
        }
        execute_repl_source(interp, &source);
    }
}

/// Un nom de paquet doit être un seul composant sûr (pas de chemin, de lecteur
/// Windows ni de flux de données), jamais `.` ni `..`.
fn nom_paquet_valide(nom: &str) -> bool {
    !nom.is_empty()
        && nom != "."
        && nom != ".."
        && !nom.contains("..")
        && !nom.ends_with('.')
        && !nom.ends_with(' ')
        && !nom.chars().any(|c| matches!(c, '/' | '\\' | ':' | '\0' | '*' | '?' | '"' | '<' | '>' | '|'))
}

/// Supprime un paquet installé uniquement s'il est un enfant direct du dossier
/// des paquets (après résolution des liens symboliques).
fn supprimer_cible_paquet(root: &std::path::Path, cible: &std::path::Path, est_dossier: bool) -> Result<(), String> {
    let racine = root.canonicalize().map_err(|e| e.to_string())?;
    let reelle = cible.canonicalize().map_err(|e| e.to_string())?;
    if reelle == racine || reelle.parent() != Some(racine.as_path()) {
        return Err("nom de paquet invalide".to_string());
    }
    if est_dossier {
        std::fs::remove_dir_all(&reelle).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(&reelle).map_err(|e| e.to_string())
    }
}

fn execute_repl_source(interp: &mut Interpreter, source: &str) {
    let stmts = match parse_source(source) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}", crate::diagnostic::formater_source(source, "<console>", &e));
            return;
        }
    };
    let globals = interp.globals.clone();
    let n = stmts.len();
    for (i, stmt) in stmts.iter().enumerate() {
        if i + 1 == n {
            if let Stmt::Expr(e) = stmt {
                match interp.eval(e, &globals) {
                    Ok(v) => {
                        if !matches!(v, Value::None) {
                            match interp.to_display(&v, true) {
                                Ok(s) => println!("{}", s),
                                Err(exc) => eprintln!(
                                    "{}",
                                    interp.format_exception_source(&exc, Some(source), Some("<console>"))
                                ),
                            }
                        }
                    }
                    Err(exc) => eprintln!(
                        "{}",
                        interp.format_exception_source(&exc, Some(source), Some("<console>"))
                    ),
                }
                continue;
            }
        }
        match interp.exec_block(std::slice::from_ref(stmt), &globals) {
            Ok(_) => {}
            Err(exc) => {
                eprintln!(
                    "{}",
                    interp.format_exception_source(&exc, Some(source), Some("<console>"))
                );
                break;
            }
        }
    }
}

/// Extrait le tag de version de la réponse JSON de l'API GitHub.
#[cfg_attr(not(windows), allow(dead_code))]
fn extraire_tag_release(json: &str) -> Option<String> {
    let cle = "\"tag_name\"";
    let pos = json.find(cle)?;
    let reste = &json[pos + cle.len()..];
    let debut = reste.find('"')? + 1;
    let apres = &reste[debut..];
    let fin = apres.find('"')?;
    Some(apres[..fin].to_string())
}

/// Compare deux versions numériques `majeur.mineur.patch`.
#[cfg_attr(not(windows), allow(dead_code))]
fn comparer_versions(a: &str, b: &str) -> Ordering {
    let decouper = |v: &str| -> Vec<u64> {
        v.trim().trim_start_matches(['v', 'V'])
            .split(|c: char| c == '.' || c == '-' || c == '+')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let va = decouper(a);
    let vb = decouper(b);
    for i in 0..va.len().max(vb.len()) {
        let x = va.get(i).copied().unwrap_or(0);
        let y = vb.get(i).copied().unwrap_or(0);
        if x != y {
            return x.cmp(&y);
        }
    }
    Ordering::Equal
}

/// Lit l'empreinte SHA-256 d'un fichier dans un contenu de type `sha256sum`.
#[cfg_attr(not(windows), allow(dead_code))]
fn extraire_empreinte(sommes: &str, nom_fichier: &str) -> Option<String> {
    for ligne in sommes.lines() {
        let mut parties = ligne.split_whitespace();
        let hash = parties.next()?;
        let fichier = parties.next().unwrap_or("").trim_start_matches('*');
        if fichier == nom_fichier
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
fn telecharger_fichier(url: &str, destination: &Path, taille_min: u64) -> Result<(), String> {
    let progres = telechargement::Progres::nouveau();
    let fini = Arc::new(AtomicBool::new(false));
    let afficheur = if std::io::stdout().is_terminal() {
        let progres_affiche = progres.clone();
        let fini_affiche = Arc::clone(&fini);
        Some(std::thread::spawn(move || {
            while !fini_affiche.load(AtomicOrdering::Relaxed) {
                print!("\r\x1b[2K  Téléchargement : {}   ", progres_affiche.resume());
                let _ = std::io::stdout().flush();
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
        }))
    } else {
        None
    };
    let resultat = telechargement::telecharger(
        url,
        destination,
        telechargement::Options::default(),
        &progres,
    );
    fini.store(true, AtomicOrdering::Relaxed);
    if let Some(affichage) = afficheur {
        let _ = affichage.join();
        print!("\r\x1b[2K");
        let _ = std::io::stdout().flush();
    }
    match resultat {
        Ok(res) => {
            if res.octets < taille_min {
                return Err("le fichier téléchargé est vide ou incomplet".to_string());
            }
            let secondes = progres.ecoule();
            println!(
                "  {} téléchargé : {} en {} ({})",
                destination.file_name().and_then(|n| n.to_str()).unwrap_or("fichier"),
                telechargement::taille_lisible(res.octets),
                telechargement::duree_lisible(secondes),
                telechargement::vitesse_lisible(res.octets as f64 / secondes)
            );
            Ok(())
        }
        Err(e) => Err(format!("téléchargement échoué : {}", e.message)),
    }
}

/// Installe un nouveau binaire à la place de `exe`, avec restauration en cas d'échec.
fn installer_binaire(exe: &Path, nouveau: &Path) -> Result<(), String> {
    installer_binaire_avec(exe, nouveau, &|de, vers| std::fs::rename(de, vers))
}

/// Même installation, avec une fonction de renommage injectable (tests du retour arrière).
fn installer_binaire_avec(
    exe: &Path,
    nouveau: &Path,
    renommer: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let ancien = PathBuf::from(format!("{}.old", exe.display()));
    let temporaire_local = PathBuf::from(format!("{}.new", exe.display()));
    let _ = std::fs::remove_file(&temporaire_local);
    if ancien.is_file() {
        let _ = std::fs::remove_file(&ancien);
    }
    let dossier_parent = exe
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    std::fs::copy(nouveau, &temporaire_local).map_err(|e| {
        format!(
            "impossible d'écrire dans {} : {} (droits insuffisants ?)",
            dossier_parent, e
        )
    })?;
    let ancien_present = exe.exists();
    if ancien_present {
        renommer(exe, &ancien).map_err(|e| {
            format!(
                "impossible de remplacer {} : {} (fermez les autres instances de Frython puis réessayez)",
                exe.display(),
                e
            )
        })?;
    }
    if let Err(e) = renommer(&temporaire_local, exe) {
        if ancien_present {
            let _ = renommer(&ancien, exe);
        }
        let _ = std::fs::remove_file(&temporaire_local);
        return Err(format!("impossible d'installer le nouveau binaire : {}", e));
    }
    Ok(())
}

/// Vérifie que le binaire téléchargé répond bien `<Nom> <derniere>`.
#[cfg_attr(not(windows), allow(dead_code))]
fn verifier_version_executable(nom: &str, nouveau: &Path, derniere: &str) -> Result<(), String> {
    let verif = Command::new(nouveau)
        .arg("--version")
        .output()
        .map_err(|e| format!("le binaire {} téléchargé ne démarre pas : {}", nom, e))?;
    let texte = String::from_utf8_lossy(&verif.stdout);
    if !verif.status.success() || !texte.contains(&format!("{} {}", nom, derniere)) {
        return Err(format!(
            "le binaire {} téléchargé ne correspond pas à la version {} (sortie : {})",
            nom,
            derniere,
            texte.trim()
        ));
    }
    Ok(())
}

/// Vérifie l'empreinte SHA-256 d'un fichier présent dans `sommes`.
#[cfg_attr(not(windows), allow(dead_code))]
fn verifier_sha256(nom: &str, fichier: &Path, sommes: &str) -> Result<(), String> {
    let attendu = extraire_empreinte(sommes, nom)
        .ok_or_else(|| format!("empreinte SHA-256 de {} absente de SHA256SUMS.txt", nom))?;
    let obtenu = crypto::sha256_file_hex(fichier)
        .map_err(|e| format!("calcul SHA-256 impossible : {}", e))?;
    if obtenu != attendu {
        return Err(format!(
            "empreinte SHA-256 incorrecte pour {} (attendu {}, obtenu {}) — téléchargement annulé",
            nom, attendu, obtenu
        ));
    }
    println!("Empreinte SHA-256 vérifiée pour {} : {}", nom, obtenu);
    Ok(())
}

/// Télécharge `SHA256SUMS.txt` depuis `base` et renvoie son contenu.
#[cfg_attr(not(windows), allow(dead_code))]
fn telecharger_sommes(
    base: &str,
    dossier: &Path,
    telecharger: &mut dyn FnMut(&str, &Path, u64) -> Result<(), String>,
) -> Result<String, String> {
    let sommes = dossier.join("SHA256SUMS.txt");
    telecharger(&format!("{}/SHA256SUMS.txt", base), &sommes, 32)?;
    std::fs::read_to_string(&sommes)
        .map_err(|e| format!("lecture de SHA256SUMS.txt impossible : {}", e))
}

/// Télécharge les fichiers d'une mise à jour, vérifie leur empreinte SHA-256 et leur version,
/// puis remplace `frython.exe` et `fryfri.exe`. Le téléchargement et la vérification de version sont injectables.
#[cfg_attr(not(windows), allow(dead_code))]
fn appliquer_mise_a_jour(
    exe: &Path,
    dossier: &Path,
    derniere: &str,
    telecharger: &mut dyn FnMut(&str, &Path, u64) -> Result<(), String>,
    verifier_version: &dyn Fn(&str, &Path, &str) -> Result<(), String>,
) -> Result<(), String> {
    let base = "https://github.com/Artleboss2/frython/releases/latest/download";
    let nouveau = dossier.join("frython.exe");
    let nouveau_fryfri = dossier.join("fryfri.exe");
    telecharger(&format!("{}/frython.exe", base), &nouveau, 100_000)?;
    let contenu = telecharger_sommes(base, dossier, telecharger)?;
    verifier_sha256("frython.exe", &nouveau, &contenu)?;
    telecharger(&format!("{}/fryfri.exe", base), &nouveau_fryfri, 100_000)?;
    verifier_sha256("fryfri.exe", &nouveau_fryfri, &contenu)?;
    verifier_version("Frython", &nouveau, derniere)?;
    verifier_version("Fryfri", &nouveau_fryfri, derniere)?;
    installer_binaire(&exe.with_file_name("fryfri.exe"), &nouveau_fryfri)?;
    installer_binaire(exe, &nouveau)
}

/// Supprime les restes d'une mise à jour précédente (`frython.exe.old`, `fryfri.exe.old`).
fn nettoyer_ancien_binaire() {
    if let Ok(exe) = std::env::current_exe() {
        let nom = if cfg!(windows) { "fryfri.exe" } else { "fryfri" };
        let mut chemins = vec![PathBuf::from(format!("{}.old", exe.display()))];
        if let Some(dossier) = exe.parent() {
            chemins.push(PathBuf::from(format!("{}.old", dossier.join(nom).display())));
        }
        for ancien in chemins {
            if ancien.is_file() {
                let _ = std::fs::remove_file(&ancien);
            }
        }
    }
}

#[cfg(not(windows))]
fn mettre_a_jour() -> Result<(), String> {
    Err("les binaires précompilés ne sont publiés que pour Windows ; mettez à jour depuis les sources : git pull, puis cargo build --release dans natif/".to_string())
}

#[cfg(windows)]
fn mettre_a_jour() -> Result<(), String> {
    println!("Recherche de la dernière version de Frython…");
    let octets = telechargement::recuperer_texte(
        "https://api.github.com/repos/Artleboss2/frython/releases/latest",
        2 * 1024 * 1024,
    )
    .map_err(|e| format!("impossible de joindre GitHub : {}", e.message))?;
    let json = String::from_utf8_lossy(&octets);
    let tag = extraire_tag_release(&json)
        .ok_or_else(|| "réponse GitHub inattendue (version introuvable)".to_string())?;
    let derniere = tag.trim().trim_start_matches(['v', 'V']).to_string();
    if comparer_versions(&derniere, VERSION) != Ordering::Greater {
        println!(
            "Frython {} est déjà à jour (dernière version publiée : {}).",
            VERSION, derniere
        );
        return Ok(());
    }
    println!(
        "Version {} disponible (actuelle : {}). Téléchargement de frython.exe et fryfri.exe…",
        derniere, VERSION
    );
    let exe = std::env::current_exe()
        .map_err(|e| format!("impossible de trouver le binaire courant : {}", e))?;
    let dossier = std::env::temp_dir().join(format!("frython-update-{}", std::process::id()));
    if dossier.exists() {
        let _ = std::fs::remove_dir_all(&dossier);
    }
    std::fs::create_dir_all(&dossier)
        .map_err(|e| format!("impossible de créer le dossier temporaire : {}", e))?;
    let resultat = appliquer_mise_a_jour(
        &exe,
        &dossier,
        &derniere,
        &mut |url, destination, taille_min| telecharger_fichier(url, destination, taille_min),
        &verifier_version_executable,
    );
    let _ = std::fs::remove_dir_all(&dossier);
    resultat?;
    println!(
        "✅ Frython et fryfri mis à jour vers {}. Relancez « frython » pour utiliser la nouvelle version.",
        derniere
    );
    Ok(())
}

/// Cherche `fryfri.exe` à côté de frython.exe, puis dans le PATH.
fn trouver_fryfri() -> Option<PathBuf> {
    let nom = if cfg!(windows) { "fryfri.exe" } else { "fryfri" };
    if let Ok(exe) = std::env::current_exe() {
        let candidat = exe.with_file_name(nom);
        if candidat.is_file() {
            return Some(candidat);
        }
    }
    if let Ok(paths) = std::env::var("PATH") {
        for dossier in std::env::split_paths(&paths) {
            let candidat = dossier.join(nom);
            if candidat.is_file() {
                return Some(candidat);
            }
        }
    }
    None
}

/// Télécharge `fryfri.exe` depuis la release de cette version, vérifie son SHA-256 et sa version,
/// puis l'installe à côté de `frython.exe`. Sert quand `frython.exe` a été mis à jour seul depuis la 3.5.0.
#[cfg(windows)]
fn telecharger_fryfri_compagnon() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("impossible de trouver le binaire courant : {}", e))?;
    let cible = exe.with_file_name("fryfri.exe");
    let dossier = std::env::temp_dir().join(format!("fryfri-compagnon-{}", std::process::id()));
    if dossier.exists() {
        let _ = std::fs::remove_dir_all(&dossier);
    }
    std::fs::create_dir_all(&dossier)
        .map_err(|e| format!("impossible de créer le dossier temporaire : {}", e))?;
    let resultat = (|| -> Result<(), String> {
        let base = format!("https://github.com/Artleboss2/frython/releases/download/v{}", VERSION);
        let binaire = dossier.join("fryfri.exe");
        println!("fryfri.exe est absent : téléchargement du binaire compagnon…");
        let mut telecharger = |url: &str, destination: &Path, taille_min: u64| {
            telecharger_fichier(url, destination, taille_min)
        };
        telecharger(&format!("{}/fryfri.exe", base), &binaire, 100_000)?;
        let sommes = telecharger_sommes(&base, &dossier, &mut telecharger)?;
        verifier_sha256("fryfri.exe", &binaire, &sommes)?;
        verifier_version_executable("Fryfri", &binaire, VERSION)?;
        installer_binaire(&cible, &binaire)
    })();
    let _ = std::fs::remove_dir_all(&dossier);
    resultat?;
    Ok(cible)
}

#[cfg(not(windows))]
fn telecharger_fryfri_compagnon() -> Result<PathBuf, String> {
    Err("les binaires précompilés ne sont publiés que pour Windows".to_string())
}

/// Délègue l'installation des paquets à fryfri.exe (binaire compagnon).
fn installer_paquets_depot(noms: &[String]) -> i32 {
    let fryfri = match trouver_fryfri() {
        Some(chemin) => chemin,
        None => match telecharger_fryfri_compagnon() {
            Ok(chemin) => chemin,
            Err(e) => {
                eprintln!("Erreur : fryfri.exe est introuvable à côté de frython.exe (ni dans le PATH).");
                eprintln!("Téléchargement automatique impossible : {}", e);
                eprintln!("Téléchargez fryfri.exe depuis https://github.com/Artleboss2/frython/releases/latest");
                eprintln!("ou utilisez l'installateur Windows, qui installe les deux binaires.");
                return 1;
            }
        },
    };
    match Command::new(&fryfri).arg("--installer").args(noms).status() {
        Ok(statut) => statut.code().unwrap_or(1),
        Err(e) => {
            eprintln!("Erreur : impossible de lancer {} : {}", fryfri.display(), e);
            1
        }
    }
}

fn main() {
    nettoyer_ancien_binaire();
    let raw_args: Vec<String> = std::env::args().collect();
    let args = &raw_args[1..];
    let mut interp = Interpreter::new();
    interp.args = raw_args.clone();

    if args.is_empty() {
        repl(&mut interp);
        return;
    }
    match args[0].as_str() {
        "--version" | "-V" => {
            println!("Frython {} — Python en français 🐓 (natif, sans Python)", VERSION);
        }
        "--aide" | "-h" | "--help" => print_help(),
        "--mots-cles" | "--mots-clés" => print_keywords(),
        "--update" | "--mettre-a-jour" | "-U" => match mettre_a_jour() {
            Ok(()) => {}
            Err(e) => {
                eprintln!("Erreur : {}", e);
                std::process::exit(1);
            }
        },
        "--install" | "--installer" | "-i" => {
            if args.len() < 2 {
                eprintln!("Erreur : « --install » attend au moins un nom de paquet, sans « .fy ».");
                eprintln!("Exemple : frython --install geometrie");
                std::process::exit(2);
            }
            if args[1..].iter().any(|nom| nom.trim().is_empty()) {
                eprintln!("Erreur : « --install » attend au moins un nom de paquet, sans « .fy ».");
                eprintln!("Exemple : frython --install geometrie");
                std::process::exit(2);
            }
            if args[1..].iter().any(|nom| nom.ends_with(".fy") || nom.contains('/') || nom.contains('\\')) {
                eprintln!("Erreur : indiquez seulement le nom du paquet, sans « .fy » ni chemin.");
                eprintln!("Exemple : frython --install geometrie");
                eprintln!("Pour un fichier local, utilisez : frython --ajouter-paquet chemin/vers/paquet.fy");
                std::process::exit(2);
            }
            let code = installer_paquets_depot(&args[1..]);
            if code != 0 {
                std::process::exit(code);
            }
        }
        "--ajouter-paquet" | "--installer-paquet" => {
            if args.len() < 2 {
                eprintln!("Erreur : « --ajouter-paquet » attend un chemin (.fy ou dossier avec __init__.fy ou NOM.fy)");
                std::process::exit(2);
            }
            match ajouter_paquet(&args[1]) {
                Ok(msg) => println!("✅ {}", msg),
                Err(e) => {
                    eprintln!("ErreurImport: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "--paquets" => lister_paquets(),
        "--retirer-paquet" | "--desinstaller-paquet" => {
            if args.len() < 2 {
                eprintln!("Erreur : « --retirer-paquet » attend un nom de paquet");
                std::process::exit(2);
            }
            let nom = args[1].as_str();
            if !nom_paquet_valide(nom) {
                eprintln!("ErreurImport: nom de paquet invalide");
                std::process::exit(1);
            }
            let root = paquets_dir();
            let dir = root.join(nom);
            let fil = root.join(format!("{}.fy", nom));
            let res = if dir.is_dir() {
                supprimer_cible_paquet(&root, &dir, true)
            } else if fil.is_file() {
                supprimer_cible_paquet(&root, &fil, false)
            } else {
                eprintln!("ErreurImport: paquet « {} » introuvable", nom);
                std::process::exit(1);
            };
            match res {
                Ok(()) => println!("✅ Paquet « {} » retiré", nom),
                Err(e) => {
                    eprintln!("ErreurImport: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "-c" | "--commande" => {
            if args.len() < 2 {
                eprintln!("Erreur : « -c » attend du code à exécuter");
                std::process::exit(2);
            }
            let code = args[1..].join(" ");
            std::process::exit(run_source(&mut interp, &code, "<commande>"));
        }
        other if other.starts_with('-') => {
            eprintln!("Erreur : option inconnue « {} ». Utilisez --aide.", other);
            std::process::exit(2);
        }
        path => {
            let source = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    let (genre, message) = match e.kind() {
                        std::io::ErrorKind::NotFound => (
                            "ErreurFichier",
                            format!("le fichier « {} » est introuvable", path),
                        ),
                        std::io::ErrorKind::PermissionDenied => (
                            "ErreurPermission",
                            format!("accès refusé pour le fichier « {} »", path),
                        ),
                        _ => (
                            "ErreurOS",
                            format!("impossible de lire le fichier « {} » : {}", path, e),
                        ),
                    };
                    eprintln!(
                        "{}",
                        diagnostic::formater_execution(path, None, genre, &message, &[])
                    );
                    std::process::exit(1);
                }
            };
            std::process::exit(run_source(&mut interp, &source, path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_les_versions_numeriques() {
        assert_eq!(comparer_versions("2.3.0", "2.3.0"), Ordering::Equal);
        assert_eq!(comparer_versions("2.4.0", "2.3.0"), Ordering::Greater);
        assert_eq!(comparer_versions("2.3.0", "2.10.0"), Ordering::Less);
        assert_eq!(comparer_versions("v2.3.1", "2.3.0"), Ordering::Greater);
    }

    #[test]
    fn extrait_le_tag_github() {
        let json = r#"{"url":"x","tag_name":"v2.4.1","name":"Frython 2.4.1"}"#;
        assert_eq!(extraire_tag_release(json).as_deref(), Some("v2.4.1"));
        assert_eq!(extraire_tag_release("{}"), None);
    }

    #[test]
    fn installe_le_nouveau_binaire_et_garde_l_ancien() {
        let dossier = std::env::temp_dir().join(format!("frython-test-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        let exe = dossier.join("frython.exe");
        let nouveau = dossier.join("nouveau.exe");
        std::fs::write(&exe, b"ancien").unwrap();
        std::fs::write(&nouveau, b"nouveau").unwrap();
        installer_binaire(&exe, &nouveau).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"nouveau");
        let ancien = PathBuf::from(format!("{}.old", exe.display()));
        assert_eq!(std::fs::read(&ancien).unwrap(), b"ancien");
        let _ = std::fs::remove_dir_all(&dossier);
    }

    #[test]
    fn installe_le_nouveau_binaire_sans_ancien() {
        let base = dossier_test("maj-sans-ancien");
        let exe = base.join("fryfri.exe");
        let nouveau = base.join("nouveau.exe");
        std::fs::write(&nouveau, b"nouveau").unwrap();
        installer_binaire(&exe, &nouveau).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"nouveau");
        assert!(!PathBuf::from(format!("{}.old", exe.display())).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn echec_si_le_nouveau_binaire_est_absent() {
        let dossier = std::env::temp_dir().join(format!("frython-test-echec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        let exe = dossier.join("frython.exe");
        let nouveau = dossier.join("absent.exe");
        std::fs::write(&exe, b"ancien").unwrap();
        assert!(installer_binaire(&exe, &nouveau).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"ancien");
        let _ = std::fs::remove_dir_all(&dossier);
    }

    fn dossier_test(nom: &str) -> PathBuf {
        let dossier = std::env::temp_dir().join(format!("frython-test-{}-{}", nom, std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        dossier
    }

    fn faux_telechargement(fixtures: PathBuf) -> impl FnMut(&str, &Path, u64) -> Result<(), String> {
        move |url, destination, _taille_min| {
            let nom = url.rsplit('/').next().unwrap_or("");
            std::fs::copy(fixtures.join(nom), destination)
                .map(|_| ())
                .map_err(|e| format!("téléchargement factice impossible : {}", e))
        }
    }

    #[test]
    fn mise_a_jour_complete_verifie_empreinte_et_remplace_les_binaires() {
        let base = dossier_test("maj-complete");
        let exe = base.join("frython.exe");
        let fryfri = base.join("fryfri.exe");
        let fixtures = base.join("fixtures");
        let temporaire = base.join("temp");
        std::fs::create_dir_all(&fixtures).unwrap();
        std::fs::create_dir_all(&temporaire).unwrap();
        std::fs::write(&exe, b"ancien binaire").unwrap();
        std::fs::write(&fryfri, b"ancien fryfri").unwrap();
        std::fs::write(fixtures.join("frython.exe"), b"nouveau binaire de test").unwrap();
        std::fs::write(fixtures.join("fryfri.exe"), b"nouveau fryfri de test").unwrap();
        let empreinte = crypto::sha256_hex(b"nouveau binaire de test");
        let empreinte_fryfri = crypto::sha256_hex(b"nouveau fryfri de test");
        std::fs::write(
            fixtures.join("SHA256SUMS.txt"),
            format!("{} *frython.exe\n{} *fryfri.exe\n", empreinte, empreinte_fryfri),
        )
        .unwrap();
        let mut telecharger = faux_telechargement(fixtures);
        let verifier = |nom: &str, nouveau: &Path, derniere: &str| {
            assert_eq!(derniere, "9.9.9");
            match nom {
                "Frython" => assert_eq!(std::fs::read(nouveau).unwrap(), b"nouveau binaire de test"),
                "Fryfri" => assert_eq!(std::fs::read(nouveau).unwrap(), b"nouveau fryfri de test"),
                autre => panic!("nom de binaire inattendu : {}", autre),
            }
            Ok(())
        };
        appliquer_mise_a_jour(&exe, &temporaire, "9.9.9", &mut telecharger, &verifier).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"nouveau binaire de test");
        assert_eq!(std::fs::read(&fryfri).unwrap(), b"nouveau fryfri de test");
        let ancien = PathBuf::from(format!("{}.old", exe.display()));
        let ancien_fryfri = PathBuf::from(format!("{}.old", fryfri.display()));
        assert_eq!(std::fs::read(&ancien).unwrap(), b"ancien binaire");
        assert_eq!(std::fs::read(&ancien_fryfri).unwrap(), b"ancien fryfri");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn mise_a_jour_annulee_si_l_empreinte_est_fausse() {
        let base = dossier_test("maj-empreinte");
        let exe = base.join("frython.exe");
        let fixtures = base.join("fixtures");
        let temporaire = base.join("temp");
        std::fs::create_dir_all(&fixtures).unwrap();
        std::fs::create_dir_all(&temporaire).unwrap();
        std::fs::write(&exe, b"ancien binaire").unwrap();
        std::fs::write(fixtures.join("frython.exe"), b"nouveau binaire de test").unwrap();
        std::fs::write(
            fixtures.join("SHA256SUMS.txt"),
            format!("{} *frython.exe\n", "0".repeat(64)),
        )
        .unwrap();
        let mut telecharger = faux_telechargement(fixtures);
        let verifier = |_: &str, _: &Path, _: &str| -> Result<(), String> {
            panic!("la version ne doit pas être vérifiée si l'empreinte est fausse")
        };
        let erreur = appliquer_mise_a_jour(&exe, &temporaire, "9.9.9", &mut telecharger, &verifier).unwrap_err();
        assert!(erreur.contains("empreinte SHA-256 incorrecte"), "{}", erreur);
        assert_eq!(std::fs::read(&exe).unwrap(), b"ancien binaire");
        let ancien = PathBuf::from(format!("{}.old", exe.display()));
        assert!(!ancien.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn mise_a_jour_annulee_si_l_empreinte_de_fryfri_est_fausse() {
        let base = dossier_test("maj-empreinte-fryfri");
        let exe = base.join("frython.exe");
        let fryfri = base.join("fryfri.exe");
        let fixtures = base.join("fixtures");
        let temporaire = base.join("temp");
        std::fs::create_dir_all(&fixtures).unwrap();
        std::fs::create_dir_all(&temporaire).unwrap();
        std::fs::write(&exe, b"ancien binaire").unwrap();
        std::fs::write(&fryfri, b"ancien fryfri").unwrap();
        std::fs::write(fixtures.join("frython.exe"), b"nouveau binaire de test").unwrap();
        std::fs::write(fixtures.join("fryfri.exe"), b"nouveau fryfri de test").unwrap();
        let empreinte = crypto::sha256_hex(b"nouveau binaire de test");
        std::fs::write(
            fixtures.join("SHA256SUMS.txt"),
            format!("{} *frython.exe\n{} *fryfri.exe\n", empreinte, "0".repeat(64)),
        )
        .unwrap();
        let mut telecharger = faux_telechargement(fixtures);
        let verifier = |_: &str, _: &Path, _: &str| -> Result<(), String> {
            panic!("la version ne doit pas être vérifiée si l'empreinte est fausse")
        };
        let erreur = appliquer_mise_a_jour(&exe, &temporaire, "9.9.9", &mut telecharger, &verifier).unwrap_err();
        assert!(erreur.contains("fryfri.exe"), "{}", erreur);
        assert_eq!(std::fs::read(&exe).unwrap(), b"ancien binaire");
        assert_eq!(std::fs::read(&fryfri).unwrap(), b"ancien fryfri");
        assert!(!PathBuf::from(format!("{}.old", exe.display())).exists());
        assert!(!PathBuf::from(format!("{}.old", fryfri.display())).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn retour_arriere_si_le_remplacement_echoue() {
        let base = dossier_test("maj-retour");
        let exe = base.join("frython.exe");
        let nouveau = base.join("nouveau.exe");
        std::fs::write(&exe, b"ancien").unwrap();
        std::fs::write(&nouveau, b"nouveau").unwrap();
        let appels = std::cell::Cell::new(0usize);
        let renommer = |de: &Path, vers: &Path| -> std::io::Result<()> {
            let n = appels.get() + 1;
            appels.set(n);
            if n == 2 && vers == exe.as_path() {
                return Err(std::io::Error::new(std::io::ErrorKind::Other, "verrou simulé"));
            }
            std::fs::rename(de, vers)
        };
        let erreur = installer_binaire_avec(&exe, &nouveau, &renommer).unwrap_err();
        assert!(erreur.contains("impossible d'installer le nouveau binaire"), "{}", erreur);
        assert_eq!(std::fs::read(&exe).unwrap(), b"ancien");
        assert!(!PathBuf::from(format!("{}.old", exe.display())).exists());
        assert!(!PathBuf::from(format!("{}.new", exe.display())).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn lit_une_empreinte_sha256() {
        let h1 = "a".repeat(64);
        let h2 = "b".repeat(64);
        let sommes = format!("{} *Frython-Setup-2.3.0.exe\n{} *frython.exe\n", h1, h2);
        assert_eq!(extraire_empreinte(&sommes, "frython.exe").as_deref(), Some(h2.as_str()));
        assert_eq!(extraire_empreinte(&sommes, "absent.exe"), None);
        assert_eq!(extraire_empreinte(&format!("court *frython.exe\n"), "frython.exe"), None);
    }
}
