//Cette page est exclusivement responsable de l'affichage. Elle ne lit pas le fichier et ne traite aucune donnée.
use std::path::Path;

use iced::Element;
use iced::widget::{button, column, text};

use crate::app::message::Message;

pub fn view(file: Option<&Path>) -> Element<'_, Message> {
    let filename = file
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("Aucun fichier sélectionné"));

    column![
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
    .spacing(20)
    .into()
}
