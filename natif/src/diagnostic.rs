//! Messages d'erreur guidés : titre lisible, position précise, extrait de code
//! et conseil adapté au type d'erreur.
//!
//! Les erreurs de syntaxe arrivent sous la forme
//! `ErreurSyntaxe: ligne L, colonne C: message`. Les erreurs d'exécution sont
//! formatées à partir du type (`ErreurValeur`, `ErreurNom`…) et du message.

use crate::value::canonical_error;

/// Titre lisible en français pour un type d'erreur.
pub fn titre(kind: &str) -> &'static str {
    match canonical_error(kind).unwrap_or(kind) {
        "Erreur" => "Erreur",
        "ErreurValeur" => "Valeur invalide",
        "ErreurType" => "Type incompatible",
        "ErreurNom" => "Nom introuvable",
        "ErreurIndex" => "Indice hors limites",
        "ErreurCle" => "Clé introuvable",
        "ErreurDivisionZero" => "Division par zéro",
        "ErreurFichier" => "Fichier introuvable",
        "ErreurPermission" => "Accès refusé",
        "ErreurAttribut" => "Attribut introuvable",
        "ErreurRecursion" => "Trop d'appels imbriqués",
        "ErreurSyntaxe" => "Erreur de syntaxe",
        "ErreurAssertion" => "Affirmation fausse",
        "ErreurImport" => "Import impossible",
        "ErreurDebordement" => "Dépassement de capacité",
        "ErreurArret" => "Fin de l'itération",
        "ErreurFinFichier" => "Fin de fichier inattendue",
        "InterruptionClavier" => "Interruption clavier",
        "ErreurOS" => "Erreur du système",
        "ErreurRuntime" => "Erreur d'exécution",
        "ErreurTimeout" => "Délai dépassé",
        "ErreurUnicode" => "Erreur d'encodage",
        _ => "Erreur",
    }
}

/// Extrait le premier texte entre guillemets français « … » d'un message.
fn entre_guillemets(message: &str) -> Option<&str> {
    let debut = message.find('«')? + '«'.len_utf8();
    let reste = &message[debut..];
    let fin = reste.find('»')?;
    let texte = reste[..fin].trim();
    if texte.is_empty() {
        None
    } else {
        Some(texte)
    }
}

/// Parse `ErreurSyntaxe: ligne L, colonne C: message`.
fn analyser_syntaxe(erreur: &str) -> Option<(u32, u32, String)> {
    let reste = erreur.strip_prefix("ErreurSyntaxe:")?.trim_start();
    if let Some(reste) = reste.strip_prefix("ligne ") {
        if let Some((position, message)) = reste.split_once(':') {
            let position = position.trim();
            let message = message.trim();
            if let Some((ligne, colonne)) = position.split_once(',') {
                let ligne: u32 = ligne.trim().parse().ok()?;
                let colonne: u32 = colonne
                    .trim()
                    .trim_start_matches("colonne")
                    .trim()
                    .parse()
                    .ok()?;
                return Some((ligne, colonne.max(1), message.to_string()));
            }
            let ligne: u32 = position.parse().ok()?;
            return Some((ligne, 1, message.to_string()));
        }
    }
    Some((1, 1, reste.to_string()))
}

/// Construit l'extrait de code autour de la ligne et de la colonne indiquées,
/// avec une flèche `^` sous le caractère concerné.
pub fn extrait(source: &str, ligne: u32, colonne: u32) -> Option<String> {
    let lignes: Vec<&str> = source.lines().collect();
    if lignes.is_empty() {
        return None;
    }
    let cible = (ligne.max(1) as usize - 1).min(lignes.len() - 1);
    let debut = cible.saturating_sub(1);
    let fin = (cible + 1).min(lignes.len() - 1);
    let pad = (fin + 1).to_string().len() + 1;
    let mut out = String::new();
    for (i, brute) in lignes.iter().enumerate().take(fin + 1).skip(debut) {
        let texte = brute.replace('\t', "    ");
        let numero = i + 1;
        if i == cible {
            let chars: Vec<char> = texte.chars().collect();
            let index = (colonne.max(1) as usize - 1).min(chars.len());
            let (affiche, position) = if chars.len() > 100 {
                let mut start = index.saturating_sub(40);
                let mut end = (start + 90).min(chars.len());
                if end == chars.len() {
                    start = end.saturating_sub(90);
                }
                if end < start {
                    end = start;
                }
                let morceau: String = chars[start..end].iter().collect();
                (format!("…{}…", morceau), index.saturating_sub(start) + 1)
            } else {
                (texte.clone(), index + 1)
            };
            out.push_str(&format!("{:>pad$} | {}\n", numero, affiche, pad = pad));
            out.push_str(&format!(
                "{:>pad$} | {}^\n",
                "",
                " ".repeat(position.saturating_sub(1)),
                pad = pad
            ));
        } else {
            out.push_str(&format!("{:>pad$} | {}\n", numero, texte, pad = pad));
        }
    }
    while out.ends_with('\n') {
        out.pop();
    }
    Some(out)
}

