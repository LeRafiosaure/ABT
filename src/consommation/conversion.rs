//responsable de la convertion des données dans le bon format
use chrono::{Duration, NaiveDateTime, Timelike};

use super::releve::Releve;
use super::tranche::Tranche;

pub fn convertir(releves: Vec<Releve>) -> Result<Vec<Tranche>, String> {
    releves.into_iter().map(convertir_releve).collect()
}

fn convertir_releve(releve: Releve) -> Result<Tranche, String> {
    let date_heure = format!("{} {}", releve.date, releve.heure);

    let fin = NaiveDateTime::parse_from_str(&date_heure, "%d/%m/%Y %H:%M:%S")
        .map_err(|_| format!("Date ou heure invalide : {date_heure}"))?;

    if fin.minute() % 30 != 0 || fin.second() != 0 {
        return Err(format!("Horaire hors demi-heure : {date_heure}"));
    }

    let debut = fin - Duration::minutes(30);

    let consommation_kwh = f64::from(releve.puissance_w) / 2000.0;

    Ok(Tranche {
        debut,
        consommation_kwh,
        nature: releve.nature,
    })
}
