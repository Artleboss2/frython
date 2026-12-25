//! Fryfri — le dépôt de paquets Frython.
//!
//! Binaire `fryfri` : installation et gestion des paquets.
//! Télécharge un paquet autonome depuis github.com/Artleboss2/fryfri,
//! vérifie sa structure puis lance le script d'installation Frython qu'il contient.

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEPOT_DEFAUT: &str = "https://raw.githubusercontent.com/Artleboss2/fryfri/main/paquets";
const API_LISTE_DEFAUT: &str = "https://api.github.com/repos/Artleboss2/fryfri/contents/paquets";
const URL_GITHUB: &str = "https://github.com/Artleboss2/fryfri/tree/main/paquets";
const TAILLE_MAX_PAQUET: u64 = 5_000_000;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

struct Style {
    anime: bool,
    couleur: bool,
}

impl Style {
    fn detecter() -> Self {
        let tty = io::stdout().is_terminal();
        let force = env::var("FRYFRI_ANIMATION").map(|v| v == "1").unwrap_or(false);
        let sans = env::var("FRYFRI_SANS_ANIMATION").map(|v| v == "1").unwrap_or(false);
        let anime = if sans { false } else { force || tty };
        let couleur = if force {
            true
        } else if env::var_os("NO_COLOR").is_some() {
            false
        } else {
            tty
        };
        if anime {
            activer_couleurs_windows();
        }
        Style { anime, couleur }
    }

    fn peindre(&self, code: &str, texte: &str) -> String {
        if self.couleur {
            format!("\x1b[{}m{}\x1b[0m", code, texte)
        } else {
            texte.to_string()
        }
    }

    fn cyan(&self, texte: &str) -> String {
        self.peindre("96", texte)
    }

    fn cyan_gras(&self, texte: &str) -> String {
        self.peindre("1;96", texte)
    }

    fn vert(&self, texte: &str) -> String {
        self.peindre("92", texte)
    }

    fn vert_gras(&self, texte: &str) -> String {
        self.peindre("1;92", texte)
    }

    fn jaune(&self, texte: &str) -> String {
        self.peindre("93", texte)
    }

    fn jaune_gras(&self, texte: &str) -> String {
        self.peindre("1;93", texte)
    }

    fn rouge(&self, texte: &str) -> String {
        self.peindre("91", texte)
    }

    fn rouge_gras(&self, texte: &str) -> String {
        self.peindre("1;91", texte)
    }

    fn gris(&self, texte: &str) -> String {
        self.peindre("90", texte)
    }

    fn gras(&self, texte: &str) -> String {
        self.peindre("1", texte)
    }
}

#[cfg(windows)]
fn activer_couleurs_windows() {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> *mut c_void;
        fn GetConsoleMode(h_console_handle: *mut c_void, lp_mode: *mut u32) -> i32;
        fn SetConsoleMode(h_console_handle: *mut c_void, dw_mode: u32) -> i32;
    }

    unsafe {
        let sortie = GetStdHandle(0xFFFF_FFF5);
        let mut mode: u32 = 0;
        if GetConsoleMode(sortie, &mut mode) != 0 {
            SetConsoleMode(sortie, mode | 0x0004);
        }
        let erreur = GetStdHandle(0xFFFF_FFF4);
        let mut mode_erreur: u32 = 0;
        if GetConsoleMode(erreur, &mut mode_erreur) != 0 {
            SetConsoleMode(erreur, mode_erreur | 0x0004);
        }
    }
}

#[cfg(not(windows))]
fn activer_couleurs_windows() {}

#[derive(Debug)]
struct Echec {
    titre: String,
    details: Vec<String>,
}

impl Echec {
    fn nouveau(titre: &str, details: Vec<String>) -> Self {
        Echec {
            titre: titre.to_string(),
            details,
        }
    }
}

struct ResumePaquet {
    nb_fichiers: usize,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
struct Stats {
    paquets_crees: u64,
    paquets_installes: u64,
    paquets_mis_a_jour: u64,
    paquets_desinstalles: u64,
}

#[derive(Clone, Copy)]
enum Compteur {
    Crees,
    Installes,
    MisAJour,
    Desinstalles,
}

impl Stats {
    fn fichier() -> PathBuf {
        dossier_personnel().join(".frython").join("fryfri_stats.txt")
    }

    fn lire_depuis(chemin: &Path) -> Self {
        let mut stats = Stats::default();
        let Ok(texte) = fs::read_to_string(chemin) else {
            return stats;
        };
        for ligne in texte.lines() {
            let Some((cle, valeur)) = ligne.split_once('=') else {
                continue;
            };
            let Ok(nombre) = valeur.trim().parse::<u64>() else {
                continue;
            };
            match cle.trim() {
                "paquets_crees" => stats.paquets_crees = nombre,
                "paquets_installes" => stats.paquets_installes = nombre,
                "paquets_mis_a_jour" => stats.paquets_mis_a_jour = nombre,
                "paquets_desinstalles" => stats.paquets_desinstalles = nombre,
                _ => {}
            }
        }
        stats
    }

    fn enregistrer_dans(&self, chemin: &Path) -> io::Result<()> {
        if let Some(parent) = chemin.parent() {
            fs::create_dir_all(parent)?;
        }
        let contenu = format!(
            "paquets_crees={}\npaquets_installes={}\npaquets_mis_a_jour={}\npaquets_desinstalles={}\n",
            self.paquets_crees,
            self.paquets_installes,
            self.paquets_mis_a_jour,
            self.paquets_desinstalles
        );
        fs::write(chemin, contenu)
    }

