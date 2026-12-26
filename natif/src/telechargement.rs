//! Téléchargement rapide et économe en mémoire pour Frython et fryfri.
//!
//! Sous Windows, le module utilise WinHTTP directement : pas de processus `curl`
//! à lancer, TLS et DNS système, redirections automatiques, écriture en flux
//! (sans charger le fichier en mémoire), reprise par `Range` après une coupure
//! et téléchargement en segments parallèles au-delà de 16 Mio.
//!
//! Ailleurs, un repli sur `curl` conserve le comportement existant.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Taille maximale d'une réponse texte gardée en mémoire (JSON, listes).
pub const MAX_TEXTE: usize = 8 * 1024 * 1024;

/// Au-delà de cette taille, le fichier est découpé en segments parallèles.
pub const SEUIL_SEGMENTS: u64 = 16 * 1024 * 1024;

const TAILLE_TAMPON: usize = 256 * 1024;
const TENTATIVES: usize = 4;

#[derive(Debug, Clone)]
pub struct Erreur {
    pub message: String,
    pub statut: Option<u16>,
}

impl Erreur {
    pub fn reseau(message: impl Into<String>) -> Self {
        Erreur { message: message.into(), statut: None }
    }

    pub fn http(statut: u16) -> Self {
        Erreur {
            message: format!("le serveur a répondu avec le code HTTP {}", statut),
            statut: Some(statut),
        }
    }

}

impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Reprend un fichier partiel déjà présent au début de l'appel.
    pub reprendre: bool,
    /// Découpe les gros fichiers en segments parallèles quand le serveur l'accepte.
    pub segments: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { reprendre: true, segments: true }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Resultat {
    pub octets: u64,
}

/// Progression partagée entre le téléchargeur (éventuellement plusieurs threads)
/// et l'affichage (spinner, barre de progression).
#[derive(Clone)]
pub struct Progres {
    octets: Arc<AtomicU64>,
    transferes: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
    debut: Instant,
}

impl Progres {
    pub fn nouveau() -> Self {
        Progres {
            octets: Arc::new(AtomicU64::new(0)),
            transferes: Arc::new(AtomicU64::new(0)),
            total: Arc::new(AtomicU64::new(0)),
            debut: Instant::now(),
        }
    }

    pub fn octets(&self) -> u64 {
        self.octets.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> Option<u64> {
        let t = self.total.load(Ordering::Relaxed);
        if t > 0 { Some(t) } else { None }
    }

    pub fn ecoule(&self) -> f64 {
        self.debut.elapsed().as_secs_f64().max(0.001)
    }

    pub fn vitesse(&self) -> f64 {
        self.transferes.load(Ordering::Relaxed) as f64 / self.ecoule()
    }

    pub fn secondes_restantes(&self) -> Option<f64> {
        let total = self.total()?;
        let restant = total.saturating_sub(self.octets()) as f64;
        let vitesse = self.vitesse();
        if vitesse > 1.0 { Some(restant / vitesse) } else { None }
    }

    pub fn resume(&self) -> String {
        let octets = self.octets();
        let mut texte = match self.total() {
            Some(total) => format!(
                "{} % · {} / {}",
                (octets.min(total) * 100 / total.max(1)),
                taille_lisible(octets),
                taille_lisible(total)
            ),
            None => format!("{} téléchargés", taille_lisible(octets)),
        };
        if octets > 0 {
            texte.push_str(" · ");
            texte.push_str(&vitesse_lisible(self.vitesse()));
            if let Some(restant) = self.secondes_restantes() {
                if restant >= 1.0 && restant < 86_400.0 {
                    texte.push_str(" · reste ");
                    texte.push_str(&duree_lisible(restant));
                }
            }
        }
        texte
    }

    fn ajouter(&self, octets: u64) {
        self.octets.fetch_add(octets, Ordering::Relaxed);
        self.transferes.fetch_add(octets, Ordering::Relaxed);
    }

    fn definir_octets(&self, octets: u64) {
        self.octets.store(octets, Ordering::Relaxed);
    }

    fn definir_total(&self, total: Option<u64>) {
        self.total.store(total.unwrap_or(0), Ordering::Relaxed);
    }
}

fn unites(octets: f64) -> (&'static str, f64) {
    if octets >= 1024.0 * 1024.0 * 1024.0 * 1024.0 {
        ("To", 1024.0 * 1024.0 * 1024.0 * 1024.0)
    } else if octets >= 1024.0 * 1024.0 * 1024.0 {
        ("Go", 1024.0 * 1024.0 * 1024.0)
    } else if octets >= 1024.0 * 1024.0 {
        ("Mo", 1024.0 * 1024.0)
    } else if octets >= 1024.0 {
        ("Ko", 1024.0)
    } else {
        ("o", 1.0)
    }
}

pub fn taille_lisible(octets: u64) -> String {
    if octets < 1024 {
        return format!("{} o", octets);
    }
    let (unite, division) = unites(octets as f64);
    format!("{:.1} {}", octets as f64 / division, unite).replace('.', ",")
}

pub fn vitesse_lisible(octets_par_seconde: f64) -> String {
    if !octets_par_seconde.is_finite() || octets_par_seconde <= 0.0 {
        return "0 o/s".to_string();
    }
    let (unite, division) = unites(octets_par_seconde);
    if division == 1.0 {
        format!("{:.0} o/s", octets_par_seconde)
    } else {
        format!("{:.1} {}/s", octets_par_seconde / division, unite).replace('.', ",")
    }
}

pub fn duree_lisible(secondes: f64) -> String {
    if !secondes.is_finite() || secondes < 0.0 {
        return "0 ms".to_string();
    }
    if secondes < 1.0 {
        format!("{} ms", (secondes * 1000.0).round() as u64)
    } else if secondes < 60.0 {
        format!("{:.1} s", secondes).replace('.', ",")
    } else {
        let total = secondes.round() as u64;
        format!("{} min {:02} s", total / 60, total % 60)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UrlParts {
    https: bool,
    host: String,
    port: u16,
    chemin: String,
    local: bool,
}

fn analyser_url(url: &str) -> Result<UrlParts, Erreur> {
    let (https, reste) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(Erreur::reseau(format!("adresse non prise en charge : {}", url)));
    };
    let fin_autorite = reste
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(reste.len());
    let autorite = &reste[..fin_autorite];
    let suite = &reste[fin_autorite..];
    if autorite.is_empty() || autorite.contains('@') {
        return Err(Erreur::reseau(format!("adresse invalide : {}", url)));
    }
    let (host, port) = if let Some(sans_crochet) = autorite.strip_prefix('[') {
        let Some(fin) = sans_crochet.find(']') else {
            return Err(Erreur::reseau(format!("adresse IPv6 invalide : {}", url)));
        };
        let host = sans_crochet[..fin].to_string();
        let apres = &sans_crochet[fin + 1..];
        let port = if let Some(p) = apres.strip_prefix(':') {
            p.parse::<u16>().map_err(|_| Erreur::reseau(format!("port invalide : {}", url)))?
        } else if apres.is_empty() {
            if https { 443 } else { 80 }
        } else {
            return Err(Erreur::reseau(format!("adresse invalide : {}", url)));
        };
        (host, port)
    } else if let Some((h, p)) = autorite.rsplit_once(':') {
        if h.is_empty() || p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) {
            return Err(Erreur::reseau(format!("adresse invalide : {}", url)));
        }
        let port = p.parse::<u16>().map_err(|_| Erreur::reseau(format!("port invalide : {}", url)))?;
        (h.to_string(), port)
    } else {
        (autorite.to_string(), if https { 443 } else { 80 })
    };
    if host.is_empty() {
        return Err(Erreur::reseau(format!("adresse invalide : {}", url)));
    }
    let chemin = {
        let avec_slash = if suite.starts_with('?') {
            format!("/{}", suite)
        } else {
            suite.to_string()
        };
        let sans_fragment = avec_slash.split('#').next().unwrap_or("");
        if sans_fragment.is_empty() {
            "/".to_string()
        } else {
            sans_fragment.to_string()
        }
    };
    let local = host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1";
    Ok(UrlParts { https, host, port, chemin, local })
}

fn valeur_entete(entetes: &str, nom: &str) -> Option<String> {
    for ligne in entetes.split("\r\n").skip(1) {
        let Some((cle, valeur)) = ligne.split_once(':') else {
            continue;
        };
        if cle.trim().eq_ignore_ascii_case(nom) {
            return Some(valeur.trim().to_string());
        }
    }
    None
}

fn longueur_contenu(entetes: &str) -> Option<u64> {
    valeur_entete(entetes, "content-length").and_then(|v| v.parse::<u64>().ok())
}

fn accepte_les_plages(entetes: &str) -> bool {
    valeur_entete(entetes, "accept-ranges")
        .map(|v| v.to_ascii_lowercase().split(',').any(|p| p.trim() == "bytes"))
        .unwrap_or(false)
}

fn analyser_content_range(valeur: &str) -> Option<(u64, u64, Option<u64>)> {
    let reste = valeur.trim().strip_prefix("bytes")?.trim_start();
    if reste.starts_with("*/") {
        return None;
    }
    let (plage, total) = reste.split_once('/')?;
    let (debut, fin) = plage.split_once('-')?;
    let debut = debut.trim().parse::<u64>().ok()?;
    let fin = fin.trim().parse::<u64>().ok()?;
    if fin < debut {
        return None;
    }
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse::<u64>().ok()?),
    };
    Some((debut, fin, total))
}

