//Cette fonction est exclusivement responsable de la lecture du fichier.
use std::fs;
use std::io;
use std::path::Path;

use encoding_rs::WINDOWS_1252;

pub fn lire(path: &Path) -> io::Result<String> {
    let bytes = fs::read(path)?;

    if let Ok(content) = std::str::from_utf8(&bytes) {
        return Ok(content.to_owned());
    }

    let (content, _, _) = WINDOWS_1252.decode(&bytes);

    Ok(content.into_owned())
}