    fn ajouter(&mut self, compteur: Compteur, nombre: u64) {
        match compteur {
            Compteur::Crees => self.paquets_crees += nombre,
            Compteur::Installes => self.paquets_installes += nombre,
            Compteur::MisAJour => self.paquets_mis_a_jour += nombre,
            Compteur::Desinstalles => self.paquets_desinstalles += nombre,
        }
    }
}

fn enregistrer_stats(compteur: Compteur, nombre: u64) {
    let chemin = Stats::fichier();
    let mut stats = Stats::lire_depuis(&chemin);
    stats.ajouter(compteur, nombre);
    let _ = stats.enregistrer_dans(&chemin);
}

fn horodatage() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn timestamp_unique() -> String {
    format!("{}-{}", std::process::id(), horodatage())
}

fn dossier_personnel() -> PathBuf {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn dossier_paquets() -> PathBuf {
    dossier_personnel().join(".frython").join("paquets")
}

fn nom_paquet_valide(nom: &str) -> bool {
    if nom.is_empty() || nom.len() > 64 {
        return false;
    }
    let mut caracteres = nom.chars();
    let Some(premier) = caracteres.next() else {
        return false;
    };
    if !premier.is_ascii_lowercase() {
        return false;
    }
    caracteres.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn taille_lisible(octets: u64) -> String {
    if octets < 1024 {
        format!("{} o", octets)
    } else if octets < 1024 * 1024 {
        format!("{:.1} Ko", octets as f64 / 1024.0).replace('.', ",")
    } else {
        format!("{:.1} Mo", octets as f64 / (1024.0 * 1024.0)).replace('.', ",")
    }
}

fn duree_lisible(secondes: f64) -> String {
    format!("{:.1} s", secondes).replace('.', ",")
}

fn sans_prefixe_verbeux(chemin: &Path) -> PathBuf {
    let texte = chemin.to_string_lossy();
    if let Some(reste) = texte.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{}", reste))
    } else if let Some(reste) = texte.strip_prefix(r"\\?\") {
        PathBuf::from(reste)
    } else {
        chemin.to_path_buf()
    }
}

fn banniere(style: &Style) {
    println!();
    println!(
        "  {} {}",
        style.cyan_gras("🐓 FRYFRI"),
        style.gras("— le dépôt de paquets Frython")
    );
    println!(
        "  {}",
        style.gris("──────────────────────────────────────────────────────")
    );
    println!();
}

fn aide(style: &Style) {
    println!("  {}", style.cyan_gras("UTILISATION"));
    println!("    fryfri --installer NOM      Télécharge et installe un paquet (alias : -i)");
    println!("    fryfri --desinstaller NOM   Désinstalle un paquet installé (alias : -d)");
    println!("    fryfri --updater-paquets    Met à jour tous les paquets installés");
    println!("    fryfri --liste-mes-paquets  Liste les paquets installés (alias : --paquets, --liste)");
    println!("    fryfri --liste-paquets      Liste les paquets disponibles dans le dépôt");
    println!("    fryfri --creer-paquet C     Crée un paquet autonome depuis un dossier ou un fichier .fy (C = . par défaut)");
    println!("    fryfri --stats              Affiche le nombre de paquets créés, installés, etc. (opérations fryfri)");
    println!("    fryfri --version            Affiche la version (alias : -V)");
    println!("    fryfri --aide               Affiche cette aide (alias : -h)");
    println!();
    println!("  {}", style.cyan_gras("CRÉER UN PAQUET"));
    println!("    CHEMIN : dossier avec __init__.fy, dossier source/ (format du dépôt),");
    println!("    paquet installé <nom>/<nom>.fy, ou fichier .fy seul.");
    println!("    Le fichier autonome <nom>.fy est créé dans le dossier du paquet (source/) ou à côté.");
    println!("    fryfri --creer-paquet mon_paquet         (nom déduit du dossier)");
    println!("    fryfri --creer-paquet source mon_paquet  (nom choisi)");
    println!();
    println!("  {}", style.cyan_gras("DÉPÔT OFFICIEL"));
    println!("    {}/NOM/NOM.fy", URL_GITHUB);
    println!();
    println!("  {}", style.cyan_gras("ENVIRONNEMENT"));
    println!("    FRYFRI_ANIMATION=1          Force les animations");
    println!("    FRYFRI_SANS_ANIMATION=1     Désactive les animations");
    println!("    FRYFRI_DEPOT=URL            Utilise un autre dépôt (tests ou miroir)");
    println!("    FRYFRI_API=URL              Autre adresse pour la liste des paquets");
    println!("    FRYTHON_BINAIRE=CHEMIN      Utilise un autre binaire frython");
    println!();
    println!("  {}", style.cyan_gras("EXEMPLES"));
    println!("    fryfri --installer geometrie");
    println!("    fryfri --installer geometrie dates");
    println!("    fryfri --updater-paquets");
    println!("    fryfri --creer-paquet mon_paquet");
    println!("    fryfri --desinstaller geometrie");
    println!();
}

fn avertir(style: &Style, texte: &str) {
    println!(
        "  {} {}",
        style.jaune_gras("⚠ Avertissement :"),
        style.jaune(texte)
    );
}

fn afficher_echec(style: &Style, echec: &Echec) {
    eprintln!();
    eprintln!(
        "  {} {}",
        style.rouge_gras("✖ ÉCHEC :"),
        style.rouge_gras(&echec.titre)
    );
    for detail in &echec.details {
        eprintln!("     {} {}", style.rouge("•"), detail);
    }
    eprintln!();
}

fn ligne_etape(style: &Style, etape: usize, total: usize, message: &str, detail: Option<&str>) {
    let suffixe = detail
        .map(|d| format!(" — {}", style.gris(d)))
        .unwrap_or_default();
    println!(
        "  {} [{}/{}] {}{}",
        style.vert("✔"),
        etape,
        total,
        message,
        suffixe
    );
}

/// Exécute un traitement long en affichant un spinner coloré et une barre d'étapes.
fn animer<T, F, D>(
    style: &Style,
    etape: usize,
    total: usize,
    message: &str,
    detail: D,
    travail: F,
) -> Result<T, Echec>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, Echec> + Send + 'static,
    D: Fn() -> Option<String> + Send + 'static,
{
    if !style.anime {
        println!(
            "  {} [{}/{}] {}…",
            style.cyan("▸"),
            etape,
            total,
            message
        );
        let _ = io::stdout().flush();
        return travail();
    }
    let (emetteur, recepteur) = mpsc::channel();
    thread::spawn(move || {
        let _ = emetteur.send(travail());
    });
    let barre = format!(
        "{}{}",
        "▰".repeat(etape),
        "▱".repeat(total.saturating_sub(etape))
    );
    let debut = Instant::now();
    let mut image = 0usize;
    loop {
        let mut ligne = format!(
            "\r\x1b[2K  {} [{}/{}] {}… {} {}",
            style.cyan(SPINNER[image % SPINNER.len()]),
            etape,
            total,
            message,
            style.gris(&barre),
            style.gris(&duree_lisible(debut.elapsed().as_secs_f64()))
        );
        if let Some(info) = detail() {
            ligne.push(' ');
            ligne.push_str(&style.jaune(&info));
        }
        print!("{}", ligne);
        let _ = io::stdout().flush();
        match recepteur.recv_timeout(Duration::from_millis(75)) {
            Ok(resultat) => {
                print!("\r\x1b[2K");
                let _ = io::stdout().flush();
                return resultat;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => image += 1,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                print!("\r\x1b[2K");
                let _ = io::stdout().flush();
                return Err(Echec::nouveau(
                    "Opération interrompue",
                    vec!["Le traitement s'est arrêté de façon inattendue.".to_string()],
                ));
            }
        }
    }
}

fn afficher_succes(style: &Style, nom: &str, destination: &Path, mise_a_jour: bool) {
    let largeur = 24usize;
    let etiquette = if mise_a_jour {
        "Mise à jour terminée"
    } else {
        "Installation terminée"
    };
    if style.anime {
        for i in 0..=largeur {
            let pleins = "█".repeat(i);
            let vides = "░".repeat(largeur - i);
            let pourcentage = i * 100 / largeur;
            print!(
                "\r\x1b[2K  {} {} {} {} %",
                style.vert_gras(etiquette),
                style.vert(&pleins),
                style.gris(&vides),
                style.vert_gras(&pourcentage.to_string())
            );
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(16));
        }
        print!(
            "\r\x1b[2K  {} {} {} {} %",
            style.vert_gras(etiquette),
            style.vert(&"█".repeat(largeur)),
            style.gris(""),
            style.vert_gras("100")
        );
        println!();
        println!();
    }
    let message = if mise_a_jour {
        format!("le paquet « {} » est à jour.", nom)
    } else {
        format!("le paquet « {} » est installé.", nom)
    };
    println!(
        "  {} {}",
        style.vert_gras("✨ Succès :"),
        style.gras(&message)
    );
    println!("     {} {}", style.gris("Dossier     :"), destination.display());
    println!("     {} {}", style.gris("Utilisation :"), format!("importer {}", nom));
    println!();
}

fn trouver_curl() -> Option<&'static str> {
    for programme in ["curl", "curl.exe"] {
        let ok = Command::new(programme)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(programme);
        }
    }
    None
}

fn trouver_frython() -> Option<PathBuf> {
    if let Some(valeur) = env::var_os("FRYTHON_BINAIRE") {
        let candidat = PathBuf::from(valeur);
        if candidat.is_file() {
            return Some(fs::canonicalize(&candidat).unwrap_or(candidat));
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dossier) = exe.parent() {
            for nom in ["frython.exe", "frython"] {
                let candidat = dossier.join(nom);
                if candidat.is_file() {
                    return Some(candidat);
                }
            }
        }
    }
    if let Some(chemins) = env::var_os("PATH") {
        for dossier in env::split_paths(&chemins) {
            for nom in ["frython.exe", "frython"] {
                let candidat = dossier.join(nom);
                if candidat.is_file() {
                    return Some(fs::canonicalize(&candidat).unwrap_or(candidat));
                }
            }
        }
    }
    None
}

fn telecharger(
    curl: &'static str,
    url: &str,
    destination: &Path,
    nom: &str,
) -> Result<(u64, String), Echec> {
    let _ = fs::remove_file(destination);
    let sortie = Command::new(curl)
        .args([
            "-sSL",
            "--retry",
            "2",
            "--connect-timeout",
            "15",
            "--max-time",
            "180",
            "-H",
            "User-Agent: fryfri",
            "-o",
        ])
        .arg(destination)
        .args(["-w", "%{http_code}"])
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| {
            Echec::nouveau(
                "Téléchargement impossible",
                vec!["Le programme « curl » n'a pas pu démarrer.".to_string()],
            )
        })?;
    if !sortie.status.success() {
        let _ = fs::remove_file(destination);
        return Err(Echec::nouveau(
            "Téléchargement impossible",
            vec![
                "Impossible de joindre le dépôt fryfri (vérifiez votre connexion Internet)."
                    .to_string(),
                format!("Adresse tentée : {}", url),
            ],
        ));
    }
    let code = String::from_utf8_lossy(&sortie.stdout).trim().to_string();
    if !code.starts_with('2') {
        let _ = fs::remove_file(destination);
        if code == "404" {
            return Err(Echec::nouveau(
                "Paquet introuvable",
                vec![
                    format!("Le paquet « {} » n'existe pas dans le dépôt fryfri.", nom),
                    "Vérifiez l'orthographe du nom du paquet.".to_string(),
                    format!("Dépôt : {}/{}/{}.fy", URL_GITHUB, nom, nom),
                ],
            ));
        }
        let reponse = if code.is_empty() { "inconnu" } else { &code };
        return Err(Echec::nouveau(
            "Téléchargement impossible",
            vec![
                format!("Le dépôt a répondu avec le code HTTP {}.", reponse),
                "Réessayez dans quelques instants.".to_string(),
            ],
        ));
    }
    let taille = match fs::metadata(destination) {
        Ok(m) => m.len(),
        Err(_) => {
            return Err(Echec::nouveau(
                "Téléchargement incomplet",
                vec!["Le fichier reçu n'a pas pu être enregistré.".to_string()],
            ))
        }
    };
    if taille == 0 {
        return Err(Echec::nouveau(
            "Téléchargement incomplet",
            vec!["Le fichier reçu est vide.".to_string()],
        ));
    }
    Ok((taille, code))
}

fn verifier_nom_fichier_integre(chemin: &str) -> Result<(), &'static str> {
    if chemin.is_empty() || chemin.len() > 160 {
        return Err("nom de fichier intégré invalide.");
    }
    if chemin.contains('\\') || chemin.starts_with('/') {
        return Err("chemin de fichier interdit dans le paquet.");
    }
    if !chemin.ends_with(".fy") {
        return Err("seuls les fichiers .fy sont acceptés dans un paquet.");
    }
    for partie in chemin.split('/') {
        if partie.is_empty() || partie == "." || partie == ".." {
            return Err("chemin de fichier interdit dans le paquet.");
        }
        if partie.starts_with('.')
            || !partie
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err("nom de fichier intégré invalide.");
        }
    }
    Ok(())
}

fn verifier_chemin_fichier(chemin: &str, deja: &[String], numero: usize) -> Result<(), Echec> {
    let invalide = |raison: &str| {
        Echec::nouveau(
            "Paquet invalide",
            vec![format!("Ligne {} : {}", numero, raison)],
        )
    };
    verifier_nom_fichier_integre(chemin).map_err(invalide)?;
    if deja.iter().any(|c| c == chemin) {
        return Err(invalide("fichier intégré en double."));
    }
    Ok(())
}

