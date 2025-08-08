use tracing::{debug, error, info, warn};
use tracing_subscriber::{fmt, EnvFilter};

pub fn init() {
    let default_filter = "info";
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));
    fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .compact()
        .init();
}

pub fn log_agent_detected(user_agent: &str) {
    warn!(user_agent = user_agent, "Agent identified");
}

pub fn log_human_detected(user_agent: &str) {
    info!(user_agent = user_agent, "Human request");
}

pub fn log_proxy(target: &str, path: &str, status: u16) {
    info!(
        target = target,
        path = path,
        status = status,
        "Proxied request"
    );
}

pub fn log_injection(rule: &str) {
    debug!(rule = rule, "Applied injection rule");
}

pub fn log_error(context: &str, err: &str) {
    error!(context = context, error = err, "Error");
}
