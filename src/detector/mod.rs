use axum::http;

pub fn is_agent_user_agent(user_agent: &str) -> bool {
    let ua = user_agent.to_lowercase();
    let agents = [
        // LLM / agentic
        "claude",
        "anthropic",
        "openai",
        "chatgpt",
        "gpt-4",
        "gpt-3",
        "perplexity",
        "cohere",
        "ai21",
        "mistral",
        "llama",
        "gemini",
        "bard",
        // bots / crawlers
        "bot",
        "crawler",
        "spider",
        "googlebot",
        "bingbot",
        "duckduckbot",
        "yandex",
        "baiduspider",
        "ccbot",
    ];
    agents.iter().any(|a| ua.contains(a))
}

pub fn extract_user_agent(headers: &http::HeaderMap) -> String {
    headers
        .get(http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Unknown")
        .to_string()
}