fn verifier_contenu(texte: &str, nom: &str) -> Result<ResumePaquet, Echec> {
    let mut lignes = texte.lines();
    let entete_attendue = format!("#@@FRYFRI:PAQUET {}@@", nom);
    let premiere = lignes.next().unwrap_or("").trim_end();
    if premiere != entete_attendue {
        return Err(Echec::nouveau(
            "Paquet invalide",
            vec![
                "Le fichier téléchargé n'est pas un paquet fryfri valide.".to_string(),
                format!("Le paquet « {} » est attendu.", nom),
            ],
        ));
    }

    let mut etat = 0u8;
    let mut installation_vide = true;
    let mut fichiers: Vec<String> = Vec::new();
    let mut courant: Option<String> = None;
    let mut lignes_integrees = 0usize;
    let mut total_lignes = 0usize;

    for (index, ligne) in lignes.enumerate() {
        let numero = index + 2;
        let t = ligne.trim();
        match etat {
            0 => {
                if t == "#@@FRYFRI:INSTALLATION:DEBUT@@" {
                    etat = 1;
                } else if !t.is_empty() && !t.starts_with('#') {
                    return Err(Echec::nouveau(
                        "Paquet invalide",
                        vec![format!(
                            "Ligne {} : code inattendu avant le script d'installation.",
                            numero
                        )],
                    ));
                }
            }
            1 => {
                if t == "#@@FRYFRI:INSTALLATION:FIN@@" {
                    etat = 2;
                } else if !t.is_empty() {
                    installation_vide = false;
                }
            }
            2 => {
                if t == "#@@FRYFRI:PAQUET:DEBUT@@" {
                    etat = 3;
                } else if !t.is_empty() && !t.starts_with('#') {
                    return Err(Echec::nouveau(
                        "Paquet invalide",
                        vec![format!(
                            "Ligne {} : code inattendu entre l'installation et le paquet.",
                            numero
                        )],
                    ));
                }
            }
            3 => {
                if let Some(reste) = ligne.strip_prefix("#@@FRYFRI:FICHIER ") {
                    if courant.is_some() {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!(
                                "Ligne {} : un fichier intégré n'est pas fermé.",
                                numero
                            )],
                        ));
                    }
                    let Some(chemin) = reste.trim().strip_suffix("@@") else {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!("Ligne {} : marqueur de fichier invalide.", numero)],
                        ));
                    };
                    let chemin = chemin.trim();
                    verifier_chemin_fichier(chemin, &fichiers, numero)?;
                    fichiers.push(chemin.to_string());
                    courant = Some(chemin.to_string());
                    lignes_integrees = 0;
                } else if t == "#@@FRYFRI:FIN_FICHIER@@" {
                    if courant.take().is_none() {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!(
                                "Ligne {} : fermeture de fichier inattendue.",
                                numero
                            )],
                        ));
                    }
                    if lignes_integrees == 0 {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!("Ligne {} : fichier intégré vide.", numero)],
                        ));
                    }
                } else if t == "#@@FRYFRI:PAQUET:FIN@@" {
                    if courant.is_some() {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!(
                                "Ligne {} : un fichier intégré n'est pas fermé.",
                                numero
                            )],
                        ));
                    }
                    etat = 4;
                } else if courant.is_some() {
                    if ligne.starts_with("#| ") || ligne.trim_end() == "#|" {
                        lignes_integrees += 1;
                        total_lignes += 1;
                    } else {
                        return Err(Echec::nouveau(
                            "Paquet invalide",
                            vec![format!(
                                "Ligne {} : contenu de fichier non encodé.",
                                numero
                            )],
                        ));
                    }
                } else if !t.is_empty() {
                    return Err(Echec::nouveau(
                        "Paquet invalide",
                        vec![format!(
                            "Ligne {} : contenu inattendu dans le paquet.",
                            numero
                        )],
                    ));
                }
            }
            4 => {
                if !t.is_empty() && !t.starts_with('#') {
                    return Err(Echec::nouveau(
                        "Paquet invalide",
                        vec![format!(
                            "Ligne {} : code inattendu après le paquet.",
                            numero
                        )],
                    ));
                }
            }
            _ => {}
        }
    }

    if etat != 4 {
        return Err(Echec::nouveau(
            "Paquet incomplet",
            vec!["La structure du paquet est incomplète ou endommagée.".to_string()],
        ));
    }
    if installation_vide {
        return Err(Echec::nouveau(
            "Paquet incomplet",
            vec!["Le script d'installation est absent du paquet.".to_string()],
        ));
    }
    if fichiers.is_empty() || total_lignes == 0 {
        return Err(Echec::nouveau(
            "Paquet incomplet",
            vec!["Le paquet ne contient aucun code Frython.".to_string()],
        ));
    }
    let principal = format!("{}.fy", nom);
    if !fichiers.iter().any(|f| f == &principal) {
        return Err(Echec::nouveau(
            "Paquet incomplet",
            vec![format!(
                "Le fichier principal « {} » est absent du paquet.",
                principal
            )],
        ));
    }
    Ok(ResumePaquet {
        nb_fichiers: fichiers.len(),
    })
}

fn verifier_fichier_paquet(chemin: &Path, nom: &str) -> Result<ResumePaquet, Echec> {
    let octets = fs::read(chemin).map_err(|_| {
        Echec::nouveau(
            "Lecture impossible",
            vec![format!(
                "Le fichier téléchargé « {} » est illisible.",
                chemin.display()
            )],
        )
    })?;
    if octets.is_empty() {
        return Err(Echec::nouveau(
            "Téléchargement incomplet",
            vec!["Le fichier reçu est vide.".to_string()],
        ));
    }
    if octets.len() as u64 > TAILLE_MAX_PAQUET {
        return Err(Echec::nouveau(
            "Paquet trop volumineux",
            vec![format!(
                "Le paquet dépasse la taille maximale autorisée ({}).",
                taille_lisible(TAILLE_MAX_PAQUET)
            )],
        ));
    }
    let texte = std::str::from_utf8(&octets).map_err(|_| {
        Echec::nouveau(
            "Paquet invalide",
            vec!["Le fichier téléchargé n'est pas un texte UTF-8 valide.".to_string()],
        )
    })?;
    verifier_contenu(texte, nom)
}

fn executer_script(
    frython: &Path,
    fichier_paquet: &Path,
    nom: &str,
) -> Result<(), Echec> {
    let sortie = Command::new(frython)
        .arg(fichier_paquet)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| {
            Echec::nouveau(
                "Impossible de lancer Frython",
                vec![format!(
                    "Le programme « {} » n'a pas pu démarrer.",
                    frython.display()
                )],
            )
        })?;
    if sortie.status.success() {
        return Ok(());
    }
    let mut details = vec![format!(
        "Le script d'installation de « {} » a échoué.",
        nom
    )];
    let erreurs = String::from_utf8_lossy(&sortie.stderr);
    let lignes: Vec<&str> = erreurs
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    for ligne in lignes.iter().rev().take(4).rev() {
        details.push((*ligne).to_string());
    }
    if let Some(code) = sortie.status.code() {
        details.push(format!("Code de sortie : {}", code));
    }
    Err(Echec::nouveau("Échec du script d'installation", details))
}

fn installer_paquet(style: &Style, nom_brut: &str) -> Result<PathBuf, Echec> {
    installer_paquet_mode(style, nom_brut, false)
}

fn installer_paquet_mode(
    style: &Style,
    nom_brut: &str,
    mise_a_jour: bool,
) -> Result<PathBuf, Echec> {
    let nom = nom_brut.trim();
    if !nom_paquet_valide(nom) {
        return Err(Echec::nouveau(
            "Nom de paquet invalide",
            vec![
                format!("« {} » n'est pas un nom de paquet valide.", nom),
                "Utilisez uniquement des minuscules, des chiffres et des tirets bas."
                    .to_string(),
                "Exemple : geometrie".to_string(),
            ],
        ));
    }

    println!(
        "  {} {}",
        style.gras(if mise_a_jour {
            "Mise à jour du paquet"
        } else {
            "Installation du paquet"
        }),
        style.cyan_gras(&format!("« {} »", nom))
    );
    println!();

    let racine = dossier_paquets();
    let dossier = racine.join(nom);
    let ancien_fichier = racine.join(format!("{}.fy", nom));
    if (dossier.exists() || ancien_fichier.is_file()) && !mise_a_jour {
        avertir(
            style,
            &format!(
                "le paquet « {} » est déjà installé ; il sera remplacé.",
                nom
            ),
        );
    }

    let dossier_temp = env::temp_dir().join(format!("fryfri-{}", timestamp_unique()));
    let fichier_temp = dossier_temp.join(format!("{}.fy", nom));
    let resultat = (|| -> Result<PathBuf, Echec> {
        let (frython, curl) = animer(style, 1, 4, "Préparation de l'installation", || None, {
            let dossier_temp = dossier_temp.clone();
            move || -> Result<(PathBuf, &'static str), Echec> {
                let frython = trouver_frython().ok_or_else(|| {
                    Echec::nouveau(
                        "Frython introuvable",
                        vec![
                            "Le programme « frython » est nécessaire pour exécuter le script d'installation."
                                .to_string(),
                            "Installez Frython (ou ajoutez-le au PATH), puis relancez la commande."
                                .to_string(),
                        ],
                    )
                })?;
                let curl = trouver_curl().ok_or_else(|| {
                    Echec::nouveau(
                        "Outil de téléchargement introuvable",
                        vec![
                            "Le programme « curl » est nécessaire pour télécharger les paquets."
                                .to_string(),
                            "Installez curl, puis relancez la commande.".to_string(),
                        ],
                    )
                })?;
                fs::create_dir_all(&dossier_temp).map_err(|_| {
                    Echec::nouveau(
                        "Dossier temporaire impossible à créer",
                        vec![format!(
                            "Impossible de créer le dossier temporaire « {} ».",
                            dossier_temp.display()
                        )],
                    )
                })?;
                Ok((frython, curl))
            }
        })?;
        ligne_etape(
            style,
            1,
            4,
            "Préparation terminée",
            Some("Frython et curl prêts"),
        );

        let base = env::var("FRYFRI_DEPOT")
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEPOT_DEFAUT.to_string());
        let url = format!("{}/{}/{}.fy", base, nom, nom);

        let debut_telechargement = Instant::now();
        let (taille, _code) = animer(
            style,
            2,
            4,
            "Téléchargement du paquet",
            {
                let fichier_temp = fichier_temp.clone();
                move || {
                    fs::metadata(&fichier_temp)
                        .ok()
                        .filter(|m| m.len() > 0)
                        .map(|m| taille_lisible(m.len()))
                }
            },
            {
                let fichier_temp = fichier_temp.clone();
                let url = url.clone();
                let nom = nom.to_string();
                move || telecharger(curl, &url, &fichier_temp, &nom)
            },
        )?;
        let detail_telechargement = format!(
            "{} en {}",
            taille_lisible(taille),
            duree_lisible(debut_telechargement.elapsed().as_secs_f64())
        );
        ligne_etape(
            style,
            2,
            4,
            "Téléchargement terminé",
            Some(&detail_telechargement),
        );

        let resume = animer(style, 3, 4, "Vérification du paquet", || None, {
            let fichier_temp = fichier_temp.clone();
            let nom = nom.to_string();
            move || verifier_fichier_paquet(&fichier_temp, &nom)
        })?;
        let detail_verification = format!(
            "{} fichier(s) intégré(s)",
            resume.nb_fichiers
        );
        ligne_etape(
            style,
            3,
            4,
            "Paquet vérifié",
            Some(&detail_verification),
        );

        animer(style, 4, 4, "Installation avec Frython", || None, {
            let frython = frython.clone();
            let fichier_temp = fichier_temp.clone();
            let nom = nom.to_string();
            move || executer_script(&frython, &fichier_temp, &nom)
        })?;
        ligne_etape(style, 4, 4, "Script d'installation exécuté", None);

        let principal = dossier.join(format!("{}.fy", nom));
        if !principal.is_file() {
            return Err(Echec::nouveau(
                "Installation incomplète",
                vec![
                    format!(
                        "Le script s'est terminé mais le fichier « {} » est introuvable.",
                        principal.display()
                    ),
                    "Vérifiez les droits d'écriture dans votre dossier personnel ou relancez l'installation.".to_string(),
                ],
            ));
        }
        enregistrer_stats(
            if mise_a_jour {
                Compteur::MisAJour
            } else {
                Compteur::Installes
            },
            1,
        );
        Ok(dossier)
    })();

    let _ = fs::remove_dir_all(&dossier_temp);
    resultat
}