/// Conseil simple pour une erreur de syntaxe.
pub fn conseil_syntaxe(message: &str) -> String {
    let bas = message.to_lowercase();
    if bas.contains("attendu : « : »") || bas.contains("attendu : :") {
        return "Ajoutez « : » à la fin de l'en-tête (si, sinonsi, sinon, pour, tantque, déf, classe, essayer…).".to_string();
    }
    if bas.contains("attendu : « ) »") || bas.contains("attendu : )") {
        return "Ajoutez « ) » pour fermer la parenthèse ouvrante de l'appel ou du groupe.".to_string();
    }
    if bas.contains("attendu : « ] »") || bas.contains("attendu : ]") {
        return "Ajoutez « ] » pour fermer la liste ou l'indice ouvert.".to_string();
    }
    if bas.contains("attendu : « } »") || bas.contains("attendu : }") {
        return "Ajoutez « } » pour fermer l'accolade ouvrante.".to_string();
    }
    if bas.contains("chaîne de caractères non fermée") || bas.contains("chaine de caracteres non fermee") {
        return "Ajoutez le guillemet fermant (« \" » ou « ' ») à la fin du texte.".to_string();
    }
    if bas.contains("indentation") {
        return "Alignez chaque bloc sur 4 espaces par niveau, sans mélanger espaces et tabulations.".to_string();
    }
    if bas.contains("caractère inattendu") || bas.contains("caractère « \\") {
        return "Remplacez ou supprimez le caractère indiqué : il n'appartient pas à la syntaxe Frython.".to_string();
    }
    if bas.contains("nombre") {
        return "Vérifiez l'écriture du nombre : chiffres uniquement, un seul point décimal, pas de préfixe incorrect.".to_string();
    }
    if bas.contains("fin de ligne attendue") {
        return "Mettez une seule instruction par ligne, ou séparez-les par « ; ».".to_string();
    }
    if bas.contains("f-chaîne") || bas.contains("f-chaine") {
        return "Vérifiez les accolades de la f-chaîne : écrivez « {{ » et « }} » pour des accolades littérales.".to_string();
    }
    if bas.contains("nom attendu") || bas.contains("motif invalide") {
        return "Écrivez un nom valide (lettres, chiffres, tiret bas), sans mot-clé réservé.".to_string();
    }
    if bas.contains("bloc") || bas.contains("indent") {
        return "Ajoutez une ligne indentée après le « : » pour former le bloc.".to_string();
    }
    if bas.contains("attendu :") || bas.contains("attendu") {
        if let Some(attendu) = entre_guillemets(message) {
            return format!("Ajoutez « {} » à l'endroit indiqué par la flèche.", attendu);
        }
        return "Complétez l'instruction à l'endroit indiqué par la flèche.".to_string();
    }
    if bas.contains("expression") || bas.contains("accolade") || bas.contains("dans une") {
        return "Complétez l'expression pointée : il manque peut-être une valeur, un nom ou un opérateur.".to_string();
    }
    "Relisez la ligne pointée par la flèche : l'analyseur y attend une autre fin d'instruction.".to_string()
}