fn total_content_range(valeur: &str) -> Option<u64> {
    let reste = valeur.trim().strip_prefix("bytes")?.trim();
    let (plage, total) = reste.split_once('/')?;
    if plage.trim() == "*" {
        total.trim().parse::<u64>().ok()
    } else {
        analyser_content_range(valeur).and_then(|(_, _, total)| total)
    }
}

/// Télécharge `url` vers `destination` en flux. Le fichier n'est jamais gardé en mémoire.
pub fn telecharger(
    url: &str,
    destination: &Path,
    options: Options,
    progres: &Progres,
) -> Result<Resultat, Erreur> {
    let parts = analyser_url(url)?;
    #[cfg(windows)]
    {
        winhttp::telecharger_fichier(&parts, destination, options, progres)
    }
    #[cfg(not(windows))]
    {
        let _ = &parts;
        repli_curl::telecharger_fichier(url, destination, options, progres)
    }
}

/// Récupère une petite réponse texte (JSON, liste de paquets) sans processus externe sous Windows.
pub fn recuperer_texte(url: &str, max_octets: usize) -> Result<Vec<u8>, Erreur> {
    let parts = analyser_url(url)?;
    #[cfg(windows)]
    {
        winhttp::recuperer_texte(&parts, max_octets)
    }
    #[cfg(not(windows))]
    {
        let _ = &parts;
        repli_curl::recuperer_texte(url, max_octets)
    }
}

#[cfg(windows)]
mod winhttp {
    use super::*;
    use std::ffi::c_void;
    use std::fs::{self, File, OpenOptions};
    use std::io::Write;
    use std::os::windows::fs::FileExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
    use std::sync::Arc;
    use std::time::Duration;