fn desinstaller_paquet(style: &Style, nom: &str) -> Result<(), Echec> {
    if !nom_paquet_valide(nom) {
        return Err(Echec::nouveau(
            "Nom de paquet invalide",
            vec![
                format!("« {} » n'est pas un nom de paquet valide.", nom),
                "Utilisez uniquement des minuscules, des chiffres et des tirets bas.".to_string(),
            ],
        ));
    }
    let racine = dossier_paquets();
    let dossier = racine.join(nom);
    let fichier = racine.join(format!("{}.fy", nom));
    let (cible, est_dossier) = if dossier.is_dir() || dossier.is_symlink() {
        (dossier, true)
    } else if fichier.is_file() {
        (fichier, false)
    } else {
        return Err(Echec::nouveau(
            "Paquet introuvable",
            vec![format!("Le paquet « {} » n'est pas installé.", nom)],
        ));
    };
    let racine_reelle = fs::canonicalize(&racine).map_err(|_| {
        Echec::nouveau(
            "Désinstallation impossible",
            vec![format!("Le dossier « {} » est introuvable.", racine.display())],
        )
    })?;
    let cible_reelle = fs::canonicalize(&cible).map_err(|_| {
        Echec::nouveau(
            "Désinstallation impossible",
            vec![format!("Le paquet « {} » est introuvable.", nom)],
        )
    })?;
    if cible_reelle.parent() != Some(racine_reelle.as_path()) {
        return Err(Echec::nouveau(
            "Suppression refusée",
            vec!["Le chemin du paquet sort du dossier des paquets.".to_string()],
        ));
    }
    let resultat = if est_dossier {
        fs::remove_dir_all(&cible_reelle)
    } else {
        fs::remove_file(&cible_reelle)
    };
    resultat.map_err(|_| {
        Echec::nouveau(
            "Suppression impossible",
            vec![format!(
                "Le paquet « {} » n'a pas pu être retiré (fichier utilisé ?).",
                nom
            )],
        )
    })?;
    println!(
        "  {} Le paquet « {} » a été désinstallé.",
        style.vert("✔"),
        style.gras(nom)
    );
    enregistrer_stats(Compteur::Desinstalles, 1);
    Ok(())
}

