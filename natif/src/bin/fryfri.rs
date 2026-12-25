//! Fryfri — point d'entrée du binaire.
//!
//! Le code d'installation et de gestion des paquets vit dans le module partagé
//! `frython::fryfri`, utilisé aussi par `frython --install`.

fn main() {
    frython::fryfri::lancer_cli();
}