    type Handle = *mut c_void;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            bypass: *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpConnect(session: Handle, server: *const u16, port: u16, reserved: u32) -> Handle;
        fn WinHttpOpenRequest(
            connect: Handle,
            verb: *const u16,
            object: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpSetOption(handle: Handle, option: u32, buffer: *const c_void, length: u32) -> i32;
        fn WinHttpSetTimeouts(
            handle: Handle,
            resolve: i32,
            connect: i32,
            send: i32,
            receive: i32,
        ) -> i32;
        fn WinHttpSendRequest(
            handle: Handle,
            headers: *const u16,
            headers_len: u32,
            optional: *const c_void,
            optional_len: u32,
            total_len: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(handle: Handle, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            handle: Handle,
            info_level: u32,
            name: *const u16,
            buffer: *mut c_void,
            buffer_len: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpQueryDataAvailable(handle: Handle, available: *mut u32) -> i32;
        fn WinHttpReadData(
            handle: Handle,
            buffer: *mut c_void,
            to_read: u32,
            read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: Handle) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLastError() -> u32;
    }

    const ACCESS_TYPE_NO_PROXY: u32 = 1;
    const ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const FLAG_SECURE: u32 = 0x0080_0000;
    const OPTION_REDIRECT_POLICY: u32 = 88;
    const REDIRECT_POLICY_ALWAYS: u32 = 2;
    const OPTION_MAX_CONNS_PER_SERVER: u32 = 73;
    const QUERY_RAW_HEADERS_CRLF: u32 = 22;
    const QUERY_STATUS_CODE: u32 = 19;
    const QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    fn utf16z(texte: &str) -> Vec<u16> {
        texte.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn decrire_code(code: u32) -> String {
        match code {
            12002 => "délai d'attente dépassé".to_string(),
            12007 => "nom de serveur introuvable".to_string(),
            12029 => "connexion impossible".to_string(),
            12030 | 12031 => "connexion interrompue".to_string(),
            12175 => "erreur TLS".to_string(),
            _ => format!("code WinHTTP {}", code),
        }
    }

    fn erreur_winhttp(contexte: &str) -> Erreur {
        let code = unsafe { GetLastError() };
        Erreur::reseau(format!("{} : {}", contexte, decrire_code(code)))
    }

    struct Requete {
        session: Handle,
        connect: Handle,
        requete: Handle,
    }

    impl Drop for Requete {
        fn drop(&mut self) {
            unsafe {
                if !self.requete.is_null() {
                    WinHttpCloseHandle(self.requete);
                }
                if !self.connect.is_null() {
                    WinHttpCloseHandle(self.connect);
                }
                if !self.session.is_null() {
                    WinHttpCloseHandle(self.session);
                }
            }
        }
    }

    impl Requete {
        fn ouvrir(parts: &UrlParts, verbe: &str, entetes: &str) -> Result<(Requete, u16, String), Erreur> {
            let agent = utf16z(concat!("Frython/", env!("CARGO_PKG_VERSION")));
            let session = unsafe {
                let mut s = WinHttpOpen(
                    agent.as_ptr(),
                    if parts.local { ACCESS_TYPE_NO_PROXY } else { ACCESS_TYPE_AUTOMATIC_PROXY },
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                );
                if s.is_null() && !parts.local {
                    s = WinHttpOpen(
                        agent.as_ptr(),
                        ACCESS_TYPE_DEFAULT_PROXY,
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    );
                }
                s
            };
            if session.is_null() {
                return Err(erreur_winhttp("ouverture de WinHTTP impossible"));
            }
            // 15 s pour résoudre et se connecter, 30 s sans octet reçu : un gros
            // téléchargement peut durer aussi longtemps que nécessaire.
            unsafe {
                WinHttpSetTimeouts(session, 15_000, 15_000, 30_000, 30_000);
                // Laisse les segments parallèles ouvrir plusieurs connexions au même hôte.
                let max_connexions: u32 = 8;
                WinHttpSetOption(
                    session,
                    OPTION_MAX_CONNS_PER_SERVER,
                    &max_connexions as *const u32 as *const c_void,
                    std::mem::size_of::<u32>() as u32,
                );
            }
            let host = utf16z(&parts.host);
            let connect = unsafe { WinHttpConnect(session, host.as_ptr(), parts.port, 0) };
            if connect.is_null() {
                let err = erreur_winhttp("connexion au serveur impossible");
                unsafe {
                    WinHttpCloseHandle(session);
                }
                return Err(err);
            }
            let verb = utf16z(verbe);
            let objet = utf16z(&parts.chemin);
            let flags = if parts.https { FLAG_SECURE } else { 0 };
            let requete = unsafe {
                WinHttpOpenRequest(
                    connect,
                    verb.as_ptr(),
                    objet.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    flags,
                )
            };
            if requete.is_null() {
                let err = erreur_winhttp("préparation de la requête impossible");
                unsafe {
                    WinHttpCloseHandle(connect);
                    WinHttpCloseHandle(session);
                }
                return Err(err);
            }
            let requete = Requete { session, connect, requete };
            let politique: u32 = REDIRECT_POLICY_ALWAYS;
            let ok = unsafe {
                WinHttpSetOption(
                    requete.requete,
                    OPTION_REDIRECT_POLICY,
                    &politique as *const u32 as *const c_void,
                    std::mem::size_of::<u32>() as u32,
                )
            };
            if ok == 0 {
                return Err(erreur_winhttp("configuration des redirections impossible"));
            }
            let mut brut_entetes = String::from(concat!("User-Agent: Frython/", env!("CARGO_PKG_VERSION"), "\r\n"));
            brut_entetes.push_str("Accept: */*\r\n");
            brut_entetes.push_str(entetes);
            let entetes_w = utf16z(&brut_entetes);
            let ok = unsafe {
                WinHttpSendRequest(
                    requete.requete,
                    entetes_w.as_ptr(),
                    u32::MAX,
                    std::ptr::null(),
                    0,
                    0,
                    0,
                )
            };
            if ok == 0 {
                return Err(erreur_winhttp("envoi de la requête impossible"));
            }
            let ok = unsafe { WinHttpReceiveResponse(requete.requete, std::ptr::null_mut()) };
            if ok == 0 {
                return Err(erreur_winhttp("réponse du serveur impossible"));
            }
            let mut statut: u32 = 0;
            let mut taille_statut: u32 = std::mem::size_of::<u32>() as u32;
            let ok = unsafe {
                WinHttpQueryHeaders(
                    requete.requete,
                    QUERY_STATUS_CODE | QUERY_FLAG_NUMBER,
                    std::ptr::null(),
                    &mut statut as *mut u32 as *mut c_void,
                    &mut taille_statut,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(erreur_winhttp("lecture du code HTTP impossible"));
            }
            let entetes_reponse = requete.entetes()?;
            let statut = statut as u16;
            Ok((requete, statut, entetes_reponse))
        }

        fn entetes(&self) -> Result<String, Erreur> {
            let mut taille: u32 = 0;
            unsafe {
                WinHttpQueryHeaders(
                    self.requete,
                    QUERY_RAW_HEADERS_CRLF,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    &mut taille,
                    std::ptr::null_mut(),
                );
            }
            if taille == 0 {
                return Ok(String::new());
            }
            let mut tampon = vec![0u16; (taille as usize + 1) / 2 + 1];
            let mut taille_lue = (tampon.len() * 2) as u32;
            let ok = unsafe {
                WinHttpQueryHeaders(
                    self.requete,
                    QUERY_RAW_HEADERS_CRLF,
                    std::ptr::null(),
                    tampon.as_mut_ptr() as *mut c_void,
                    &mut taille_lue,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(erreur_winhttp("lecture des en-têtes impossible"));
            }
            let mut longueur = (taille_lue as usize / 2).min(tampon.len());
            while longueur > 0 && tampon[longueur - 1] == 0 {
                longueur -= 1;
            }
            Ok(String::from_utf16_lossy(&tampon[..longueur]))
        }

        fn lire(&self, tampon: &mut [u8]) -> Result<usize, Erreur> {
            let mut disponibles: u32 = 0;
            let ok = unsafe { WinHttpQueryDataAvailable(self.requete, &mut disponibles) };
            if ok == 0 {
                return Err(erreur_winhttp("lecture des données impossible"));
            }
            if disponibles == 0 {
                return Ok(0);
            }
            let a_lire = disponibles.min(tampon.len() as u32);
            let mut lus: u32 = 0;
            let ok = unsafe {
                WinHttpReadData(
                    self.requete,
                    tampon.as_mut_ptr() as *mut c_void,
                    a_lire,
                    &mut lus,
                )
            };
            if ok == 0 {
                return Err(erreur_winhttp("lecture des données impossible"));
            }
            Ok(lus as usize)
        }
    }

    pub fn recuperer_texte(parts: &UrlParts, max_octets: usize) -> Result<Vec<u8>, Erreur> {
        let (requete, statut, _) = Requete::ouvrir(parts, "GET", "")?;
        if !(200..300).contains(&statut) {
            return Err(Erreur::http(statut));
        }
        let mut resultat = Vec::new();
        let mut tampon = vec![0u8; 64 * 1024];
        loop {
            let lus = requete.lire(&mut tampon)?;
            if lus == 0 {
                break;
            }
            if resultat.len() + lus > max_octets {
                return Err(Erreur::reseau(format!(
                    "réponse trop volumineuse (limite {} octets)",
                    max_octets
                )));
            }
            resultat.extend_from_slice(&tampon[..lus]);
        }
        Ok(resultat)
    }

    pub(super) fn nombre_segments(total: u64) -> usize {
        let coeurs = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let souhaite = (coeurs * 2).clamp(4, 8);
        let par_mio = (total / (1024 * 1024)).max(1) as usize;
        souhaite.min(par_mio)
    }

    fn ecrire_a(fichier: &File, mut donnees: &[u8], mut position: u64) -> Result<(), Erreur> {
        while !donnees.is_empty() {
            let ecrits = fichier
                .seek_write(donnees, position)
                .map_err(|e| Erreur::reseau(format!("écriture impossible : {}", e)))?;
            if ecrits == 0 {
                return Err(Erreur::reseau("écriture disque incomplète"));
            }
            donnees = &donnees[ecrits..];
            position += ecrits as u64;
        }
        Ok(())
    }

    fn telecharger_segment(
        parts: &UrlParts,
        fichier: &File,
        debut: u64,
        fin: u64,
        progres: &Progres,
        annuler: &AtomicBool,
    ) -> Result<(), Erreur> {
        let longueur = fin - debut + 1;
        let mut ecrits: u64 = 0;
        let mut derniere: Option<Erreur> = None;
        for tentative in 0..TENTATIVES {
            if annuler.load(AtomicOrdering::Relaxed) {
                return Err(Erreur::reseau("segment annulé"));
            }
            if tentative > 0 {
                std::thread::sleep(Duration::from_millis(200 * tentative as u64));
            }
            if ecrits >= longueur {
                break;
            }
            let position = debut + ecrits;
            let plage = format!("Range: bytes={}-{}\r\n", position, fin);
            let (requete, statut, entetes) = match Requete::ouvrir(parts, "GET", &plage) {
                Ok(v) => v,
                Err(e) => {
                    derniere = Some(e);
                    continue;
                }
            };
            if statut == 200 {
                return Err(Erreur::reseau("le serveur ignore les requêtes Range"));
            }
            if statut != 206 {
                if statut == 429 || statut == 500 || statut == 502 || statut == 503 || statut == 504 {
                    derniere = Some(Erreur::http(statut));
                    continue;
                }
                return Err(Erreur::http(statut));
            }
            let Some((s_debut, s_fin, s_total)) = valeur_entete(&entetes, "content-range")
                .and_then(|v| analyser_content_range(&v))
            else {
                return Err(Erreur::reseau("réponse 206 sans Content-Range exploitable"));
            };
            if s_debut != position || s_fin < s_debut || s_fin > fin {
                return Err(Erreur::reseau("plage Content-Range inattendue"));
            }
            if let Some(total) = s_total {
                progres.definir_total(Some(total));
            }
            let mut tampon = vec![0u8; TAILLE_TAMPON];
            let mut echec_lecture: Option<Erreur> = None;
            while ecrits < longueur {
                if annuler.load(AtomicOrdering::Relaxed) {
                    return Err(Erreur::reseau("segment annulé"));
                }
                let restant = (longueur - ecrits) as usize;
                let a_lire = restant.min(tampon.len());
                match requete.lire(&mut tampon[..a_lire]) {
                    Ok(0) => break,
                    Ok(lus) => {
                        ecrire_a(fichier, &tampon[..lus], debut + ecrits)?;
                        ecrits += lus as u64;
                        progres.ajouter(lus as u64);
                    }
                    Err(e) => {
                        echec_lecture = Some(e);
                        break;
                    }
                }
            }
            if ecrits >= longueur {
                return Ok(());
            }
            derniere = Some(
                echec_lecture.unwrap_or_else(|| Erreur::reseau("segment interrompu avant la fin")),
            );
        }
        Err(derniere.unwrap_or_else(|| Erreur::reseau("segment impossible à télécharger")))
    }

    fn telecharger_segments(
        parts: &UrlParts,
        destination: &Path,
        total: u64,
        progres: &Progres,
    ) -> Result<Resultat, Erreur> {
        let nb = nombre_segments(total);
        if nb < 2 {
            return Err(Erreur::reseau("téléchargement segmenté inutile".to_string()));
        }
        let fichier = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(destination)
            .map_err(|e| Erreur::reseau(format!("création de « {} » impossible : {}", destination.display(), e)))?;
        fichier
            .set_len(total)
            .map_err(|e| Erreur::reseau(format!("préallocation de « {} » impossible : {}", destination.display(), e)))?;
        let fichier = Arc::new(fichier);
        progres.definir_total(Some(total));
        progres.definir_octets(0);
        let annuler = AtomicBool::new(false);
        let erreur = std::sync::Mutex::new(None::<Erreur>);
        std::thread::scope(|portee| {
            for i in 0..nb {
                let debut = total * i as u64 / nb as u64;
                let fin = total * (i as u64 + 1) / nb as u64 - 1;
                if debut > fin {
                    continue;
                }
                let parts = parts.clone();
                let fichier = Arc::clone(&fichier);
                let progres_ref = progres;
                let erreur_ref = &erreur;
                let annuler_ref = &annuler;
                portee.spawn(move || {
                    if let Err(e) =
                        telecharger_segment(&parts, &fichier, debut, fin, progres_ref, annuler_ref)
                    {
                        // Le premier échec arrête les autres segments au lieu de
                        // gaspiller des Go avant le repli en flux unique.
                        if !annuler_ref.swap(true, AtomicOrdering::Relaxed) {
                            *erreur_ref.lock().unwrap() = Some(e);
                        }
                    }
                });
            }
        });
        let echec = erreur.into_inner().unwrap_or(None);
        if let Some(e) = echec {
            return Err(e);
        }
        if progres.octets() != total {
            return Err(Erreur::reseau(format!(
                "téléchargement segmenté incomplet ({} / {} octets)",
                progres.octets(),
                total
            )));
        }
        Ok(Resultat { octets: total })
    }

    pub fn telecharger_fichier(
        parts: &UrlParts,
        destination: &Path,
        options: Options,
        progres: &Progres,
    ) -> Result<Resultat, Erreur> {
        if let Some(parent) = destination.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    Erreur::reseau(format!(
                        "création du dossier « {} » impossible : {}",
                        parent.display(),
                        e
                    ))
                })?;
            }
        }
        let mut offset = if options.reprendre {
            fs::metadata(destination)
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .unwrap_or(0)
        } else {
            let _ = fs::remove_file(destination);
            0
        };
        let mut derniere: Option<Erreur> = None;
        let mut segments_tentes = false;

        for tentative in 0..TENTATIVES {
            if tentative > 0 {
                std::thread::sleep(Duration::from_millis(250 * tentative as u64));
            }
            let plage = if offset > 0 { format!("Range: bytes={}-\r\n", offset) } else { String::new() };
            let (requete, statut, entetes) = match Requete::ouvrir(parts, "GET", &plage) {
                Ok(v) => v,
                Err(e) => {
                    derniere = Some(e);
                    continue;
                }
            };
            if statut == 416 {
                if offset > 0 {
                    let total = valeur_entete(&entetes, "content-range").and_then(|v| total_content_range(&v));
                    if total == Some(offset) {
                        progres.definir_total(total);
                        progres.definir_octets(offset);
                        return Ok(Resultat { octets: offset });
                    }
                }
                let _ = fs::remove_file(destination);
                offset = 0;
                progres.definir_octets(0);
                progres.definir_total(None);
                derniere = Some(Erreur::http(416));
                continue;
            }
            if statut == 429 || statut == 500 || statut == 502 || statut == 503 || statut == 504 {
                derniere = Some(Erreur::http(statut));
                continue;
            }
            if !(200..300).contains(&statut) {
                return Err(Erreur::http(statut));
            }

            let (base, ajouter, total) = if statut == 206 {
                let Some((debut, _fin, total_plage)) = valeur_entete(&entetes, "content-range")
                    .and_then(|v| analyser_content_range(&v))
                else {
                    derniere = Some(Erreur::reseau("réponse 206 sans Content-Range exploitable"));
                    continue;
                };
                if debut != offset {
                    let _ = fs::remove_file(destination);
                    offset = 0;
                    progres.definir_octets(0);
                    progres.definir_total(None);
                    derniere = Some(Erreur::reseau("plage HTTP inattendue"));
                    continue;
                }
                (debut, debut > 0, total_plage.or(longueur_contenu(&entetes)))
            } else {
                offset = 0;
                (0, false, longueur_contenu(&entetes))
            };

            if options.segments
                && !segments_tentes
                && base == 0
                && !ajouter
                && total.map(|t| t >= SEUIL_SEGMENTS).unwrap_or(false)
                && accepte_les_plages(&entetes)
            {
                segments_tentes = true;
                let total_segments = total.unwrap_or(0);
                drop(requete);
                match telecharger_segments(parts, destination, total_segments, progres) {
                    Ok(resultat) => return Ok(resultat),
                    Err(e) => {
                        let _ = fs::remove_file(destination);
                        offset = 0;
                        progres.definir_octets(0);
                        progres.definir_total(None);
                        derniere = Some(e);
                        continue;
                    }
                }
            }

            progres.definir_total(total);
            progres.definir_octets(base);
            let mut open_options = OpenOptions::new();
            open_options.create(true).write(true);
            if ajouter {
                open_options.append(true);
            } else {
                open_options.truncate(true);
            }
            let mut fichier = open_options.open(destination).map_err(|e| {
                Erreur::reseau(format!("écriture de « {} » impossible : {}", destination.display(), e))
            })?;
            let mut tampon = vec![0u8; TAILLE_TAMPON];
            let mut ecrits: u64 = 0;
            let mut echec_lecture: Option<Erreur> = None;
            loop {
                let a_lire = match total {
                    Some(taille_attendue) => {
                        let restant = taille_attendue.saturating_sub(base + ecrits);
                        if restant == 0 {
                            break;
                        }
                        (restant as usize).min(tampon.len())
                    }
                    None => tampon.len(),
                };
                match requete.lire(&mut tampon[..a_lire]) {
                    Ok(0) => break,
                    Ok(lus) => {
                        fichier.write_all(&tampon[..lus]).map_err(|e| {
                            Erreur::reseau(format!(
                                "écriture de « {} » impossible : {}",
                                destination.display(),
                                e
                            ))
                        })?;
                        ecrits += lus as u64;
                        progres.ajouter(lus as u64);
                    }
                    Err(e) => {
                        echec_lecture = Some(e);
                        break;
                    }
                }
            }
            let _ = fichier.flush();
            drop(fichier);
            let position = base + ecrits;
            if let Some(taille_attendue) = total {
                if position == taille_attendue {
                    return Ok(Resultat { octets: position });
                }
            } else if echec_lecture.is_none() {
                if position == 0 && statut == 200 {
                    derniere = Some(Erreur::reseau("le serveur a renvoyé une réponse vide"));
                    continue;
                }
                return Ok(Resultat { octets: position });
            }
            let e = echec_lecture.unwrap_or_else(|| {
                Erreur::reseau(format!(
                    "téléchargement incomplet ({} octets reçus sur {})",
                    position,
                    total.map(taille_lisible).unwrap_or_else(|| "?".to_string())
                ))
            });
            if position > 0 {
                offset = position;
            }
            derniere = Some(e);
        }
        Err(derniere.unwrap_or_else(|| Erreur::reseau("téléchargement impossible")))
    }
}

#[cfg(not(windows))]
mod repli_curl {
    use super::*;
    use std::process::{Command, Stdio};

