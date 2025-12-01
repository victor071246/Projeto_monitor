mod db;
mod models;
mod dtos;
mod handlers;
mod routes;


use db::connection::create_pool;
use db::servidores_repository::*;
use tokio;



#[tokio::main]
async fn main(){

}