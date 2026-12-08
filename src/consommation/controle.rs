//la fonction recherche les tranches manquantes ou en doubles en supposant que les données sont triées
use super::tranche::Tranche;

#[derive(Debug, Default)]
pub struct Controle {
    pub doublons: usize,
    pub manquantes: usize,
}

pub fn analyser(tranches: &[Tranche]) -> Controle {
    let mut controle = Controle::default();

    for paire in tranches.windows(2) {
        let ecart = paire[1].debut - paire[0].debut;
        let minutes = ecart.num_minutes();

        if minutes == 0 {
            controle.doublons += 1;
        } else if minutes > 30 {
            controle.manquantes += (minutes / 30 - 1) as usize;
        }
    }

    controle
}