/// Conseil adapté au type et au message d'une erreur d'exécution.
pub fn conseil(kind: &str, message: &str) -> Option<String> {
    let canon = canonical_error(kind).unwrap_or(kind);
    let bas = message.to_lowercase();
    let nom = entre_guillemets(message);
    let texte = match canon {
        "ErreurNom" => match nom {
            Some(n) => format!(
                "Vérifiez l'orthographe de « {} » ou définissez-le avant de l'utiliser (affectation, paramètre ou import).",
                n
            ),
            None => "Vérifiez l'orthographe du nom ou définissez-le avant de l'utiliser.".to_string(),
        },
        "ErreurType" => {
            if bas.contains("argument") || bas.contains("attend") {
                "Vérifiez le nombre et le type des arguments avec type(valeur) ; convertissez au besoin avec entier(), decimal(), chaine() ou liste().".to_string()
            } else if bas.contains("opérateur") || bas.contains("operateur") {
                "Les deux valeurs n'ont pas le même type : convertissez l'une d'elles (entier(), decimal(), chaine()) avant l'opération.".to_string()
            } else {
                "Vérifiez les types avec type(valeur) ; convertissez avec entier(), decimal(), chaine() ou liste().".to_string()
            }
        }
        "ErreurValeur" => {
            if bas.contains("racine carrée") || bas.contains("racine carree") {
                "Une racine carrée n'existe que pour un nombre positif ou nul : vérifiez que la valeur est >= 0.".to_string()
            } else if bas.contains("logarithme") {
                "Un logarithme n'existe que pour un nombre strictement positif : vérifiez que la valeur est > 0.".to_string()
            } else if bas.contains("convertir") || bas.contains("entier") || bas.contains("décimal") {
                "Vérifiez que le texte ne contient que des chiffres (avec un signe éventuel et un seul point décimal).".to_string()
            } else if bas.contains("choix") || bas.contains("invalide") {
                "Vérifiez la valeur : elle n'est pas dans les choix ou les bornes acceptés par la fonction.".to_string()
            } else {
                "Vérifiez la valeur donnée et les valeurs attendues par la fonction.".to_string()
            }
        }
        "ErreurIndex" => {
            "Les indices valides vont de 0 à longueur - 1 (ou de -longueur à -1). Vérifiez aussi que la liste n'est pas vide.".to_string()
        }
        "ErreurCle" => match nom {
            Some(n) => format!(
                "La clé « {} » n'existe pas : testez « clé dans dictionnaire » ou utilisez dictionnaire.obtenir(clé, défaut).",
                n
            ),
            None => "Vérifiez que la clé existe avec « clé dans dictionnaire », ou utilisez dictionnaire.obtenir(clé, défaut).".to_string(),
        },
        "ErreurDivisionZero" => {
            "Vérifiez que le diviseur est différent de zéro avant de diviser ou de calculer un modulo.".to_string()
        }
        "ErreurAttribut" => {
            "Vérifiez le nom de l'attribut ou de la méthode ; aide(objet) affiche ce qui est disponible.".to_string()
        }
        "ErreurImport" => {
            "Vérifiez le nom du module et le dossier du script (ou FRYTHONPATH). « frython --paquets » liste les paquets installés, « frython --install NOM » en ajoute un.".to_string()
        }
        "ErreurRecursion" => {
            "Ajoutez ou corrigez la condition d'arrêt de la fonction récursive, ou remplacez-la par une boucle.".to_string()
        }
        "ErreurAssertion" => {
            "L'affirmation a échoué : vérifiez la condition testée ou le message fourni après la virgule.".to_string()
        }
        "ErreurDebordement" => {
            "Le résultat dépasse la capacité d'un entier 64 bits : utilisez decimal() pour les grands calculs.".to_string()
        }
        "ErreurFichier" => {
            "Vérifiez le chemin du fichier, son orthographe et le dossier courant.".to_string()
        }
        "ErreurPermission" => {
            "Vérifiez les droits d'accès du fichier ou du dossier, ou choisissez un autre emplacement.".to_string()
        }
        "ErreurArret" => {
            "L'itérateur est épuisé : vérifiez qu'il reste des éléments avant d'appeler suivant(), ou utilisez la valeur par défaut suivant(it, défaut).".to_string()
        }
        "ErreurFinFichier" => {
            "La saisie est terminée : vérifiez que l'entrée contient assez de lignes.".to_string()
        }
        "ErreurTimeout" => {
            "L'opération a dépassé le délai : réessayez ou augmentez la limite si la fonction le permet.".to_string()
        }
        "ErreurUnicode" => {
            "Vérifiez l'encodage du texte : Frython attend de l'UTF-8 valide.".to_string()
        }
        "ErreurOS" => {
            "Vérifiez le chemin, les droits d'accès et l'espace disque disponible.".to_string()
        }
        _ => return None,
    };
    Some(texte)
}

/// Formate une erreur de syntaxe avec position, extrait de code et conseil.
pub fn formater_source(source: &str, nom: &str, erreur: &str) -> String {
    let Some((ligne, colonne, message)) = analyser_syntaxe(erreur) else {
        return format!("Erreur de syntaxe — {}\n\n{}", nom, erreur);
    };
    let mut out = format!(
        "Erreur de syntaxe — {}, ligne {}, colonne {}\n",
        nom, ligne, colonne
    );
    if let Some(bloc) = extrait(source, ligne, colonne) {
        out.push('\n');
        out.push_str(&bloc);
        out.push('\n');
    }
    out.push_str(&format!("\nMessage : {}\n", message));
    out.push_str(&format!("Conseil : {}\n", conseil_syntaxe(&message)));
    out
}

