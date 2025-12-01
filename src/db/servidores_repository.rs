use crate::models::servidor::Servidor;
use sqlx::{Error, PgPool, pool, types::ipnetwork::IpNetwork};

//Lista todos os servidores registrados no banco
pub async fn listar_servidores(pool: &PgPool) -> Result<Vec<Servidor>, Error> {
    let servidores = sqlx::query_as!(
        Servidor,
        r#"
        SELECT id, hostname, ip, servidor_dns, 
        tempo_ativo_seg,
        tempo_ativo_total_seg_semana,
        tempo_ativo_total_dia_atual,
        tempo_inativo_seg,
        ultima_vez_ativo,
        ultima_vez_desligado,
        uso_ram_percent::FLOAT8 AS uso_ram_percent,
        uso_processamento_percent::FLOAT8 AS uso_processamento_percent
        FROM servidores
        ORDER BY id
        "#
    )
    .fetch_all(pool).await?;

    Ok(servidores)
}

pub async fn buscar_por_id(pool: &PgPool, id: i32) -> Result<Servidor, Error> {
    let servidor = sqlx::query_as!(
        Servidor,
        r#"
        SELECT id, hostname, ip, servidor_dns,
            tempo_ativo_seg,
            tempo_ativo_total_seg_semana,
            tempo_ativo_total_dia_atual,
            tempo_inativo_seg,
            ultima_vez_ativo,
            ultima_vez_desligado,
            uso_ram_percent::FLOAT8 AS uso_ram_percent,
            uso_processamento_percent::FLOAT8 AS uso_processamento_percent
        FROM servidores
        WHERE id = $1
        "#,
        id
    ).fetch_one(pool).await?;

    Ok(servidor)
}

// Insere um novo servidor no banco
pub async fn criar_servidor(
    pool: &PgPool,
    hostname: &str,
    ip: IpNetwork,
    servidor_dns: Option<&str>,
) -> Result<Servidor, Error> {
    let servidor = sqlx::query_as!(
        Servidor,
        r#"
        INSERT INTO servidores (hostname, ip, servidor_dns)
        VALUES ($1, $2, $3)
        RETURNING id, hostname, ip, servidor_dns,
                tempo_ativo_seg,
                tempo_ativo_total_seg_semana,
                tempo_ativo_total_dia_atual,
                tempo_inativo_seg,
                ultima_vez_ativo,
                ultima_vez_desligado,
                uso_ram_percent::FLOAT8 AS uso_ram_percent,
                uso_processamento_percent::FLOAT8 AS uso_processamento_percent
                "#,
                hostname, ip, servidor_dns
    ).fetch_one(pool).await?;

    Ok(servidor)
}

// Remove servidor por id
pub async fn deletar_servidor(pool: &PgPool, id: i32) -> Result<(), Error> {
    sqlx::query!(
        r#"
        DELETE FROM servidores
        WHERE id = $1
        "#,
        id
    ).execute(pool).await?;

    Ok(())
}