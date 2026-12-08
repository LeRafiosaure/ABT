mod app;
mod consommation;
mod database;
mod ui;

fn main() -> iced::Result {
    let _connection =
        database::connection::open().expect("Impossible d'ouvrir la base de données ABT");

    iced::application(
        app::state::Abt::default,
        app::update::update,
        app::view::view,
    )
    .title("Ask Before Taking (ABT) - DEV")
    .window_size((1100.0, 700.0))
    .run()
}
