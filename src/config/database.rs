use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://atlas@127.0.0.1:55432/atlas_quizz").acquire_timeout(5.seconds()),
        )
        .apply_env(env);

    database
}
