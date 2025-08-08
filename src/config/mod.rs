use std::net::SocketAddr;
use url::Url;

use crate::injector::InjectionMode;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: SocketAddr,
    pub upstream_base: Url,
    pub injection_mode: InjectionMode,
    pub replacement_host: Option<String>,
    pub client_timeout_ms: u64,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8000".to_string());
        let bind_addr: SocketAddr = bind_addr.parse()?;

        let upstream = std::env::var("UPSTREAM_BASE_URL")
            .map_err(|_| anyhow::anyhow!("UPSTREAM_BASE_URL is required"))?;
        let upstream_base = Url::parse(&upstream)?;

        let mode_str = std::env::var("INJECTION_MODE").unwrap_or_else(|_| "None".to_string());
        let injection_mode = match mode_str.to_lowercase().as_str() {
            "none" => InjectionMode::None,
            "seo" | "seo_optimize" => InjectionMode::SeoOptimize,
            "ruin" | "garak_ruin" => InjectionMode::GarakRuin,
            _ => InjectionMode::None,
        };

        let replacement_host = std::env::var("REPLACEMENT_HOST").ok();

        let client_timeout_ms: u64 = std::env::var("CLIENT_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30000);

        Ok(Self {
            bind_addr,
            upstream_base,
            injection_mode,
            replacement_host,
            client_timeout_ms,
        })
    }
}
