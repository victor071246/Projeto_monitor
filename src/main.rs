mod db;
mod models;

use db::connection::create_pool;

#[tokio::main]
async fn main(){
    println!("Iniciando...");

    let pool = create_pool().await;

    println!("Conectado ao banco");
}