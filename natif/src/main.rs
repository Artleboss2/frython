//! Frython 2 — langage de programmation natif en français.

mod ast;
mod builtins;
mod crypto;
mod image;
mod interp;
mod intvm;
mod lexer;
mod parser;
mod regex;
mod resolver;
mod stdlib;
mod value;
mod vm;

use ast::Stmt;
use interp::Interpreter;
use parser::{parse_source, Parser};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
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
  frython --ajouter-paquet D   Installe un paquet (.fy ou dossier avec __init__.fy)
  frython --paquets            Liste les paquets installés et les chemins de recherche
  frython --retirer-paquet N   Désinstalle un paquet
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
    ecrire_texte, creer_dossier, effacer, joindre, dossier_temporaire)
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

fn copier_dossier(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for ent in std::fs::read_dir(src)? {
        let ent = ent?;
        let p = ent.path();
        let d = dst.join(ent.file_name());
        if p.is_dir() {
            copier_dossier(&p, &d)?;
        } else {
            std::fs::copy(&p, &d)?;
        }
    }
    Ok(())
}

fn ajouter_paquet(chemin: &str) -> Result<String, String> {
    let src = Path::new(chemin);
    let dest_root = paquets_dir();
    std::fs::create_dir_all(&dest_root).map_err(|e| format!("impossible de créer « {} » : {}", dest_root.display(), e))?;
    if src.is_dir() {
        let nom = src.file_name().and_then(|n| n.to_str()).ok_or("nom de dossier invalide")?.to_string();
        if !src.join("__init__.fy").is_file() {
            return Err(format!("le dossier « {} » doit contenir un fichier __init__.fy", src.display()));
        }
        let dest = dest_root.join(&nom);
        if dest.exists() {
            std::fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
        }
        copier_dossier(src, &dest).map_err(|e| e.to_string())?;
        Ok(format!("Paquet « {} » installé dans {}", nom, dest.display()))
    } else if src.is_file() {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "fy" {
            return Err("un paquet fichier doit avoir l'extension .fy".to_string());
        }
        let nom = src.file_stem().and_then(|n| n.to_str()).ok_or("nom de fichier invalide")?;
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
                if p.join("__init__.fy").is_file() {
                    if let Some(n) = p.file_name() {
                        println!("  - {} (paquet)", n.to_string_lossy());
                        trouves += 1;
                    }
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
            eprintln!("{}", e);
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
                                Err(exc) => eprintln!("{}", interp.format_exception(&exc)),
                            }
                        }
                    }
                    Err(exc) => eprintln!("{}", interp.format_exception(&exc)),
                }
                continue;
            }
        }
        match interp.exec_block(std::slice::from_ref(stmt), &globals) {
            Ok(_) => {}
            Err(exc) => {
                eprintln!("{}", interp.format_exception(&exc));
                break;
            }
        }
    }
}

fn main() {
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
        "--ajouter-paquet" | "--installer-paquet" => {
            if args.len() < 2 {
                eprintln!("Erreur : « --ajouter-paquet » attend un chemin (.fy ou dossier avec __init__.fy)");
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
                Err(_) => {
                    eprintln!("ErreurFichier: impossible de lire le fichier « {} »", path);
                    std::process::exit(1);
                }
            };
            std::process::exit(run_source(&mut interp, &source, path));
        }
    }
    // Silence unused import warning for Parser (utilisé par les modules).
    let _ = std::mem::size_of::<Parser>();
}
