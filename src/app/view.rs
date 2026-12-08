//Assemble les différents éléments de l'interface graphique
use iced::widget::{container, row, text};
use iced::{Element, Length};

use super::message::Message;
use super::state::Abt;

use crate::ui::navigation;
use crate::ui::page::Page;
use crate::ui::pages::consommation;

pub fn view(state: &Abt) -> Element<'_, Message> {
    let sidebar = navigation::view(state.active_page).map(Message::Navigate);

    let page_content: Element<'_, Message> = match state.active_page {
        Page::Consommation => consommation::view(
            state.consommation_file.as_deref(),
            state.consommation_content.as_deref(),
            state.consommation_error.as_deref(),
        ),

        page => text(page.title()).size(28).into(),
    };

    let content = container(page_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(25);

    row![sidebar, content].height(Length::Fill).into()
}
