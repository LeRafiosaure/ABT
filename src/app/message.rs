//Définit les événements que l'application peut recevoir
use crate::ui::page::Page;

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    SelectConsommationFile,
}