    fn lancer(args: &[&str], url: &str) -> Result<(u16, Vec<u8>), Erreur> {
        let mut commande = Command::new("curl");
        commande
            .args(args)
            .args(["--retry", "3", "--connect-timeout", "15", "-H", "User-Agent: Frython", "-w", "\n%{http_code}"])
            .arg(url)
            .stdin(Stdio::null());
        let sortie = commande
            .output()
            .map_err(|e| Erreur::reseau(format!("curl introuvable ou impossible à lancer : {}", e)))?;
        if !sortie.status.success() {
            return Err(Erreur::reseau("téléchargement impossible (curl a échoué)"));
        }
        let mut sortie_stdout = sortie.stdout;
        let position = sortie_stdout.iter().rposition(|&o| o == b'\n');
        let Some(position) = position else {
            return Err(Erreur::reseau("réponse illisible"));
        };
        let code: u16 = String::from_utf8_lossy(&sortie_stdout[position + 1..])
            .trim()
            .parse()
            .unwrap_or(0);
        sortie_stdout.truncate(position);
        Ok((code, sortie_stdout))
    }

    pub fn recuperer_texte(url: &str, max_octets: usize) -> Result<Vec<u8>, Erreur> {
        let (code, octets) = lancer(&["-sSL", "--max-time", "60"], url)?;
        if !(200..300).contains(&code) {
            return Err(Erreur::http(code));
        }
        if octets.len() > max_octets {
            return Err(Erreur::reseau(format!(
                "réponse trop volumineuse (limite {} octets)",
                max_octets
            )));
        }
        Ok(octets)
    }

