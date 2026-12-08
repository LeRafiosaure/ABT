//Traite les événements et actualise l'état de l'application
use super::message::Message;
use super::state::Abt;

pub fn update(state: &mut Abt, message: Message) {
    match message {
        Message::Navigate(page) => {
            state.active_page = page;
        }
    }
}
