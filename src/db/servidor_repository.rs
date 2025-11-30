use create::models::servidor::Servidor;
use sqlx::{Error, PgPool, pool};

//Lista todos os servidores registrados no banco
pub async fn listar_servidores(pool: &PgPool) -> Result<Vec<Servidor>, Error> {
    let servidores = sqlx::query_as!(
        Servidor,
        r#"
        SELECT id, hostname, ip, servidor_dns, 
        tempo_ativo_seg,
        tempo_ativo_total_seg_semana,
        tempo_ativo_total_dia_atual,
        tempo_inativoseg,
        ultima_vez_ativo,
        ultima_vez_desligado,
        uso_ram_ercent,
        uso_processamento_percent,
        FROM servidores
        ORDER BY id
        "#
    )
    .fetch_all(pool).await?;

    Ok(servidores)
}