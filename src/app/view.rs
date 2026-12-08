//Assemble les différents éléments de l'interface graphique
use iced::widget::{container, row, text};
use iced::{Element, Length};

use super::message::Message;
use super::state::Abt;
use crate::ui::navigation;

pub fn view(state: &Abt) -> Element<'_, Message> {
    let sidebar = navigation::view(state.active_page).map(Message::Navigate);

    let content = container(text(state.active_page.title()).size(28))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(25);

    row![sidebar, content].height(Length::Fill).into()
}
