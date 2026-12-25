//! Fryfri — le dépôt de paquets Frython.
//!
//! Module partagé par le binaire `fryfri` et par `frython --install`.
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
    println!("    fryfri --paquets            Liste les paquets installés (alias : --liste)");
    println!("    fryfri --version            Affiche la version (alias : -V)");
    println!("    fryfri --aide               Affiche cette aide (alias : -h)");
    println!();
    println!("  {}", style.cyan_gras("DÉPÔT OFFICIEL"));
    println!("    {}/NOM/NOM.fy", URL_GITHUB);
    println!();
    println!("  {}", style.cyan_gras("ENVIRONNEMENT"));
    println!("    FRYFRI_ANIMATION=1          Force les animations");
    println!("    FRYFRI_SANS_ANIMATION=1     Désactive les animations");
    println!("    FRYFRI_DEPOT=URL            Utilise un autre dépôt (tests ou miroir)");
    println!("    FRYTHON_BINAIRE=CHEMIN      Utilise un autre binaire frython");
    println!();
    println!("  {}", style.cyan_gras("EXEMPLES"));
    println!("    fryfri --installer geometrie");
    println!("    fryfri --installer geometrie dates");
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

fn afficher_succes(style: &Style, nom: &str, destination: &Path) {
    let largeur = 24usize;
    if style.anime {
        for i in 0..=largeur {
            let pleins = "█".repeat(i);
            let vides = "░".repeat(largeur - i);
            let pourcentage = i * 100 / largeur;
            print!(
                "\r\x1b[2K  {} {} {} {} %",
                style.vert_gras("Installation terminée"),
                style.vert(&pleins),
                style.gris(&vides),
                style.vert_gras(&pourcentage.to_string())
            );
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(16));
        }
        print!(
            "\r\x1b[2K  {} {} {} {} %",
            style.vert_gras("Installation terminée"),
            style.vert(&"█".repeat(largeur)),
            style.gris(""),
            style.vert_gras("100")
        );
        println!();
        println!();
    }
    println!(
        "  {} {}",
        style.vert_gras("✨ Succès :"),
        style.gras(&format!("le paquet « {} » est installé.", nom))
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

fn verifier_chemin_fichier(chemin: &str, deja: &[String], numero: usize) -> Result<(), Echec> {
    let invalide = |raison: &str| {
        Echec::nouveau(
            "Paquet invalide",
            vec![format!("Ligne {} : {}", numero, raison)],
        )
    };
    if chemin.is_empty() || chemin.len() > 160 {
        return Err(invalide("nom de fichier intégré invalide."));
    }
    if chemin.contains('\\') || chemin.starts_with('/') {
        return Err(invalide("chemin de fichier interdit dans le paquet."));
    }
    if !chemin.ends_with(".fy") {
        return Err(invalide(
            "seuls les fichiers .fy sont acceptés dans un paquet.",
        ));
    }
    for partie in chemin.split('/') {
        if partie.is_empty() || partie == "." || partie == ".." {
            return Err(invalide("chemin de fichier interdit dans le paquet."));
        }
        if partie.starts_with('.')
            || !partie
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err(invalide("nom de fichier intégré invalide."));
        }
    }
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
        style.gras("Installation du paquet"),
        style.cyan_gras(&format!("« {} »", nom))
    );
    println!();

    let racine = dossier_paquets();
    let dossier = racine.join(nom);
    let ancien_fichier = racine.join(format!("{}.fy", nom));
    if dossier.exists() || ancien_fichier.is_file() {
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
    Ok(())
}

fn lister_paquets(style: &Style) {
    let racine = dossier_paquets();
    println!("  {} {}", style.cyan_gras("Dossier des paquets :"), racine.display());
    println!();
    let mut noms: Vec<(String, &'static str)> = Vec::new();
    if let Ok(lecture) = fs::read_dir(&racine) {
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
    if noms.is_empty() {
        println!(
            "  {} Aucun paquet installé. Essayez : fryfri --installer geometrie",
            style.gris("•")
        );
    } else {
        for (nom, genre) in noms {
            println!(
                "  {} {} {}",
                style.vert("●"),
                style.cyan(&nom),
                style.gris(&format!("({})", genre))
            );
        }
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
            Ok(destination) => afficher_succes(&style, nom.trim(), &destination),
            Err(echec) => {
                afficher_echec(&style, &echec);
                erreurs += 1;
            }
        }
    }
    if erreurs > 0 { 1 } else { 0 }
}

/// Lance la ligne de commande de fryfri (arguments du processus courant).
pub fn lancer_cli() {
    let style = Style::detecter();
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        banniere(&style);
        aide(&style);
        return;
    }

    match args[0].as_str() {
        "--aide" | "-h" => {
            banniere(&style);
            aide(&style);
        }
        "--version" | "-V" => {
            println!("Fryfri {} — le dépôt de paquets Frython 🐓", VERSION);
        }
        "--paquets" | "--liste" => {
            banniere(&style);
            lister_paquets(&style);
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
                    Ok(destination) => afficher_succes(&style, nom.trim(), &destination),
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
}
