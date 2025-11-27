CREATE TABLE servidores (
	id							SERIAL PRIMARY KEY,
	hostname					TEXT	NOT NULL,
	ip							INET	NOT NULL,
	servidor_dns				TEXT,

	-- exibido em segundos
	tempo_ativo_total_seg		BIGINT	NOT NULL DEFAULT 0,
	tempo_desligado_total_seg 	BIGINT	NOT NULL DEFAULT 0,

	ultima_vez_ativo			TIMESTAMPTZ,
	ultima_vez_desligado		TIMESTAMPTZ,

	data_registro_api			TIMESTAMPTZ NOT NULL DEFAULT now(),
	data_criacao_servidor		TIMESTAMPTZ,

	-- métricas
	uso_ram_percent				NUMERIC(5,2),
	uso_processamento_percent	NUMERIC(5,2)
);

ALTER TABLE servidores
	ADD COLUMN tempo_ativo_seg 				BIGINT NOT NULL DEFAULT 0,
	ADD COLUMN tempo_ativo_total_seg_semana BIGINT NOT NULL DEFAULT 0,
	ADD COLUMN tempo_ativo_total_dia_atual  BIGINT NOT NULL DEFAULT 0,
	ADD COLUMN tempo_inativoseg 			BIGINT NOT NULL DEFAULT 0;

ALTER TABLE servidores
	DROP COLUMN tempo_ativo_total_seg,
	DROP COLUMN tempo_desligado_total_seg;


SELECT tablename
FROM pg_tables
WHERE schemaname = 'public';

SELECT * FROM servidores;

SELECT schemaname, tablename
FROM pg_tables
ORDER BY schemaname, tablename;