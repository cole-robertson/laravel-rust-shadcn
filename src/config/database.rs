use std::path::Path;

use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    let central_url = env
        .get::<String>("CENTRAL_DATABASE_URL")
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "sqlite://storage/database/central.sqlite3?mode=rwc".to_owned());

    if let Some(path) = central_url
        .strip_prefix("sqlite://")
        .and_then(|rest| rest.split('?').next())
        && let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }

    if env
        .get::<String>("DB_CONNECTION")
        .filter(|value| !value.trim().is_empty())
        .is_none()
    {
        database.default = "central".to_owned();
    }

    database
        .add_connection("central", ConnectionConfig::new(central_url))
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
        )
        .apply_env(env);

    database
}
