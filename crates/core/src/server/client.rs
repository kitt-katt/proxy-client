use crate::error::{AppError, Result};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// HTTP-клиент с перебором пула доменов по кругу.
/// При каждой ошибке подключения переходит к следующему домену.
pub struct DomainPoolClient {
    domains: Vec<String>,
    current: Arc<AtomicUsize>,
    pub inner: reqwest::Client,
}

impl DomainPoolClient {
    pub fn new(domains: Vec<String>) -> Self {
        let inner = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("failed to build HTTP client");
        Self {
            domains,
            current: Arc::new(AtomicUsize::new(0)),
            inner,
        }
    }

    /// Возвращает базовый URL текущего активного домена.
    pub fn base_url(&self) -> Option<String> {
        let idx = self.current.load(Ordering::Relaxed) % self.domains.len().max(1);
        self.domains.get(idx).map(|d| Self::make_base(d))
    }

    /// Если домен уже содержит схему (http:// / https://) — использует её как есть;
    /// иначе добавляет https://. Это позволяет использовать http://localhost для разработки.
    fn make_base(domain: &str) -> String {
        if domain.starts_with("http://") || domain.starts_with("https://") {
            domain.to_string()
        } else {
            format!("https://{domain}")
        }
    }

    /// Выполняет POST-запрос, переключая домены при ошибках подключения/таймаута.
    pub async fn post<B, R>(&self, path: &str, body: &B) -> Result<R>
    where
        B: serde::Serialize,
        R: serde::de::DeserializeOwned,
    {
        if self.domains.is_empty() {
            return Err(AppError::Server("domain pool is empty".into()));
        }

        let total = self.domains.len();
        for attempt in 0..total {
            let idx = (self.current.load(Ordering::Relaxed) + attempt) % total;
            let url = format!("{}{}", Self::make_base(&self.domains[idx]), path);

            match self.inner.post(&url).json(body).send().await {
                Ok(resp) => {
                    self.current.store(idx, Ordering::Relaxed);
                    let status = resp.status();
                    if status.is_success() {
                        return Ok(resp.json::<R>().await?);
                    }
                    let text = resp.text().await.unwrap_or_default();
                    return Err(AppError::Server(format!("HTTP {status}: {text}")));
                }
                Err(e) if e.is_connect() || e.is_timeout() => {
                    tracing::warn!("domain {} unreachable: {e}", self.domains[idx]);
                    continue;
                }
                Err(e) => return Err(e.into()),
            }
        }

        Err(AppError::Server("all domains in pool are unreachable".into()))
    }
}
