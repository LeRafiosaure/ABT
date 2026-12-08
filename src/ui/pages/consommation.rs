//Cette page est exclusivement responsable de l'affichage. Elle ne lit pas le fichier et ne traite aucune donnée.
use std::path::Path;

use iced::widget::{button, column, scrollable, text};
use iced::{Element, Length};

use crate::app::message::Message;
use crate::consommation::controle;
use crate::consommation::tranche::Tranche;

pub fn view<'a>(
    file: Option<&Path>,
    releves: &[Tranche],
    error: Option<&'a str>,
) -> Element<'a, Message> {
    let filename = file
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("Aucun fichier sélectionné"));

    let mut page = column![
        text("Consommation").size(28),
        text(
            "Importez vos relevés de consommation \
             électrique EDF à la demi-heure."
        ),
        button("Sélectionner un fichier CSV")
            .padding(12)
            .on_press(Message::SelectConsommationFile),
        text(filename),
    ]
    .spacing(20);

    if let Some(error) = error {
        page = page.push(text(error));
    }

    if !releves.is_empty() {
        page = page.push(text(format!("Nombre de relevés : {}", releves.len())));

        let bilan = controle::analyser(releves);

        if let (Some(premiere), Some(derniere)) = (releves.first(), releves.last()) {
            page = page
                .push(text(format!(
                    "Première tranche : {}",
                    premiere.debut.format("%d/%m/%Y %H:%M")
                )))
                .push(text(format!(
                    "Dernière tranche : {}",
                    derniere.debut.format("%d/%m/%Y %H:%M")
                )));
        }

        page = page
            .push(text(format!("Doublons détectés : {}", bilan.doublons)))
            .push(text(format!(
                "Tranches manquantes détectées : {}",
                bilan.manquantes
            )));
        let mut apercu = column![].spacing(5);

        for tranche in releves.iter().take(10) {
            apercu = apercu.push(text(format!(
                "{} | {:.4} kWh | {}",
                tranche.debut.format("%d/%m/%Y %H:%M"),
                tranche.consommation_kwh,
                tranche.nature
            )));
        }

        page = page.push(text("Aperçu des tranches").size(20)).push(apercu);
    }

    scrollable(page).width(Length::Fill).into()
}
