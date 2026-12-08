//Traite les événements et actualise l'état de l'application
use super::message::Message;
use super::state::Abt;

use crate::consommation::lecture;
use crate::ui::dialogs::csv;

pub fn update(state: &mut Abt, message: Message) {
    match message {
        Message::Navigate(page) => {
            state.active_page = page;
        }

        Message::SelectConsommationFile => {
            if let Some(path) = csv::select() {
                state.consommation_content = None;
                state.consommation_error = None;

                match lecture::lire(&path) {
                    Ok(content) => {
                        state.consommation_content = Some(content);
                    }

                    Err(error) => {
                        state.consommation_error = Some(format!("Erreur de lecture : {error}"));
                    }
                }

                state.consommation_file = Some(path);
            }
        }
    }
}