    pub fn telecharger_fichier(
        url: &str,
        destination: &Path,
        options: Options,
        progres: &Progres,
    ) -> Result<Resultat, Erreur> {
        if !options.reprendre {
            let _ = std::fs::remove_file(destination);
        }
        let chemin = destination
            .to_str()
            .ok_or_else(|| Erreur::reseau("chemin de destination invalide"))?;
        let mut args = vec!["-sSL", "-o", chemin];
        if options.reprendre && destination.is_file() {
            args.push("-C");
            args.push("-");
        }
        let (code, _) = lancer(&args, url)?;
        if !(200..300).contains(&code) {
            return Err(Erreur::http(code));
        }
        let taille = std::fs::metadata(destination).map(|m| m.len()).unwrap_or(0);
        progres.definir_total(Some(taille));
        progres.definir_octets(0);
        progres.ajouter(taille);
        Ok(Resultat { octets: taille })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
    #[cfg(windows)]
    use std::time::Duration;

    #[test]
    fn analyse_les_adresses_http_et_https() {
        let u = analyser_url("https://raw.githubusercontent.com/Artleboss2/fryfri/main/paquets/a/a.fy").unwrap();
        assert!(u.https);
        assert_eq!(u.host, "raw.githubusercontent.com");
        assert_eq!(u.port, 443);
        assert_eq!(u.chemin, "/Artleboss2/fryfri/main/paquets/a/a.fy");
        assert!(!u.local);
        let u = analyser_url("http://127.0.0.1:8080/fichier?x=1").unwrap();
        assert!(!u.https);
        assert_eq!(u.host, "127.0.0.1");
        assert_eq!(u.port, 8080);
        assert_eq!(u.chemin, "/fichier?x=1");
        assert!(u.local);
        let u = analyser_url("https://exemple.com?x=1#section").unwrap();
        assert_eq!(u.host, "exemple.com");
        assert_eq!(u.chemin, "/?x=1");
        assert_eq!(analyser_url("https://exemple.com").unwrap().chemin, "/");
        assert!(analyser_url("ftp://exemple.com/x").is_err());
        assert!(analyser_url("https://exemple.com:abc/x").is_err());
    }

    #[test]
    fn lit_les_entetes_content_range_et_contenu() {
        let entetes = "HTTP/1.1 206 Partial Content\r\nContent-Length: 10\r\nContent-Range: bytes 10-19/100\r\nAccept-Ranges: bytes\r\n\r\n";
        assert_eq!(longueur_contenu(entetes), Some(10));
        assert!(accepte_les_plages(entetes));
        assert_eq!(analyser_content_range("bytes 10-19/100"), Some((10, 19, Some(100))));
        assert_eq!(analyser_content_range("bytes 10-19/*"), Some((10, 19, None)));
        assert_eq!(analyser_content_range("bytes */100"), None);
        assert_eq!(total_content_range("bytes */100"), Some(100));
        assert_eq!(total_content_range("bytes 10-19/100"), Some(100));
        assert_eq!(total_content_range("bytes 10-19/*"), None);
        assert_eq!(valeur_entete(entetes, "content-range").as_deref(), Some("bytes 10-19/100"));
    }

    #[test]
    fn formate_tailles_vitesses_et_durees() {
        assert_eq!(taille_lisible(512), "512 o");
        assert_eq!(taille_lisible(1536), "1,5 Ko");
        assert_eq!(taille_lisible(2 * 1024 * 1024 * 1024), "2,0 Go");
        assert_eq!(vitesse_lisible(1536.0), "1,5 Ko/s");
        assert_eq!(duree_lisible(0.084), "84 ms");
        assert_eq!(duree_lisible(1.26), "1,3 s");
        assert_eq!(duree_lisible(65.0), "1 min 05 s");
    }

    #[test]
    fn la_vitesse_ignore_les_octets_deja_presents() {
        let progres = Progres::nouveau();
        progres.definir_total(Some(1_000_000));
        progres.definir_octets(900_000);
        progres.ajouter(1_000);
        assert_eq!(progres.octets(), 901_000);
        assert_eq!(progres.transferes.load(Ordering::Relaxed), 1_000);
        assert!(
            progres.vitesse() < 10_000_000.0,
            "la vitesse ne doit compter que les octets transférés"
        );
    }

    #[cfg(windows)]
    #[derive(Clone, Default)]
    struct ModeServeur {
        couper_premier: bool,
        ignorer_plages: bool,
        erreurs_503: usize,
        statut_force: Option<u16>,
        rediriger: bool,
        sans_longueur: bool,
        plage_403: Option<usize>,
        ralentir_ms: u64,
    }

    #[cfg(windows)]
    struct ServeurTest {
        url: String,
        requetes: Arc<std::sync::Mutex<Vec<String>>>,
        octets_plages: Arc<AtomicUsize>,
        arret: Arc<AtomicBool>,
        fil: std::thread::JoinHandle<()>,
    }

    #[cfg(windows)]
    impl ServeurTest {
        fn arreter(self) {
            self.arret.store(true, AtomicOrdering::Relaxed);
            let _ = self.fil.join();
        }
    }

    #[cfg(windows)]
    fn serveur_test(donnees: Arc<Vec<u8>>, mode: ModeServeur) -> ServeurTest {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let hote = listener.local_addr().unwrap().to_string();
        let chemin_initial = if mode.rediriger { "/redirection" } else { "/fichier.bin" };
        let url = format!("http://{}{}", hote, chemin_initial);
        let requetes = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let octets_plages = Arc::new(AtomicUsize::new(0));
        let arret = Arc::new(AtomicBool::new(false));
        let requetes_ref = Arc::clone(&requetes);
        let octets_ref = Arc::clone(&octets_plages);
        let arret_ref = Arc::clone(&arret);
        let fil = std::thread::spawn(move || {
            let premier = Arc::new(AtomicBool::new(true));
            let restant_503 = Arc::new(AtomicUsize::new(mode.erreurs_503));
            while !arret_ref.load(AtomicOrdering::Relaxed) {
                match listener.accept() {
                    Ok((mut flux, _)) => {
                        // Windows peut hériter du mode non bloquant du listener : sans
                        // cela, les écritures échouent dès que le tampon loopback est plein.
                        let _ = flux.set_nonblocking(false);
                        let donnees = Arc::clone(&donnees);
                        let requetes = Arc::clone(&requetes_ref);
                        let octets_plages = Arc::clone(&octets_ref);
                        let premier = Arc::clone(&premier);
                        let restant_503 = Arc::clone(&restant_503);
                        let mode = mode.clone();
                        let hote = hote.clone();
                        std::thread::spawn(move || {
                            let mut tampon = [0u8; 4096];
                            let mut recu = Vec::new();
                            loop {
                                let Ok(n) = flux.read(&mut tampon) else { return; };
                                if n == 0 { return; }
                                recu.extend_from_slice(&tampon[..n]);
                                if recu.windows(4).any(|f| f == b"\r\n\r\n") {
                                    break;
                                }
                            }
                            let texte = String::from_utf8_lossy(&recu).to_string();
                            let chemin = texte
                                .lines()
                                .next()
                                .and_then(|l| l.split_whitespace().nth(1))
                                .unwrap_or("/fichier.bin")
                                .to_string();
                            let plage = texte.lines().find_map(|l| {
                                let (cle, valeur) = l.split_once(':')?;
                                if cle.trim().eq_ignore_ascii_case("range") {
                                    Some(valeur.trim().to_string())
                                } else {
                                    None
                                }
                            });
                            requetes
                                .lock()
                                .unwrap()
                                .push(plage.clone().unwrap_or_else(|| "complet".to_string()));

                            let mut repondre = |statut: &str, entetes: &str, corps: &[u8]| {
                                let _ = flux.write_all(statut.as_bytes());
                                let _ = flux.write_all(entetes.as_bytes());
                                let _ = flux.write_all(b"\r\n");
                                let _ = flux.write_all(corps);
                                let _ = flux.flush();
                            };

                            if mode.rediriger && chemin != "/fichier.bin" {
                                let entetes = format!(
                                    "HTTP/1.1 302 Found\r\nLocation: http://{}/fichier.bin\r\nContent-Length: 0\r\nConnection: close\r\n",
                                    hote
                                );
                                let _ = flux.write_all(entetes.as_bytes());
                                let _ = flux.write_all(b"\r\n");
                                let _ = flux.flush();
                                return;
                            }
                            if let Some(code) = mode.statut_force {
                                repondre(
                                    &format!("HTTP/1.1 {} Erreur\r\n", code),
                                    "Content-Length: 0\r\nConnection: close\r\n",
                                    &[],
                                );
                                return;
                            }
                            if restant_503.fetch_update(AtomicOrdering::Relaxed, AtomicOrdering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                                repondre(
                                    "HTTP/1.1 503 Service Unavailable\r\n",
                                    "Content-Length: 0\r\nConnection: close\r\n",
                                    &[],
                                );
                                return;
                            }
                            if mode.sans_longueur {
                                repondre(
                                    "HTTP/1.1 200 OK\r\n",
                                    "Accept-Ranges: none\r\nConnection: close\r\n",
                                    &[],
                                );
                                return;
                            }

                            let mut debut = 0usize;
                            let mut fin = donnees.len().saturating_sub(1);
                            let mut partiel = false;
                            if let Some(p) = &plage {
                                let spec = p.strip_prefix("bytes=").unwrap_or("");
                                let (d, f) = spec.split_once('-').unwrap_or(("0", ""));
                                debut = d.parse().unwrap_or(0);
                                if !f.is_empty() {
                                    fin = f.parse::<usize>().unwrap_or(fin).min(fin);
                                }
                                partiel = true;
                            }
                            if !mode.ignorer_plages {
                                if let Some(debut_bloque) = mode.plage_403 {
                                    if partiel && debut == debut_bloque {
                                        repondre(
                                            "HTTP/1.1 403 Forbidden\r\n",
                                            "Content-Length: 0\r\nConnection: close\r\n",
                                            &[],
                                        );
                                        return;
                                    }
                                }
                                if partiel && debut >= donnees.len() {
                                    repondre(
                                        "HTTP/1.1 416 Range Not Satisfiable\r\n",
                                        &format!(
                                            "Content-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n",
                                            donnees.len()
                                        ),
                                        &[],
                                    );
                                    return;
                                }
                            }
                            if mode.ignorer_plages {
                                partiel = false;
                                debut = 0;
                                fin = donnees.len().saturating_sub(1);
                            }
                            let milieu = if partiel {
                                format!(
                                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/{}\r\n",
                                    debut,
                                    fin.min(donnees.len().saturating_sub(1)),
                                    donnees.len()
                                )
                            } else {
                                "HTTP/1.1 200 OK\r\n".to_string()
                            };
                            let entetes = format!(
                                "{}Content-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\nContent-Type: application/octet-stream\r\n",
                                milieu,
                                fin.saturating_sub(debut) + 1
                            );
                            let _ = flux.write_all(entetes.as_bytes());
                            let _ = flux.write_all(b"\r\n");
                            let _ = flux.flush();
                            let mut morceau = if donnees.is_empty() {
                                &donnees[0..0]
                            } else {
                                &donnees[debut..=fin.min(donnees.len().saturating_sub(1))]
                            };
                            if mode.couper_premier && premier.swap(false, AtomicOrdering::Relaxed) && debut == 0 {
                                let coupe = morceau.len().min(4096);
                                let _ = flux.write_all(&morceau[..coupe]);
                                let _ = flux.flush();
                                return;
                            }
                            while !morceau.is_empty() {
                                let n = morceau.len().min(64 * 1024);
                                if partiel && mode.ralentir_ms > 0 {
                                    std::thread::sleep(Duration::from_millis(mode.ralentir_ms));
                                }
                                if flux.write_all(&morceau[..n]).is_err() {
                                    return;
                                }
                                if partiel {
                                    octets_plages.fetch_add(n, AtomicOrdering::Relaxed);
                                }
                                morceau = &morceau[n..];
                            }
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        ServeurTest { url, requetes, octets_plages, arret, fil }
    }

    #[cfg(windows)]
    fn donnees_test(taille: usize) -> Arc<Vec<u8>> {
        let mut donnees = Vec::with_capacity(taille);
        for i in 0..taille {
            donnees.push(((i * 31 + 7) % 251) as u8);
        }
        Arc::new(donnees)
    }

    #[cfg(windows)]
    fn fichier_temp(nom: &str) -> std::path::PathBuf {
        let dossier = std::env::temp_dir().join(format!("frython-test-telechargement-{}-{}", std::process::id(), nom));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        dossier.join("fichier.bin")
    }

    #[cfg(windows)]
    #[test]
    fn telecharge_en_flux_et_reprend_apres_coupure() {
        let donnees = donnees_test(300 * 1024);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { couper_premier: true, ..Default::default() });
        let destination = fichier_temp("reprise");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let resultat = telecharger(&url, &destination, Options::default(), &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets as usize, donnees.len());
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert!(requetes.iter().any(|r| r.starts_with("bytes=")));
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn telecharge_en_segments_paralleles_les_gros_fichiers() {
        let taille = (SEUIL_SEGMENTS + 1024 * 1024) as usize;
        let donnees = donnees_test(taille);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur::default());
        let destination = fichier_temp("segments");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let resultat = telecharger(&url, &destination, Options::default(), &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets as usize, taille);
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert!(requetes.len() >= 2, "le fichier doit être demandé en plusieurs segments");
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn annule_les_autres_segments_des_qu_un_segment_echoue() {
        let taille = (SEUIL_SEGMENTS + 1024 * 1024) as usize;
        let donnees = donnees_test(taille);
        let nb = winhttp::nombre_segments(taille as u64);
        let debut_bloque = (taille as u64 * (nb as u64 - 1) / nb as u64) as usize;
        let serveur = serveur_test(
            Arc::clone(&donnees),
            ModeServeur { plage_403: Some(debut_bloque), ralentir_ms: 3, ..Default::default() },
        );
        let destination = fichier_temp("annulation");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let resultat = telecharger(&url, &destination, Options::default(), &progres).unwrap();
        let octets_plages = serveur.octets_plages.load(AtomicOrdering::Relaxed);
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        // Le repli en flux unique a bien fini le fichier…
        assert_eq!(resultat.octets as usize, taille);
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        // … mais les segments voisins se sont arrêtés tôt au lieu de tout télécharger.
        assert!(requetes.iter().filter(|r| r.starts_with("bytes=")).count() >= 2);
        assert!(octets_plages < taille / 2, "les segments annulés ont transféré {} octets", octets_plages);
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn revient_au_flux_unique_si_le_serveur_ignore_range() {
        let taille = (SEUIL_SEGMENTS + 1024 * 1024) as usize;
        let donnees = donnees_test(taille);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { ignorer_plages: true, ..Default::default() });
        let destination = fichier_temp("sans-range");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let resultat = telecharger(&url, &destination, Options::default(), &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets as usize, taille);
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert!(requetes.iter().filter(|r| r.starts_with("bytes=")).count() >= 2);
        assert_eq!(requetes.last().map(String::as_str), Some("complet"));
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn reprend_un_fichier_deja_complet_sur_416() {
        let donnees = donnees_test(1024);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur::default());
        let destination = fichier_temp("complet");
        std::fs::write(&destination, &*donnees).unwrap();
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let options = Options { reprendre: true, segments: false };
        let resultat = telecharger(&url, &destination, options, &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets, donnees.len() as u64);
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert_eq!(requetes, vec![format!("bytes={}-", donnees.len())]);
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn reessaie_apres_une_erreur_503() {
        let donnees = donnees_test(2048);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { erreurs_503: 1, ..Default::default() });
        let destination = fichier_temp("retry-503");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let resultat = telecharger(&url, &destination, Options::default(), &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets, donnees.len() as u64);
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert_eq!(requetes.len(), 2);
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn rapporte_immediatement_une_erreur_404() {
        let donnees = donnees_test(64);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { statut_force: Some(404), ..Default::default() });
        let destination = fichier_temp("404");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let erreur = telecharger(&url, &destination, Options::default(), &progres).unwrap_err();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(erreur.statut, Some(404));
        assert_eq!(requetes.len(), 1);
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn suit_une_redirection_et_garde_la_plage_de_reprise() {
        let donnees = donnees_test(300 * 1024);
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { rediriger: true, ..Default::default() });
        let destination = fichier_temp("redirection");
        std::fs::write(&destination, &donnees[..100 * 1024]).unwrap();
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let options = Options { reprendre: true, segments: false };
        let resultat = telecharger(&url, &destination, options, &progres).unwrap();
        let requetes = serveur.requetes.lock().unwrap().clone();
        serveur.arreter();
        assert_eq!(resultat.octets as usize, donnees.len());
        assert_eq!(std::fs::read(&destination).unwrap(), *donnees);
        assert!(requetes.contains(&format!("bytes={}-", 100 * 1024)));
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn refuse_une_reponse_200_vide_sans_longueur() {
        let donnees = Arc::new(Vec::new());
        let serveur = serveur_test(Arc::clone(&donnees), ModeServeur { sans_longueur: true, ..Default::default() });
        let destination = fichier_temp("vide");
        let progres = Progres::nouveau();
        let url = serveur.url.clone();
        let erreur = telecharger(&url, &destination, Options::default(), &progres).unwrap_err();
        serveur.arreter();
        assert!(erreur.message.contains("vide"));
        let _ = std::fs::remove_dir_all(destination.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn recupere_un_texte_http() {
        let donnees = Arc::new(b"{\"ok\":true}".to_vec());
        let serveur = serveur_test(donnees, ModeServeur::default());
        let url = serveur.url.clone();
        let texte = recuperer_texte(&url, 1024).unwrap();
        serveur.arreter();
        assert_eq!(texte, b"{\"ok\":true}");
    }
}
