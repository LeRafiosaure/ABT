//fabrication des débuts de tranche
use chrono::NaiveDateTime;

#[derive(Debug)]
pub struct Tranche {
    pub debut: NaiveDateTime,
    pub consommation_kwh: f64,
    pub nature: String,
}
