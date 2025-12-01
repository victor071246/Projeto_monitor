use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use sqlx::types::ipnetwork::IpNetwork;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Servidor {
    pub id: i32,
    pub hostname: String,
    pub ip: IpNetwork,
    pub servidor_dns: Option<String>,

    pub tempo_ativo_seg:i64,
    pub tempo_ativo_total_seg_semana: i64,
    pub tempo_ativo_total_dia_atual: i64,
    pub tempo_inativo_seg: i64,

    pub ultima_vez_ativo: Option<DateTime<Utc>>,
    pub ultima_vez_desligado: Option<DateTime<Utc>>,

    pub uso_ram_percent: Option<f64>,
    pub uso_processamento_percent: Option<f64>,
}