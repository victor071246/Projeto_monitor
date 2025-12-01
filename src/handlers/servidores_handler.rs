use axum::{
    extract::{State, Path},
    Json,
};
use axum::http::StatusCode;
use sqlx::PgPool;
use sqlx::types::ipnetwork::IpNetwork;

use crate::dtos::criar_servidor_input::CriarServidorInput;
use crate::models::servidor::Servidor;
use crate::db::servidores_repository;

pub async fn criar_servidor_handler(
    State(pool): State<PgPool>,
    Json(input): Json<CriarServidorInput>,
) -> Result<Json<Servidor>,StatusCode> {

    // 1) Valida e converte IP
    let ip: IpNetwork = input.ip.parse().map_err(|_| StatusCode::BAD_REQUEST)?;

    // 2) Chama o repository
    let servidor = servidores_repository::criar_servidor(
        &pool,
        &input.hostname,
        ip,
        input.servidor_dns.as_deref(),
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 3) Retorna JSON
    Ok(Json(servidor))
}