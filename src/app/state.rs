// Contient l'état général de l'application
use std::path::PathBuf;

use crate::consommation::releve::Releve;
use crate::ui::page::Page;

#[derive(Default)]
pub struct Abt {
    pub active_page: Page,
    pub consommation_file: Option<PathBuf>,
    pub consommation_releves: Vec<Releve>,
    pub consommation_error: Option<String>,
}
