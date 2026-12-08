//Cette page est exclusivement responsable de l'affichage. Elle ne lit pas le fichier et ne traite aucune donnée.
use std::path::Path;

use iced::widget::{button, column, scrollable, text};
use iced::{Element, Length};

use crate::app::message::Message;

pub fn view<'a>(
    file: Option<&Path>,
    content: Option<&'a str>,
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

    if let Some(content) = content {
        let preview = content.lines().take(10).collect::<Vec<_>>().join("\n");

        page = page
            .push(text("Aperçu du fichier").size(20))
            .push(text(preview).size(14));
    }

    scrollable(page).width(Length::Fill).into()
}