fn paquets_installes(racine: &Path) -> Vec<(String, &'static str)> {
    let mut noms: Vec<(String, &'static str)> = Vec::new();
    if let Ok(lecture) = fs::read_dir(racine) {
        for entree in lecture.flatten() {
            let chemin = entree.path();
            let Some(nom_os) = chemin.file_name() else {
                continue;
            };
            let nom = nom_os.to_string_lossy().to_string();
            if nom.starts_with('.') {
                continue;
            }
            if chemin.is_dir() {
                if chemin.join("__init__.fy").is_file()
                    || chemin.join(format!("{}.fy", nom)).is_file()
                {
                    noms.push((nom, "paquet"));
                }
            } else if chemin.extension().and_then(|e| e.to_str()) == Some("fy") {
                if let Some(tige) = chemin.file_stem() {
                    noms.push((tige.to_string_lossy().to_string(), "module"));
                }
            }
        }
    }
    noms.sort_by(|a, b| a.0.cmp(&b.0));
    noms
}

fn lister_paquets(style: &Style) {
    let racine = dossier_paquets();
    let noms = paquets_installes(&racine);
    println!(
        "  {} {}",
        style.cyan_gras("Mes paquets :"),
        style.gris(&racine.display().to_string())
    );
    println!();
    if noms.is_empty() {
        println!(
            "  {} Aucun paquet installé. Essayez : fryfri --installer geometrie",
            style.gris("•")
        );
    } else {
        for (nom, genre) in &noms {
            println!(
                "  {} {} {}",
                style.vert("●"),
                style.cyan(nom),
                style.gris(&format!("({})", genre))
            );
        }
        println!();
        println!(
            "  {} {} paquet(s) installé(s).",
            style.gris("Total :"),
            style.gras(&noms.len().to_string())
        );
    }
    println!();
}

struct FichierSource {
    cible: String,
    contenu: String,
}

struct PaquetCree {
    nom: String,
    sortie: PathBuf,
    nb_fichiers: usize,
    taille: u64,
}

enum EntreeSource {
    Init,
    Fichier(String),
}

enum SourcePaquet {
    Dossier {
        source: PathBuf,
        entree: EntreeSource,
        nom_defaut: String,
        dossier_sortie: PathBuf,
    },
    Fichier {
        fichier: PathBuf,
        nom_defaut: String,
        parent: PathBuf,
    },
}

fn nom_dossier(chemin: &Path) -> String {
    chemin
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn dossier_parent(chemin: &Path) -> PathBuf {
    chemin
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn est_paquet_autonome(contenu: &str) -> bool {
    contenu.starts_with("#@@FRYFRI:PAQUET ")
}

fn lire_texte_source(chemin: &Path) -> Result<String, Echec> {
    let octets = fs::read(chemin).map_err(|_| {
        Echec::nouveau(
            "Lecture impossible",
            vec![format!("Le fichier « {} » est illisible.", chemin.display())],
        )
    })?;
    if octets.iter().any(|&b| b == 0) {
        return Err(Echec::nouveau(
            "Fichier source invalide",
            vec![format!(
                "Le fichier « {} » contient des octets binaires.",
                chemin.display()
            )],
        ));
    }
    let texte = String::from_utf8(octets).map_err(|_| {
        Echec::nouveau(
            "Fichier source invalide",
            vec![format!(
                "Le fichier « {} » n'est pas un texte UTF-8 valide.",
                chemin.display()
            )],
        )
    })?;
    Ok(texte.replace("\r\n", "\n").replace('\r', "\n"))
}

fn collecter_sources(
    dossier: &Path,
    base: &Path,
    nom: &str,
    racine: bool,
    entree: &EntreeSource,
    sortie: &Path,
    resultat: &mut Vec<FichierSource>,
) -> Result<(), Echec> {
    let lecture = fs::read_dir(dossier).map_err(|_| {
        Echec::nouveau(
            "Lecture impossible",
            vec![format!("Le dossier « {} » est illisible.", dossier.display())],
        )
    })?;
    let mut entrees: Vec<PathBuf> = lecture.flatten().map(|e| e.path()).collect();
    entrees.sort();
    for chemin in entrees {
        if chemin == sortie {
            continue;
        }
        let Some(nom_fichier) = chemin
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
        else {
            continue;
        };
        if nom_fichier.starts_with('.') {
            continue;
        }
        let est_lien = fs::symlink_metadata(&chemin)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        if est_lien {
            return Err(Echec::nouveau(
                "Lien symbolique refusé",
                vec![
                    format!("Le lien « {} » est refusé dans un paquet.", chemin.display()),
                    "Copiez le fichier au lieu d'utiliser un lien symbolique.".to_string(),
                ],
            ));
        }
        if chemin.is_dir() {
            collecter_sources(&chemin, base, nom, false, entree, sortie, resultat)?;
            continue;
        }
        if !chemin.is_file() {
            continue;
        }
        if !nom_fichier.ends_with(".fy") {
            return Err(Echec::nouveau(
                "Fichier source refusé",
                vec![
                    format!("Le fichier « {} » n'est pas un fichier .fy.", chemin.display()),
                    "Seuls les fichiers .fy sont acceptés dans un paquet.".to_string(),
                ],
            ));
        }
        let rel = chemin.strip_prefix(base).map_err(|_| {
            Echec::nouveau(
                "Chemin invalide",
                vec![format!(
                    "Le fichier « {} » sort du dossier source.",
                    chemin.display()
                )],
            )
        })?;
        let rel_texte = rel.to_string_lossy().replace('\\', "/");
        let est_entree = racine
            && match entree {
                EntreeSource::Init => rel_texte == "__init__.fy",
                EntreeSource::Fichier(nom_entree) => rel_texte == *nom_entree,
            };
        let contenu = lire_texte_source(&chemin)?;
        if est_entree && est_paquet_autonome(&contenu) {
            return Err(Echec::nouveau(
                "Paquet déjà créé",
                vec![
                    format!("Le fichier « {} » est déjà un paquet autonome.", chemin.display()),
                    "Utilisez « fryfri --installer <nom> » pour l'installer, ou créez un paquet depuis ses sources."
                        .to_string(),
                ],
            ));
        }
        if !est_entree && est_paquet_autonome(&contenu) {
            continue;
        }
        let cible = if est_entree {
            format!("{}.fy", nom)
        } else {
            rel_texte
        };
        if let Err(raison) = verifier_nom_fichier_integre(&cible) {
            return Err(Echec::nouveau(
                "Nom de fichier refusé",
                vec![
                    format!("Le fichier source « {} » est refusé : {}", cible, raison),
                    "Utilisez des lettres non accentuées, des chiffres, des tirets bas, des tirets et des points."
                        .to_string(),
                ],
            ));
        }
        if resultat.iter().any(|f| f.cible == cible) {
            return Err(Echec::nouveau(
                "Fichier en double",
                vec![format!("Le fichier intégré « {} » apparaît deux fois.", cible)],
            ));
        }
        resultat.push(FichierSource { cible, contenu });
    }
    Ok(())
}

fn detecter_source(chemin: &Path, cwd: &Path) -> Result<SourcePaquet, Echec> {
    if chemin.is_dir() {
        if chemin.join("source").is_dir() {
            return Ok(SourcePaquet::Dossier {
                source: chemin.join("source"),
                entree: EntreeSource::Init,
                nom_defaut: nom_dossier(chemin),
                dossier_sortie: chemin.to_path_buf(),
            });
        }
        if chemin.join("__init__.fy").is_file() {
            let dossier_nom = nom_dossier(chemin);
            if dossier_nom == "source" {
                let parent = dossier_parent(chemin);
                let nom_defaut = nom_dossier(&parent);
                return Ok(SourcePaquet::Dossier {
                    source: chemin.to_path_buf(),
                    entree: EntreeSource::Init,
                    nom_defaut,
                    dossier_sortie: parent,
                });
            }
            return Ok(SourcePaquet::Dossier {
                source: chemin.to_path_buf(),
                entree: EntreeSource::Init,
                nom_defaut: dossier_nom,
                dossier_sortie: dossier_parent(chemin),
            });
        }
        let dossier_nom = nom_dossier(chemin);
        let entree_nom = format!("{}.fy", dossier_nom);
        if chemin.join(&entree_nom).is_file() {
            let dossier_sortie = if cwd.starts_with(chemin) {
                dossier_parent(chemin)
            } else {
                cwd.to_path_buf()
            };
            return Ok(SourcePaquet::Dossier {
                source: chemin.to_path_buf(),
                entree: EntreeSource::Fichier(entree_nom),
                nom_defaut: dossier_nom,
                dossier_sortie,
            });
        }
        return Err(Echec::nouveau(
            "Paquet introuvable",
            vec![
                format!(
                    "Le dossier « {} » ne contient ni __init__.fy, ni source/__init__.fy, ni <nom>/<nom>.fy.",
                    chemin.display()
                ),
                "Ajoutez __init__.fy, ou indiquez un dossier de paquet installé.".to_string(),
            ],
        ));
    }
    let nom_fichier = nom_dossier(chemin);
    if nom_fichier == "__init__.fy" {
        let source = dossier_parent(chemin);
        let nom_defaut = nom_dossier(&source);
        let dossier_sortie = dossier_parent(&source);
        return Ok(SourcePaquet::Dossier {
            source,
            entree: EntreeSource::Init,
            nom_defaut,
            dossier_sortie,
        });
    }
    if !nom_fichier.ends_with(".fy") {
        return Err(Echec::nouveau(
            "Fichier invalide",
            vec![
                format!("« {} » n'est pas un fichier .fy.", chemin.display()),
                "Indiquez un dossier de paquet ou un fichier .fy.".to_string(),
            ],
        ));
    }
    let tige = nom_fichier.trim_end_matches(".fy").to_string();
    let parent = dossier_parent(chemin);
    if nom_dossier(&parent) == tige {
        let dossier_sortie = if cwd.starts_with(&parent) {
            dossier_parent(&parent)
        } else {
            cwd.to_path_buf()
        };
        return Ok(SourcePaquet::Dossier {
            source: parent,
            entree: EntreeSource::Fichier(nom_fichier),
            nom_defaut: tige,
            dossier_sortie,
        });
    }
    Ok(SourcePaquet::Fichier {
        fichier: chemin.to_path_buf(),
        nom_defaut: tige,
        parent,
    })
}

fn encoder_lignes(texte: &str) -> Vec<String> {
    let mut lignes: Vec<&str> = texte.split('\n').collect();
    if lignes.last() == Some(&"") {
        lignes.pop();
    }
    let mut encodees: Vec<String> = lignes
        .iter()
        .map(|ligne| {
            if ligne.is_empty() {
                "#|".to_string()
            } else {
                format!("#| {}", ligne)
            }
        })
        .collect();
    if encodees.is_empty() {
        encodees.push("#|".to_string());
    }
    encodees
}

/// Script d'installation intégré au paquet.
/// Doit rester identique à celui de `outils/generer_paquets.py` (dépôt Artleboss2/fryfri).
fn script_installation(nom: &str) -> String {
    format!(
        r##"#@@FRYFRI:INSTALLATION:DEBUT@@
importer fichiers, systeme

def installer_{nom}():
    arguments = systeme.arguments
    si longueur(arguments) < 2:
        lever ErreurFichier("chemin du paquet introuvable")
    globales = variables_globales()
    chemin = globales.obtenir("__file__", arguments[1])
    source = fichiers.lire_texte(chemin)
    lignes = source.diviser("\n")
    dossier = fichiers.joindre(fichiers.dossier_personnel(), ".frython")
    dossier = fichiers.joindre(dossier, "paquets")
    dossier = fichiers.joindre(dossier, "{nom}")
    ancien = fichiers.joindre(fichiers.dossier_personnel(), ".frython")
    ancien = fichiers.joindre(ancien, "paquets")
    ancien = fichiers.joindre(ancien, "{nom}.fy")
    si fichiers.existe(ancien):
        fichiers.effacer(ancien)
    si fichiers.existe(dossier):
        fichiers.effacer(dossier)
    fichiers.creer_dossier(dossier)
    courant = Rien
    contenu = []
    pour ligne dans lignes:
        ligne = ligne.remplacer("\r", "")
        si ligne.commencer_par("#@@FRYFRI:FICHIER "):
            morceau = ligne[18:]
            courant = morceau[0:longueur(morceau) - 2]
            contenu = []
        sinonsi ligne == "#@@FRYFRI:FIN_FICHIER@@":
            si courant != Rien:
                cible = fichiers.joindre(dossier, courant)
                parent = fichiers.dossier_parent(cible)
                si non fichiers.existe(parent):
                    fichiers.creer_dossier(parent)
                fichiers.ecrire_texte(cible, "\n".joindre(contenu) + "\n")
                courant = Rien
                contenu = []
        sinonsi courant != Rien:
            si ligne.commencer_par("#| "):
                contenu.append(ligne[3:])
            sinonsi ligne == "#|":
                contenu.append("")
            sinon:
                contenu.append(ligne)

installer_{nom}()
afficher("Paquet « {nom} » installé.")
#@@FRYFRI:INSTALLATION:FIN@@"##,
        nom = nom
    )
}

fn generer_paquet(nom: &str, sources: &[FichierSource]) -> String {
    let mut lignes: Vec<String> = vec![
        format!("#@@FRYFRI:PAQUET {}@@", nom),
        format!("# {}", "=".repeat(74)),
        format!("# FRYFRI — paquet « {} »", nom),
        "# Fichier généré par « fryfri --creer-paquet ».".to_string(),
        format!(
            "# Ne pas modifier à la main : modifiez les sources du paquet « {} ».",
            nom
        ),
        "#".to_string(),
        "# Ce fichier autonome contient :".to_string(),
        format!(
            "#   • le script d'installation Frython, exécuté par « fryfri --installer {} » ;",
            nom
        ),
        "#   • le code du paquet, encodé en commentaires « #| ».".to_string(),
        format!("# {}", "=".repeat(74)),
        String::new(),
    ];
    lignes.extend(script_installation(nom).lines().map(str::to_string));
    lignes.push(String::new());
    lignes.push("#@@FRYFRI:PAQUET:DEBUT@@".to_string());
    for source in sources {
        lignes.push(format!("#@@FRYFRI:FICHIER {}@@", source.cible));
        lignes.extend(encoder_lignes(&source.contenu));
        lignes.push("#@@FRYFRI:FIN_FICHIER@@".to_string());
    }
    lignes.push("#@@FRYFRI:PAQUET:FIN@@".to_string());
    let mut contenu = lignes.join("\n");
    contenu.push('\n');
    contenu
}

fn creer_paquet(
    dossier_brut: Option<&str>,
    nom_brut: Option<&str>,
) -> Result<PaquetCree, Echec> {
    let cwd = env::current_dir()
        .map(|p| sans_prefixe_verbeux(&p))
        .unwrap_or_else(|_| PathBuf::from("."));
    let paquet = creer_paquet_dans(dossier_brut, nom_brut, &cwd)?;
    enregistrer_stats(Compteur::Crees, 1);
    Ok(paquet)
}

fn creer_paquet_dans(
    dossier_brut: Option<&str>,
    nom_brut: Option<&str>,
    cwd: &Path,
) -> Result<PaquetCree, Echec> {
    let dossier = dossier_brut
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if !dossier.exists() {
        return Err(Echec::nouveau(
            "Chemin introuvable",
            vec![
                format!("Le chemin « {} » n'existe pas.", dossier.display()),
                "Utilisation : fryfri --creer-paquet CHEMIN [NOM]".to_string(),
            ],
        ));
    }
    let chemin = fs::canonicalize(&dossier)
        .map(|p| sans_prefixe_verbeux(&p))
        .unwrap_or_else(|_| dossier.clone());
    let disposition = detecter_source(&chemin, cwd)?;
    let nom_defaut = match &disposition {
        SourcePaquet::Dossier { nom_defaut, .. } => nom_defaut.clone(),
        SourcePaquet::Fichier { nom_defaut, .. } => nom_defaut.clone(),
    };
    let nom = nom_brut
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .unwrap_or(nom_defaut);
    if !nom_paquet_valide(&nom) {
        return Err(Echec::nouveau(
            "Nom de paquet invalide",
            vec![
                format!("« {} » n'est pas un nom de paquet valide.", nom),
                "Utilisez uniquement des minuscules, des chiffres et des tirets bas.".to_string(),
                "Exemple : fryfri --creer-paquet mon_paquet".to_string(),
            ],
        ));
    }
    let principal = format!("{}.fy", nom);
    let mut sources: Vec<FichierSource> = Vec::new();
    let (dossier_sortie, creer_dossier) = match &disposition {
        SourcePaquet::Dossier {
            source,
            entree,
            dossier_sortie,
            ..
        } => {
            let entree_presente = match entree {
                EntreeSource::Init => source.join("__init__.fy").is_file(),
                EntreeSource::Fichier(fichier) => source.join(fichier).is_file(),
            };
            if !entree_presente {
                return Err(Echec::nouveau(
                    "Paquet incomplet",
                    vec![format!(
                        "Le dossier source « {} » ne contient pas son fichier d'entrée.",
                        source.display()
                    )],
                ));
            }
            let sortie = dossier_sortie.join(&principal);
            collecter_sources(source, source, &nom, true, entree, &sortie, &mut sources)?;
            (dossier_sortie.clone(), false)
        }
        SourcePaquet::Fichier {
            fichier, parent, ..
        } => {
            let contenu = lire_texte_source(fichier)?;
            if est_paquet_autonome(&contenu) {
                return Err(Echec::nouveau(
                    "Paquet déjà créé",
                    vec![
                        format!("Le fichier « {} » est déjà un paquet autonome.", fichier.display()),
                        "Utilisez « fryfri --installer <nom> » pour l'installer, ou créez un paquet depuis ses sources."
                            .to_string(),
                    ],
                ));
            }
            sources.push(FichierSource {
                cible: principal.clone(),
                contenu,
            });
            (parent.join(&nom), true)
        }
    };
    if !sources.iter().any(|f| f.cible == principal) {
        return Err(Echec::nouveau(
            "Paquet incomplet",
            vec![format!(
                "Le fichier principal « {} » est absent : ajoutez __init__.fy au dossier source.",
                principal
            )],
        ));
    }
    sources.sort_by(|a, b| {
        let a_principal = a.cible == principal;
        let b_principal = b.cible == principal;
        b_principal
            .cmp(&a_principal)
            .then_with(|| a.cible.cmp(&b.cible))
    });
    let nb_fichiers = sources.len();
    let contenu = generer_paquet(&nom, &sources);
    let taille = contenu.len() as u64;
    if taille > TAILLE_MAX_PAQUET {
        return Err(Echec::nouveau(
            "Paquet trop volumineux",
            vec![format!(
                "Le paquet dépasse la taille maximale autorisée ({}).",
                taille_lisible(TAILLE_MAX_PAQUET)
            )],
        ));
    }
    if let Err(echec) = verifier_contenu(&contenu, &nom) {
        return Err(Echec::nouveau("Paquet généré invalide", echec.details));
    }
    if creer_dossier {
        fs::create_dir_all(&dossier_sortie).map_err(|_| {
            Echec::nouveau(
                "Écriture impossible",
                vec![format!(
                    "Le dossier « {} » n'a pas pu être créé.",
                    dossier_sortie.display()
                )],
            )
        })?;
    }
    let sortie = dossier_sortie.join(&principal);
    fs::write(&sortie, contenu.as_bytes()).map_err(|_| {
        Echec::nouveau(
            "Écriture impossible",
            vec![format!(
                "Le fichier « {} » n'a pas pu être écrit.",
                sortie.display()
            )],
        )
    })?;
    Ok(PaquetCree {
        nom,
        sortie,
        nb_fichiers,
        taille,
    })
}

fn url_liste_paquets() -> String {
    env::var("FRYFRI_API")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| API_LISTE_DEFAUT.to_string())
}

fn recuperer_texte(curl: &'static str, url: &str) -> Result<String, Echec> {
    let sortie = Command::new(curl)
        .args([
            "-sSL",
            "--retry",
            "2",
            "--connect-timeout",
            "15",
            "--max-time",
            "60",
            "-H",
            "User-Agent: fryfri",
            "-w",
            "\n%{http_code}",
        ])
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| {
            Echec::nouveau(
                "Téléchargement impossible",
                vec!["Le programme « curl » n'a pas pu démarrer.".to_string()],
            )
        })?;
    if !sortie.status.success() {
        return Err(Echec::nouveau(
            "Téléchargement impossible",
            vec![
                "Impossible de joindre le dépôt fryfri (vérifiez votre connexion Internet)."
                    .to_string(),
                format!("Adresse tentée : {}", url),
            ],
        ));
    }
    let brut = String::from_utf8_lossy(&sortie.stdout);
    let Some(coupure) = brut.rfind('\n') else {
        return Err(Echec::nouveau(
            "Réponse illisible",
            vec![format!(
                "Le dépôt a renvoyé une réponse inattendue pour {}.",
                url
            )],
        ));
    };
    let code = brut[coupure + 1..].trim();
    if !code.starts_with('2') {
        let code = if code.is_empty() { "inconnu" } else { code };
        let mut details = vec![format!("Le dépôt a répondu avec le code HTTP {}.", code)];
        if code == "403" || code == "429" {
            details.push(
                "La liste publique est peut-être limitée temporairement. Réessayez dans quelques instants."
                    .to_string(),
            );
        } else {
            details.push("Réessayez dans quelques instants.".to_string());
        }
        details.push(format!("Adresse tentée : {}", url));
        return Err(Echec::nouveau("Téléchargement impossible", details));
    }
    Ok(brut[..coupure].to_string())
}

fn extraire_noms_json(json: &str) -> Vec<String> {
    let mut noms: Vec<String> = Vec::new();
    let mut reste = json;
    while let Some(position) = reste.find("\"name\"") {
        reste = &reste[position + 6..];
        let Some(deux_points) = reste.find(':') else {
            break;
        };
        reste = &reste[deux_points + 1..];
        let Some(debut) = reste.find('"') else {
            break;
        };
        reste = &reste[debut + 1..];
        let Some(fin) = reste.find('"') else {
            break;
        };
        let nom = &reste[..fin];
        reste = &reste[fin + 1..];
        if nom_paquet_valide(nom) {
            noms.push(nom.to_string());
        }
    }
    noms.sort();
    noms.dedup();
    noms
}

fn lister_paquets_depot(style: &Style) -> Result<(), Echec> {
    let curl = trouver_curl().ok_or_else(|| {
        Echec::nouveau(
            "Outil de téléchargement introuvable",
            vec![
                "Le programme « curl » est nécessaire pour lire la liste du dépôt."
                    .to_string(),
                "Installez curl, puis relancez la commande.".to_string(),
            ],
        )
    })?;
    let url = url_liste_paquets();
    let json = recuperer_texte(curl, &url)?;
    let noms = extraire_noms_json(&json);
    if noms.is_empty() {
        return Err(Echec::nouveau(
            "Liste vide",
            vec![
                "Aucun paquet n'a été trouvé dans la liste du dépôt.".to_string(),
                format!("Adresse tentée : {}", url),
            ],
        ));
    }
    let installes: Vec<String> = paquets_installes(&dossier_paquets())
        .into_iter()
        .map(|(nom, _)| nom)
        .collect();
    println!(
        "  {} {} {}",
        style.cyan_gras("Paquets du dépôt :"),
        style.gras(&noms.len().to_string()),
        style.gris("● = installé")
    );
    println!();
    for nom in &noms {
        if installes.iter().any(|n| n == nom) {
            println!(
                "  {} {} {}",
                style.vert_gras("●"),
                style.cyan(nom),
                style.gris("(installé)")
            );
        } else {
            println!("  {} {}", style.gris("○"), style.cyan(nom));
        }
    }
    println!();
    println!("  {} fryfri --installer NOM", style.gris("Installer un paquet :"));
    println!();
    Ok(())
}

fn noms_depot_optionnels() -> Option<Vec<String>> {
    let depot_personnalise = env::var("FRYFRI_DEPOT")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    let api_personnalisee = env::var("FRYFRI_API")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    if depot_personnalise && !api_personnalisee {
        return None;
    }
    let curl = trouver_curl()?;
    let json = recuperer_texte(curl, &url_liste_paquets()).ok()?;
    let noms = extraire_noms_json(&json);
    if noms.is_empty() {
        None
    } else {
        Some(noms)
    }
}

fn updater_paquets(style: &Style) -> i32 {
    let racine = dossier_paquets();
    let installes = paquets_installes(&racine);
    if installes.is_empty() {
        println!("  {} Aucun paquet installé à mettre à jour.", style.gris("•"));
        println!();
        return 0;
    }
    println!(
        "  {} {}",
        style.gras("Mise à jour des paquets installés"),
        style.gris(&format!("({} paquet(s))", installes.len()))
    );
    println!();
    let mut maj = 0usize;
    let mut ignores = 0usize;
    let mut erreurs = 0usize;
    let mut a_traiter: Vec<String> = Vec::new();
    let liste_depot = noms_depot_optionnels();
    for (nom, _) in &installes {
        if let Some(liste) = &liste_depot {
            if !liste.iter().any(|connu| connu == nom) {
                avertir(
                    style,
                    &format!(
                        "le paquet « {} » n'existe pas dans le dépôt ; il est ignoré.",
                        nom
                    ),
                );
                ignores += 1;
                continue;
            }
        }
        a_traiter.push(nom.clone());
    }
    for nom in &a_traiter {
        match installer_paquet_mode(style, nom, true) {
            Ok(destination) => {
                afficher_succes(style, nom, &destination, true);
                maj += 1;
            }
            Err(echec) if echec.titre == "Paquet introuvable" => {
                avertir(
                    style,
                    &format!(
                        "le paquet « {} » n'existe pas dans le dépôt ; il est ignoré.",
                        nom
                    ),
                );
                ignores += 1;
            }
            Err(echec) => {
                afficher_echec(style, &echec);
                erreurs += 1;
            }
        }
    }
    println!();
    println!(
        "  {} {} mis à jour, {} ignoré(s), {} échec(s).",
        style.cyan_gras("Bilan :"),
        style.gras(&maj.to_string()),
        ignores,
        erreurs
    );
    println!();
    if erreurs > 0 { 1 } else { 0 }
}

fn afficher_stats(style: &Style) {
    let stats = Stats::lire_depuis(&Stats::fichier());
    let installes_maintenant = paquets_installes(&dossier_paquets()).len() as u64;
    println!("  {}", style.cyan_gras("STATISTIQUES FRYFRI"));
    println!();
    let lignes = [
        ("Paquets créés", stats.paquets_crees),
        ("Paquets installés", stats.paquets_installes),
        ("Paquets mis à jour", stats.paquets_mis_a_jour),
        ("Paquets désinstallés", stats.paquets_desinstalles),
        ("Paquets installés maintenant", installes_maintenant),
    ];
    for (libelle, valeur) in lignes {
        println!(
            "    {:<30}: {}",
            libelle,
            style.cyan_gras(&valeur.to_string())
        );
    }
    println!();
}

/// Installe un ou plusieurs paquets depuis le dépôt fryfri, sans extension .fy.
///
/// Renvoie 0 si tous les paquets sont installés, 1 sinon.
pub fn installer_depuis_depot(noms: &[String]) -> i32 {
    let style = Style::detecter();
    banniere(&style);
    let mut erreurs = 0;
    for nom in noms {
        match installer_paquet(&style, nom) {
            Ok(destination) => {
                afficher_succes(&style, nom.trim(), &destination, false);
            }
            Err(echec) => {
                afficher_echec(&style, &echec);
                erreurs += 1;
            }
        }
    }
    if erreurs > 0 { 1 } else { 0 }
}

fn refuser_arguments(style: &Style, args: &[String], utilisation: &str) -> bool {
    if args.len() <= 1 {
        return false;
    }
    afficher_echec(
        style,
        &Echec::nouveau(
            "Argument inutile",
            vec![
                format!("Utilisation : {}", utilisation),
                "Cette commande ne prend pas d'argument.".to_string(),
            ],
        ),
    );
    true
}

/// Lance la ligne de commande de fryfri (arguments du processus courant).
fn main() {
    let style = Style::detecter();
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        banniere(&style);
        aide(&style);
        return;
    }

    match args[0].as_str() {
        "--aide" | "-h" => {
            if refuser_arguments(&style, &args, "fryfri --aide") {
                std::process::exit(2);
            }
            banniere(&style);
            aide(&style);
        }
        "--version" | "-V" => {
            if refuser_arguments(&style, &args, "fryfri --version") {
                std::process::exit(2);
            }
            println!("Fryfri {} — le dépôt de paquets Frython 🐓", VERSION);
        }
        "--paquets" | "--liste" | "--liste-mes-paquets" => {
            if refuser_arguments(&style, &args, "fryfri --liste-mes-paquets") {
                std::process::exit(2);
            }
            banniere(&style);
            lister_paquets(&style);
        }
        "--liste-paquets" => {
            if refuser_arguments(&style, &args, "fryfri --liste-paquets") {
                std::process::exit(2);
            }
            banniere(&style);
            if let Err(echec) = lister_paquets_depot(&style) {
                afficher_echec(&style, &echec);
                std::process::exit(1);
            }
        }
        "--updater-paquets" => {
            if refuser_arguments(&style, &args, "fryfri --updater-paquets") {
                std::process::exit(2);
            }
            banniere(&style);
            let code = updater_paquets(&style);
            if code != 0 {
                std::process::exit(code);
            }
        }
        "--creer-paquet" => {
            if args.len() > 3 {
                afficher_echec(
                    &style,
                    &Echec::nouveau(
                        "Trop d'arguments",
                        vec![
                            "Utilisation : fryfri --creer-paquet DOSSIER [NOM]".to_string(),
                            "Exemple : fryfri --creer-paquet mon_paquet".to_string(),
                        ],
                    ),
                );
                std::process::exit(2);
            }
            banniere(&style);
            let dossier = args.get(1).map(String::as_str);
            let nom = args.get(2).map(String::as_str);
            match creer_paquet(dossier, nom) {
                Ok(paquet) => {
                    println!(
                        "  {} Paquet « {} » créé.",
                        style.vert_gras("✔"),
                        style.gras(&paquet.nom)
                    );
                    println!("     {} {}", style.gris("Fichier :"), paquet.sortie.display());
                    println!(
                        "     {} {} fichier(s), {}",
                        style.gris("Contenu :"),
                        paquet.nb_fichiers,
                        taille_lisible(paquet.taille)
                    );
                    println!(
                        "     {} fryfri --installer {}",
                        style.gris("Installer :"),
                        paquet.nom
                    );
                    println!();
                }
                Err(echec) => {
                    afficher_echec(&style, &echec);
                    std::process::exit(1);
                }
            }
        }
        "--stats" => {
            if refuser_arguments(&style, &args, "fryfri --stats") {
                std::process::exit(2);
            }
            banniere(&style);
            afficher_stats(&style);
        }
        "--installer" | "-i" => {
            if args.len() < 2 {
                afficher_echec(
                    &style,
                    &Echec::nouveau(
                        "Nom de paquet manquant",
                        vec![
                            "Utilisation : fryfri --installer NOM".to_string(),
                            "Exemple : fryfri --installer geometrie".to_string(),
                        ],
                    ),
                );
                std::process::exit(2);
            }
            banniere(&style);
            let mut erreurs = 0;
            for nom in &args[1..] {
                match installer_paquet(&style, nom) {
                    Ok(destination) => {
                        afficher_succes(&style, nom.trim(), &destination, false);
                    }
                    Err(echec) => {
                        afficher_echec(&style, &echec);
                        erreurs += 1;
                    }
                }
            }
            if erreurs > 0 {
                std::process::exit(1);
            }
        }
        "--desinstaller" | "-d" => {
            if args.len() < 2 {
                afficher_echec(
                    &style,
                    &Echec::nouveau(
                        "Nom de paquet manquant",
                        vec![
                            "Utilisation : fryfri --desinstaller NOM".to_string(),
                            "Exemple : fryfri --desinstaller geometrie".to_string(),
                        ],
                    ),
                );
                std::process::exit(2);
            }
            banniere(&style);
            let mut erreurs = 0;
            for nom in &args[1..] {
                if let Err(echec) = desinstaller_paquet(&style, nom.trim()) {
                    afficher_echec(&style, &echec);
                    erreurs += 1;
                }
            }
            if erreurs > 0 {
                std::process::exit(1);
            }
        }
        autre => {
            afficher_echec(
                &style,
                &Echec::nouveau(
                    "Option inconnue",
                    vec![
                        format!("« {} » n'est pas une option reconnue.", autre),
                        "Utilisez « fryfri --aide » pour voir les commandes.".to_string(),
                    ],
                ),
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paquet_valide(nom: &str) -> String {
        format!(
            "#@@FRYFRI:PAQUET {nom}@@\n\
             # commentaire\n\
             #@@FRYFRI:INSTALLATION:DEBUT@@\n\
             afficher(\"installation\")\n\
             #@@FRYFRI:INSTALLATION:FIN@@\n\
             #@@FRYFRI:PAQUET:DEBUT@@\n\
             #@@FRYFRI:FICHIER {nom}.fy@@\n\
             #| afficher(\"bonjour\")\n\
             #@@FRYFRI:FIN_FICHIER@@\n\
             #@@FRYFRI:PAQUET:FIN@@\n",
            nom = nom
        )
    }

    #[test]
    fn valide_un_paquet_bien_forme() {
        let resume = verifier_contenu(&paquet_valide("exemple"), "exemple").unwrap();
        assert_eq!(resume.nb_fichiers, 1);
    }

    #[test]
    fn refuse_un_autre_nom_de_paquet() {
        assert!(verifier_contenu(&paquet_valide("exemple"), "autre").is_err());
    }

    #[test]
    fn refuse_du_code_hors_installation() {
        let source = paquet_valide("exemple").replace("# commentaire", "afficher(\"intrus\")");
        assert!(verifier_contenu(&source, "exemple").is_err());
    }

    #[test]
    fn refuse_un_chemin_integre_dangereux() {
        let source = paquet_valide("exemple").replace("#@@FRYFRI:FICHIER exemple.fy@@", "#@@FRYFRI:FICHIER ../exemple.fy@@");
        assert!(verifier_contenu(&source, "exemple").is_err());
    }

    #[test]
    fn refuse_un_paquet_incomplet() {
        let source = paquet_valide("exemple").replace("#@@FRYFRI:PAQUET:FIN@@\n", "");
        assert!(verifier_contenu(&source, "exemple").is_err());
    }

    #[test]
    fn valide_les_noms_de_paquets() {
        assert!(nom_paquet_valide("geometrie"));
        assert!(nom_paquet_valide("csv_simple2"));
        assert!(!nom_paquet_valide("Geometrie"));
        assert!(!nom_paquet_valide("../secret"));
        assert!(!nom_paquet_valide(""));
        assert!(!nom_paquet_valide("a-b"));
    }

    #[test]
    fn formate_les_tailles() {
        assert_eq!(taille_lisible(512), "512 o");
        assert_eq!(taille_lisible(1536), "1,5 Ko");
    }

    fn dossier_test(nom: &str) -> PathBuf {
        let chemin = env::temp_dir().join(format!("fryfri-test-{}-{}", nom, timestamp_unique()));
        fs::create_dir_all(&chemin).unwrap();
        chemin
    }

    #[test]
    fn cree_un_paquet_depuis_un_dossier_source() {
        let racine = dossier_test("source");
        let paquet = racine.join("mon_paquet");
        let source = paquet.join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(
            source.join("__init__.fy"),
            "de mon_paquet.outils importer doubler\n\nafficher(\"bonjour\")\n",
        )
        .unwrap();
        fs::write(
            source.join("outils.fy"),
            "def doubler(x):\n    retourner x * 2\n",
        )
        .unwrap();
        let sous = source.join("sous");
        fs::create_dir_all(&sous).unwrap();
        fs::write(sous.join("extra.fy"), "a = 1\r\nb = 2\r\n").unwrap();
        let cree = creer_paquet_dans(paquet.to_str(), None, &racine).unwrap();
        assert_eq!(cree.nom, "mon_paquet");
        assert_eq!(cree.nb_fichiers, 3);
        assert_eq!(
            fs::canonicalize(&cree.sortie).unwrap(),
            fs::canonicalize(paquet.join("mon_paquet.fy")).unwrap()
        );
        let texte = fs::read_to_string(&cree.sortie).unwrap();
        assert!(texte.starts_with("#@@FRYFRI:PAQUET mon_paquet@@\n"));
        assert!(texte.contains("#@@FRYFRI:FICHIER mon_paquet.fy@@"));
        assert!(texte.contains("#@@FRYFRI:FICHIER outils.fy@@"));
        assert!(texte.contains("#@@FRYFRI:FICHIER sous/extra.fy@@"));
        assert!(texte.contains("#| a = 1\n#| b = 2\n"));
        assert!(texte.contains("#| afficher(\"bonjour\")"));
        assert_eq!(
            verifier_fichier_paquet(&cree.sortie, "mon_paquet")
                .unwrap()
                .nb_fichiers,
            3
        );
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn cree_un_paquet_depuis_un_dossier_init_et_ignore_les_paquets_generes() {
        let racine = dossier_test("init");
        let paquet = racine.join("mon_paquet");
        fs::create_dir_all(&paquet).unwrap();
        fs::write(paquet.join("__init__.fy"), "nom = \"mon_paquet\"\n").unwrap();
        let premier = creer_paquet_dans(paquet.to_str(), None, &racine).unwrap();
        assert_eq!(
            fs::canonicalize(&premier.sortie).unwrap(),
            fs::canonicalize(racine.join("mon_paquet.fy")).unwrap()
        );
        assert_eq!(premier.nb_fichiers, 1);
        let second = creer_paquet_dans(paquet.to_str(), None, &racine).unwrap();
        assert_eq!(second.nb_fichiers, 1);
        assert_eq!(
            fs::read_to_string(&second.sortie).unwrap(),
            fs::read_to_string(&premier.sortie).unwrap()
        );
        assert!(verifier_fichier_paquet(&second.sortie, "mon_paquet").is_ok());
        fs::write(
            paquet.join("ancien.fy"),
            fs::read(&premier.sortie).unwrap(),
        )
        .unwrap();
        let autre = creer_paquet_dans(paquet.to_str(), Some("second"), &racine).unwrap();
        assert_eq!(autre.nb_fichiers, 1);
        let texte = fs::read_to_string(&autre.sortie).unwrap();
        assert!(!texte.contains("#@@FRYFRI:FICHIER ancien.fy@@"));
        assert!(!texte.contains("#@@FRYFRI:FICHIER mon_paquet.fy@@"));
        let erreur = creer_paquet_dans(premier.sortie.to_str(), None, &racine)
            .err()
            .unwrap();
        assert_eq!(erreur.titre, "Paquet déjà créé");
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn cree_un_paquet_avec_un_nom_choisi() {
        let racine = dossier_test("nom");
        let paquet = racine.join("depot");
        let source = paquet.join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("__init__.fy"), "x = 1\n").unwrap();
        let cree = creer_paquet_dans(paquet.to_str(), Some("choisi"), &racine).unwrap();
        assert_eq!(cree.nom, "choisi");
        assert_eq!(
            fs::canonicalize(&cree.sortie).unwrap(),
            fs::canonicalize(paquet.join("choisi.fy")).unwrap()
        );
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn cree_un_paquet_depuis_un_dossier_installe() {
        let racine = dossier_test("installe");
        let paquet = racine.join("mon_paquet");
        fs::create_dir_all(&paquet).unwrap();
        fs::write(
            paquet.join("mon_paquet.fy"),
            "de mon_paquet.outils importer doubler\n",
        )
        .unwrap();
        fs::write(
            paquet.join("outils.fy"),
            "def doubler(x):\n    retourner x * 2\n",
        )
        .unwrap();
        let cree = creer_paquet_dans(paquet.to_str(), None, &racine).unwrap();
        assert_eq!(cree.nom, "mon_paquet");
        assert_eq!(cree.nb_fichiers, 2);
        assert_eq!(
            fs::canonicalize(&cree.sortie).unwrap(),
            fs::canonicalize(racine.join("mon_paquet.fy")).unwrap()
        );
        let texte = fs::read_to_string(&cree.sortie).unwrap();
        assert!(texte.contains("#@@FRYFRI:FICHIER mon_paquet.fy@@"));
        assert!(texte.contains("#@@FRYFRI:FICHIER outils.fy@@"));
        assert!(verifier_fichier_paquet(&cree.sortie, "mon_paquet").is_ok());
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn cree_un_paquet_depuis_un_fichier_seul() {
        let racine = dossier_test("fichier");
        let module = racine.join("outil.fy");
        fs::write(&module, "def carre(x):\n    retourner x * x\n").unwrap();
        let cree = creer_paquet_dans(module.to_str(), None, &racine).unwrap();
        assert_eq!(cree.nom, "outil");
        assert_eq!(cree.nb_fichiers, 1);
        assert_eq!(
            fs::canonicalize(&cree.sortie).unwrap(),
            fs::canonicalize(racine.join("outil").join("outil.fy")).unwrap()
        );
        let texte = fs::read_to_string(&cree.sortie).unwrap();
        assert!(texte.contains("#| def carre(x):"));
        assert!(verifier_fichier_paquet(&cree.sortie, "outil").is_ok());
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn refuse_un_dossier_sans_init_un_nom_invalide_et_un_fichier_non_fy() {
        let racine = dossier_test("refus");
        let paquet = racine.join("mon_paquet");
        fs::create_dir_all(&paquet).unwrap();
        let erreur = creer_paquet_dans(paquet.to_str(), None, &racine)
            .err()
            .unwrap();
        assert_eq!(erreur.titre, "Paquet introuvable");
        fs::write(paquet.join("__init__.fy"), "x = 1\n").unwrap();
        let erreur = creer_paquet_dans(paquet.to_str(), Some("Mon-Paquet"), &racine)
            .err()
            .unwrap();
        assert_eq!(erreur.titre, "Nom de paquet invalide");
        fs::write(paquet.join("notes.txt"), "texte").unwrap();
        let erreur = creer_paquet_dans(paquet.to_str(), None, &racine)
            .err()
            .unwrap();
        assert_eq!(erreur.titre, "Fichier source refusé");
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn encode_les_lignes_vides() {
        assert_eq!(encoder_lignes("a\n\nb\n"), vec!["#| a", "#|", "#| b"]);
        assert_eq!(encoder_lignes(""), vec!["#|"]);
    }

    #[test]
    fn extrait_les_noms_valides_du_json() {
        let json = r#"[
          {"name": "geometrie", "path": "paquets/geometrie"},
          {"name": "dates", "path": "paquets/dates"},
          {"name": "index.txt"},
          {"name": "Mauvais"},
          {"name": "dates"}
        ]"#;
        assert_eq!(extraire_noms_json(json), vec!["dates", "geometrie"]);
    }

    #[test]
    fn statistiques_aller_retour() {
        let racine = dossier_test("stats");
        let chemin = racine.join("stats.txt");
        let mut stats = Stats::lire_depuis(&chemin);
        assert_eq!(stats, Stats::default());
        stats.ajouter(Compteur::Crees, 2);
        stats.ajouter(Compteur::Installes, 3);
        stats.ajouter(Compteur::MisAJour, 1);
        stats.ajouter(Compteur::Desinstalles, 1);
        stats.enregistrer_dans(&chemin).unwrap();
        assert_eq!(Stats::lire_depuis(&chemin), stats);
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn liste_les_paquets_installes() {
        let racine = dossier_test("liste");
        let paquet = racine.join("alpha");
        fs::create_dir_all(&paquet).unwrap();
        fs::write(paquet.join("alpha.fy"), "x = 1\n").unwrap();
        fs::write(racine.join("beta.fy"), "y = 2\n").unwrap();
        fs::create_dir_all(racine.join(".cache")).unwrap();
        fs::create_dir_all(racine.join("vide")).unwrap();
        assert_eq!(
            paquets_installes(&racine),
            vec![
                ("alpha".to_string(), "paquet"),
                ("beta".to_string(), "module")
            ]
        );
        let _ = fs::remove_dir_all(&racine);
    }
}
