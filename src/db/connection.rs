use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn criar_pool(database_url: &str) -> PgPool {
    PgPoolOptions::new()
}