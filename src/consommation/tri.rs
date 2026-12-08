//remet les tranches dans l'ordre chronologique
use super::tranche::Tranche;

pub fn trier(tranches: &mut [Tranche]) {
    tranches.sort_by_key(|tranche| tranche.debut);
}