/// Extrait la ligne et le message d'une erreur d'affirmation
/// (`ligne N : message`).
fn ligne_assertion(message: &str) -> Option<(u32, &str)> {
    let reste = message.strip_prefix("ligne ")?;
    let (numero, message) = reste.split_once(" : ")?;
    let ligne: u32 = numero.trim().parse().ok()?;
    Some((ligne, message))
}

/// Formate une erreur d'exécution : titre, fichier, extrait éventuel, message,
/// pile d'appels et conseil.
pub fn formater_execution(
    nom: &str,
    source: Option<&str>,
    kind: &str,
    message: &str,
    trace: &[String],
) -> String {
    let canon = canonical_error(kind).unwrap_or(kind);
    let mut message_affiche = message;
    let mut ligne: Option<u32> = None;
    if canon == "ErreurAssertion" {
        if let Some((l, m)) = ligne_assertion(message) {
            ligne = Some(l);
            message_affiche = m;
        }
    }
    let titre_exec = if canon == "Erreur" || canonical_error(kind).is_none() {
        "Erreur d'exécution".to_string()
    } else {
        titre(kind).to_string()
    };
    let mut entete = format!("{} — {}", titre_exec, nom);
    if let Some(l) = ligne {
        entete.push_str(&format!(", ligne {}", l));
    }
    let mut out = entete;
    out.push('\n');

    if let (Some(src), Some(l)) = (source, ligne) {
        let colonne = src
            .lines()
            .nth((l as usize).saturating_sub(1))
            .map(|texte| {
                texte
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .count() as u32
                    + 1
            })
            .unwrap_or(1);
        if let Some(bloc) = extrait(src, l, colonne) {
            out.push('\n');
            out.push_str(&bloc);
            out.push('\n');
        }
    }

    out.push('\n');
    if message_affiche.is_empty() {
        out.push_str(kind);
    } else if canon == "Erreur" {
        out.push_str(message_affiche);
    } else {
        out.push_str(&format!("{} : {}", kind, message_affiche));
    }
    out.push('\n');

    if !trace.is_empty() {
        out.push_str("\nPile d'appels (du plus ancien au plus récent) :\n");
        for f in trace {
            out.push_str(&format!("  - {}\n", f));
        }
    }
    if let Some(c) = conseil(kind, message_affiche) {
        out.push_str(&format!("\nConseil : {}\n", c));
    }
    while out.ends_with('\n') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formate_une_erreur_de_syntaxe_avec_extrait() {
        let source = "def calcul(a, b):\n    retourner a +\n";
        let rendu = formater_source(
            source,
            "calcul.fy",
            "ErreurSyntaxe: ligne 2, colonne 18: expression attendue",
        );
        assert!(rendu.contains("Erreur de syntaxe — calcul.fy, ligne 2, colonne 18"));
        assert!(rendu.contains("retourner a +"));
        assert!(rendu.contains('^'));
        assert!(rendu.contains("Message : expression attendue"));
        assert!(rendu.contains("Conseil :"));
    }

    #[test]
    fn conseil_pour_un_nom_introuvable() {
        let c = conseil("ErreurNom", "le nom « total » n'est pas défini").unwrap();
        assert!(c.contains("« total »"));
    }

    #[test]
    fn formate_une_erreur_d_execution_avec_pile() {
        let rendu = formater_execution(
            "programme.fy",
            Some("afficher(1 / 0)\n"),
            "ErreurDivisionZero",
            "division par zéro",
            &["calcul".to_string()],
        );
        assert!(rendu.contains("Division par zéro — programme.fy"));
        assert!(rendu.contains("ErreurDivisionZero : division par zéro"));
        assert!(rendu.contains("  - calcul"));
        assert!(rendu.contains("Conseil :"));
    }

    #[test]
    fn formate_une_assertion_avec_sa_ligne() {
        let source = "x = 1\nx = 2\naffirmer x == 3, \"x doit valoir 3\"\n";
        let rendu = formater_execution(
            "test.fy",
            Some(source),
            "ErreurAssertion",
            "ligne 3 : x doit valoir 3",
            &[],
        );
        assert!(rendu.contains("Affirmation fausse — test.fy, ligne 3"));
        assert!(rendu.contains("affirmer x == 3"));
        assert!(rendu.contains("ErreurAssertion : x doit valoir 3"));
    }

    #[test]
    fn formate_un_type_d_erreur_personnalise() {
        let rendu = formater_execution(
            "config.fy",
            None,
            "ErreurConfiguration",
            "clé « port » manquante",
            &[],
        );
        assert!(rendu.contains("Erreur d'exécution — config.fy"));
        assert!(rendu.contains("ErreurConfiguration : clé « port » manquante"));
    }
}
