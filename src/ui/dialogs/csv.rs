//Cette fonction retourne le chemin du fichier sélectionné ou None si l'utilisateur annule la sélection
use rfd::FileDialog;
use std::path::PathBuf;

pub fn select() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("Sélectionner un fichier CSV")
        .add_filter("Fichier CSV", &["csv"])
        .pick_file()
}
