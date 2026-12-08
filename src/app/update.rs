//Traite les événements et actualise l'état de l'application
use super::message::Message;
use super::state::Abt;
use crate::consommation::{conversion, extraction, lecture, tri};
use crate::ui::dialogs::csv;

pub fn update(state: &mut Abt, message: Message) {
    match message {
        Message::Navigate(page) => {
            state.active_page = page;
        }

        Message::SelectConsommationFile => {
            if let Some(path) = csv::select() {
                state.consommation_releves.clear();
                state.consommation_error = None;

                let resultat = lecture::lire(&path)
                    .map_err(|error| format!("Erreur de lecture : {error}"))
                    .and_then(|content| extraction::extraire(&content))
                    .and_then(conversion::convertir);

                match resultat {
                    Ok(mut tranches) => {
                        tri::trier(&mut tranches);

                        state.consommation_releves = tranches;
                    }

                    Err(error) => {
                        state.consommation_error = Some(error);
                    }
                }

                state.consommation_file = Some(path);
            }
        }
    }
}
