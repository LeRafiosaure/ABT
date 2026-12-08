//Ce fichier sera exclusivement responsable de l'ouverture de la connexion à SQLite
use rusqlite::{Connection, Result};

pub fn open() -> Result<Connection> {
    Connection::open("abt.db")
}
