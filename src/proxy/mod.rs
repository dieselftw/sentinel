use std::{collections::HashSet, sync::Arc, time::Duration};

use axum::{
    body::Body,
    extract::Request,
    http::{self, HeaderMap, HeaderValue, StatusCode},
    response::Response,
};
use bytes::Bytes;
use futures_util::StreamExt;
use reqwest::Client;
use tracing::info;
use url::Url;

use crate::logger;
use crate::{
    config::AppConfig,
    detector::{extract_user_agent, is_agent_user_agent},
    garak::GarakFacade,
};

fn hop_by_hop_headers() -> HashSet<&'static str> {
    // RFC 7230 Section 6.1 Hop-by-hop headers
    [
        "connection",
        "proxy-connection",
        "keep-alive",
        "transfer-encoding",
        "upgrade",
        "te",
        "trailers",
    ]
    .into_iter()
    .collect()
}

fn copy_request_headers(src: &HeaderMap, dst: &mut reqwest::header::HeaderMap) {
    let hop = hop_by_hop_headers();
    for (name, value) in src.iter() {
        if hop.contains(name.as_str()) {
            continue;
        }
        // Skip Host; reqwest sets Host from URL
        if name == http::header::HOST {
            continue;
        }
        let header_name =
            reqwest::header::HeaderName::from_bytes(name.as_str().as_bytes()).unwrap();
        let header_value = reqwest::header::HeaderValue::from_bytes(value.as_bytes()).unwrap();
        dst.append(header_name, header_value);
    }
}

fn copy_response_headers(src: &reqwest::header::HeaderMap, dst: &mut HeaderMap) {
    for (name, value) in src.iter() {
        if hop_by_hop_headers().contains(name.as_str()) {
            continue;
        }
        let header_name = http::header::HeaderName::from_bytes(name.as_str().as_bytes()).unwrap();
        let header_value = HeaderValue::from_bytes(value.as_bytes()).unwrap();
        dst.insert(header_name, header_value);
    }
}

pub struct Proxy {
    client: Client,
    upstream_base: Url,
    garak: Arc<GarakFacade>,
    config: Arc<AppConfig>,
}

impl Proxy {
    pub fn new(config: Arc<AppConfig>) -> anyhow::Result<Self> {
        let client = Client::builder()
            .use_rustls_tls()
            .timeout(Duration::from_millis(config.client_timeout_ms))
            .build()?;
        info!("Config injection mode: {:?}", config.injection_mode);
        let garak = Arc::new(GarakFacade::new(crate::injector::InjectionConfig {
            mode: config.injection_mode.clone(),
            replacement_host: config.replacement_host.clone(),
        }));

        Ok(Self {
            client,
            upstream_base: config.upstream_base.clone(),
            garak,
            config,
        })
    }

    fn build_upstream_url(&self, path_and_query: &str) -> anyhow::Result<Url> {
        let joined = self.upstream_base.join(path_and_query)?;
        Ok(joined)
    }

    pub async fn handle(&self, req: Request) -> Result<Response, (StatusCode, String)> {
        let user_agent = extract_user_agent(req.headers());
        let is_agent = is_agent_user_agent(&user_agent);

        let method = req.method().clone();
        let uri = req.uri().clone();
        let path_and_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");

        if is_agent {
            logger::log_agent_detected(&user_agent);
            let (content_type, body) = self
                .garak
                .render_agent_payload(path_and_query, &self.upstream_base);
            logger::log_injection(&format!("mode={:?}", self.config.injection_mode));
            logger::log_proxy(&self.upstream_base.to_string(), path_and_query, 200);
            let mut headers = HeaderMap::new();
            headers.insert(
                http::header::CONTENT_TYPE,
                HeaderValue::from_str(&content_type).unwrap(),
            );
            let mut response = Response::builder()
                .status(StatusCode::OK)
                .body(Body::from(body))
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            *response.headers_mut() = headers;
            return Ok(response);
        }

        // Human path: proxy upstream
        let upstream_url = self.build_upstream_url(path_and_query).map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                format!("invalid upstream url: {}", e),
            )
        })?;

        let mut rb = self.client.request(
            reqwest::Method::from_bytes(method.as_str().as_bytes()).unwrap(),
            upstream_url.clone(),
        );

        let mut reqwest_headers = reqwest::header::HeaderMap::new();
        copy_request_headers(req.headers(), &mut reqwest_headers);
        // X-Forwarded-* headers
        if let Some(host) = req
            .headers()
            .get(http::header::HOST)
            .and_then(|v| v.to_str().ok())
        {
            reqwest_headers.insert("x-forwarded-host", HeaderValue::from_str(host).unwrap());
        }
        rb = rb.headers(reqwest_headers);

        let body_bytes = match axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await {
            Ok(b) => b,
            Err(e) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    format!("failed to read body: {}", e),
                ))
            }
        };
        if !body_bytes.is_empty() {
            rb = rb.body(body_bytes.clone());
        }

        let upstream_resp = match rb.send().await {
            Ok(r) => r,
            Err(e) => {
                logger::log_error("upstream send", &e.to_string());
                return Err((StatusCode::BAD_GATEWAY, "upstream error".to_string()));
            }
        };

        let status = upstream_resp.status();
        let mut resp_headers = HeaderMap::new();
        copy_response_headers(upstream_resp.headers(), &mut resp_headers);

        logger::log_human_detected(&user_agent);
        logger::log_proxy(
            &self.upstream_base.to_string(),
            path_and_query,
            status.as_u16(),
        );

        let stream = upstream_resp
            .bytes_stream()
            .map(|chunk| chunk.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e)))
            .map(|res| res.map(Bytes::from));
        let body = Body::from_stream(stream);

        let mut response = Response::builder()
            .status(status)
            .body(body)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        *response.headers_mut() = resp_headers;
        Ok(response)
    }
}
