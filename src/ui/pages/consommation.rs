//Cette page est exclusivement responsable de l'affichage. Elle ne lit pas le fichier et ne traite aucune donnée.
use std::path::Path;

use iced::widget::{button, column, scrollable, text};
use iced::{Element, Length};

use crate::app::message::Message;
use crate::consommation::releve::Releve;

pub fn view<'a>(
    file: Option<&Path>,
    releves: &[Releve],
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

        let mut apercu = column![].spacing(5);

        for releve in releves.iter().take(10) {
            apercu = apercu.push(text(format!(
                "{} | {} | {} W | {}",
                releve.date, releve.heure, releve.puissance_w, releve.nature
            )));
        }

        page = page.push(text("Aperçu des relevés").size(20)).push(apercu);
    }

    scrollable(page).width(Length::Fill).into()
}
