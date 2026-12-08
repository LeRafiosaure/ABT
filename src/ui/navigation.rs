//Responsable exclusivement de la construction du menu latéral
use iced::widget::{button, column, container, text};
use iced::{Element, Length};

use super::page::Page;

pub fn view(active_page: Page) -> Element<'static, Page> {
    let pages = [
        Page::Accueil,
        Page::Consommation,
        Page::Tarification,
        Page::Installation,
        Page::Production,
        Page::Simulation,
    ];

    let mut menu = column![text("ABT").size(32), text("Ask Before Taking").size(14),].spacing(12);

    for page in pages {
        let style = if page == active_page {
            button::primary
        } else {
            button::secondary
        };

        menu = menu.push(
            button(text(page.title()))
                .width(Length::Fill)
                .padding(12)
                .style(style)
                .on_press(page),
        );
    }

    container(menu)
        .width(220)
        .height(Length::Fill)
        .padding(15)
        .style(container::rounded_box)
        .into()
}
