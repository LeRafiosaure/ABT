// Contient l'état général de l'application
use std::path::PathBuf;

use crate::consommation::tranche::Tranche;
use crate::ui::page::Page;

#[derive(Default)]
pub struct Abt {
    pub active_page: Page,
    pub consommation_file: Option<PathBuf>,
    pub consommation_releves: Vec<Tranche>,
    pub consommation_error: Option<String>,
}
