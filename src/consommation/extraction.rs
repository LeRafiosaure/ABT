use super::releve::Releve;

//Cette fonction associe chaque relevé à la dernière date rencontrée dans le fichier
pub fn extraire(content: &str) -> Result<Vec<Releve>, String> {
    let mut releves = Vec::new();
    let mut date = None;
    let mut entete_trouve = false;

    for (index, ligne) in content.lines().enumerate() {
        let ligne = ligne.trim();
        let numero = index + 1;

        if !entete_trouve {
            if ligne
                == "Date et heure de relève par le distributeur;Puissance atteinte (W);Nature de la donnée"
            {
                entete_trouve = true;
            }

            continue;
        }

        if ligne.is_empty() {
            continue;
        }

        let colonnes: Vec<&str> = ligne.split(';').map(str::trim).collect();

        if colonnes.len() != 3 {
            return Err(format!("Nombre de colonnes incorrect à la ligne {numero}"));
        }

        if colonnes[0].contains('/') && colonnes[1].is_empty() && colonnes[2].is_empty() {
            date = Some(colonnes[0].to_owned());
            continue;
        }

        let date_releve = date
            .as_ref()
            .ok_or_else(|| format!("Date manquante à la ligne {numero}"))?;

        let puissance_w = colonnes[1]
            .parse::<u32>()
            .map_err(|_| format!("Puissance invalide à la ligne {numero}"))?;

        if colonnes[0].is_empty() || colonnes[2].is_empty() {
            return Err(format!("Relevé incomplet à la ligne {numero}"));
        }

        releves.push(Releve {
            date: date_releve.clone(),
            heure: colonnes[0].to_owned(),
            puissance_w,
            nature: colonnes[2].to_owned(),
        });
    }

    if !entete_trouve {
        return Err("Format EDF non reconnu".to_owned());
    }

    if releves.is_empty() {
        return Err("Aucun relevé trouvé".to_owned());
    }

    Ok(releves)
}
