use serde::Deserialize;

#[derive(Deserialize)]
pub struct CriarServidorInput {
    pub hostname: String,
    pub ip: String,
    pub servidor_dns: Option<String>,
}