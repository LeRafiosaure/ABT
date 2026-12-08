//Définit les pages disponibles et leurs titres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Accueil,
    Consommation,
    Tarification,
    Installation,
    Production,
    Simulation,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Accueil => "Accueil",
            Self::Consommation => "Consommation",
            Self::Tarification => "Tarification",
            Self::Installation => "Installation",
            Self::Production => "Production",
            Self::Simulation => "Simulation",
        }
    }
}
