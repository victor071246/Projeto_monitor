
use axum::{
    routing::{get, post, delete},
    Router,
};

use crate::handlers::servidores_handler::{
    criar_servidor_handler,
    listar_servidores_handler,
    buscar_servidor_handler,
    deletar_servidor_handler
};

pub fn servidores_routes() -> Router {
    Router::new()
    .route("/servidor", get(listar_servidores_handler).post(criar_servidor_handler))
    .route("/servidor/:id", get(buscar_servidor_handler).delete(deletar_servidor_handler))
}