DROP TABLE IF EXISTS heartbeats CASCADE;
DROP TABLE IF EXISTS agentes CASCADE;
DROP TABLE IF EXISTS servidores CASCADE;

CREATE TABLE servidores (
    id              SERIAL PRIMARY KEY,
    hostanme        TEXT NOT NULL,
    ip              INET NOT NULL,
    servidor_dns    TEXT,
    
    
    -- timestamps
    data_registro_api       TIMESTAMPTZ NOT NULL DEFAULT now(),
    data_criacao_servidor   TIMESTAMPTZ,
    
    -- estado agregado (pode ser recalculado pelos heartsbeats)
    ultima_vez_ativo        TIMESTAMPTZ,
    ultima_vez_desligado    TIMESTAMPTZ,
    
    -- métricas acumuladas
    tempo_ativo_seg                 BIGINT NOT NULL DEFAULT 0,
    tempo_ativo_total_seg_semana    BIGINT NOT NULL DEFAULT 0,
    tempo_ativo_total_dia_atual     BIGINT NOT NULL DEFAULT 0,
    tempo_inativo_seg               BIGINT NOT NULL DEFAULT 0,

    uso_ram_percent                 NUMERIC(5,2),
    uso_ram_processamento_percent   NUMERIC(5,2)
    
);


CREATE TABLE heartbeats (
    id SERIAL PRIMARY KEY,
    
    servidor_id INTEGER NOT NULL
        REFERENCES servidores(id) ON DELETE CASCADE,
        
    registrado_em           TIMESTAMPTZ NOT NULL DEFAULT now(),
    uptime_seg              BIGINT NOT NULL,
    
    uso_ram_percent         NUMERIC(5,2),
    uso_processamento_dados NUMERIC(5,2)
);

CREATE INDEX idx_heartbeats_servidor_id ON heartbeats(servidor_id);
CREATE INDEX idx_heartbeats_registrado_em ON heartbeats(registrado_em);

CREATE TABLE agentes (
    id SERIAL PRIMARY KEY,
    
    servidor_id INTEGER NOT NULL
        REFERENCES servidores(id) ON DELETE CASCADE,
        
    usuario_instalador TEXT,
    usuario_execucao   TEXT,
    
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now(),
    ultimo_contato TIMESTAMPTZ
);