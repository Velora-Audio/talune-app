//! O cliente HTTP que o GPUI usa para carregar imagens (`img()`).
//! Sem `set_http_client`, toda capa remota falha. As chamadas da API
//! TIDAL continuam no `talune_tidal` (tokens próprios).

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::App;
use gpui_kit::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};

pub struct AppHttpClient {
    client: reqwest::Client,
}

impl AppHttpClient {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent(crate::session::USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("o cliente HTTP das imagens");
        Self { client }
    }
}

type SendFuture = std::pin::Pin<
    Box<dyn std::future::Future<Output = anyhow::Result<Response<AsyncBody>>> + Send>,
>;

impl HttpClient for AppHttpClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, request: Request<AsyncBody>) -> SendFuture {
        let client = self.client.clone();
        Box::pin(async move {
            let (parts, _body) = request.into_parts();
            let method = reqwest::Method::from_bytes(parts.method.as_str().as_bytes())?;
            let url = parts.uri.to_string();
            crate::runtime::spawn(async move {
                let mut request = client.request(method, url.clone());
                for (name, value) in parts.headers.iter() {
                    request = request.header(name.as_str(), value.as_bytes());
                }
                let response = request.send().await?;
                let status = response.status().as_u16();
                if !(200..300).contains(&status) {
                    anyhow::bail!("imagem HTTP {status} para {url}");
                }
                let headers = response.headers().clone();
                let content_type = headers
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or_default()
                    .split(';')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase();
                if !matches!(
                    content_type.as_str(),
                    "image/jpeg" | "image/png" | "image/webp"
                ) {
                    anyhow::bail!(
                        "content-type de imagem não suportado: {content_type} para {url}"
                    );
                }
                let bytes = response.bytes().await?;
                let mut builder = Response::builder().status(status);
                builder
                    .headers_mut()
                    .expect("resposta http com headers")
                    .extend(headers);
                Ok::<Response<AsyncBody>, anyhow::Error>(
                    builder.body(AsyncBody::from(bytes.to_vec()))?,
                )
            })
            .await
            .map_err(anyhow::Error::from)?
        })
    }
}

pub fn install(cx: &mut App) {
    cx.set_http_client(Arc::new(AppHttpClient::new()));
}
