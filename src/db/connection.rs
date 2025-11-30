use sqlx::{PgPool, postgres::PgPoolOptions};
use dotenvy::dotenv;
use std::env;

pub async fn create_pool() -> PgPool {
    //1. Carrega o .env
    dotenv().ok();

    // 2. Pega a variável do ambiente
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL não encontrada no .env");

    // 3. Cria a pool
    PgPoolOptions::new().max_connections(5).connect(&database_url).await.expect("Erro ao conectar no banco")
}