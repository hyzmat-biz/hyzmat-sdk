use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::BuildHasher;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderValue, RETRY_AFTER, USER_AGENT};
use reqwest::{Body, Method, RequestBuilder, Response, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::HyzmatError;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_MAX_RETRIES: u32 = 2;
const MAX_WAIT: Duration = Duration::from_secs(60);
const RETRY_STATUS: [u16; 6] = [408, 429, 500, 502, 503, 504];

/// What is fixed for one service.
#[derive(Debug, Clone, Copy)]
pub struct ServiceConfig {
    /// For the `User-Agent`, for example `sms`.
    pub service: &'static str,
    /// The version of the service crate.
    pub version: &'static str,
    /// The public server address.
    pub base_url: &'static str,
    /// The environment variable with the key.
    pub env: &'static str,
}

/// What a caller can change. Every service builder fills one of these.
#[derive(Clone, Default)]
pub struct Options {
    /// The API key. Without it, the environment variable of the service is used.
    pub api_key: Option<String>,
    /// Another server address, for example in tests.
    pub base_url: Option<String>,
    /// Time limit of one attempt. Default 30 seconds.
    pub timeout: Option<Duration>,
    /// How often a safe request is tried again. Default 2.
    pub max_retries: Option<u32>,
    /// Another HTTP client, for example with a proxy.
    pub http_client: Option<reqwest::Client>,
}

impl fmt::Debug for Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Options")
            .field("api_key", &self.api_key.as_ref().map(|_| "[hidden]"))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

/// The value of an environment variable, unless it is missing or empty.
pub fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// The HTTP client of one service. Cheap to clone.
#[derive(Clone)]
pub struct Core {
    inner: Arc<Inner>,
}

struct Inner {
    base_url: String,
    authorization: HeaderValue,
    agent: String,
    timeout: Duration,
    max_retries: u32,
    http: reqwest::Client,
}

impl fmt::Debug for Core {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Core")
            .field("base_url", &self.inner.base_url)
            .field("timeout", &self.inner.timeout)
            .field("max_retries", &self.inner.max_retries)
            .finish_non_exhaustive()
    }
}

impl Core {
    /// Builds the client, or says why it cannot (`missing_key`, `invalid_key`, `invalid_base_url`).
    pub fn new(config: &ServiceConfig, options: Options) -> Result<Self, HyzmatError> {
        let key = options
            .api_key
            .or_else(|| env_var(config.env))
            .map(|key| key.trim().to_owned())
            .filter(|key| !key.is_empty())
            .ok_or_else(|| {
                let message = format!("No API key: pass one or set {}.", config.env);
                HyzmatError::new(0, "missing_key", message)
            })?;
        // `HeaderValue` alone is not enough: newer versions of `http` take letters outside ASCII.
        let mut authorization = HeaderValue::from_str(&format!("Bearer {key}"))
            .ok()
            .filter(|_| {
                key.bytes()
                    .all(|byte| byte.is_ascii_graphic() || byte == b' ')
            })
            .ok_or_else(|| {
                let message = "The API key has characters that cannot be sent.";
                HyzmatError::new(0, "invalid_key", message)
            })?;
        authorization.set_sensitive(true);

        let base_url = options.base_url.as_deref().unwrap_or(config.base_url);
        let base_url = base_url.trim_end_matches('/').to_owned();
        if !Url::parse(&base_url).is_ok_and(|url| matches!(url.scheme(), "http" | "https")) {
            let message = "The base URL must start with http:// or https://.";
            return Err(HyzmatError::new(0, "invalid_base_url", message));
        }

        let http = match options.http_client {
            Some(client) => client,
            None => reqwest::Client::builder().build().map_err(|error| {
                HyzmatError::new(0, "network", "The HTTP client could not start.")
                    .with_source(error)
            })?,
        };

        Ok(Self {
            inner: Arc::new(Inner {
                base_url,
                authorization,
                agent: format!("hyzmat-{}-rust/{}", config.service, config.version),
                timeout: options.timeout.unwrap_or(DEFAULT_TIMEOUT),
                max_retries: options.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
                http,
            }),
        })
    }

    /// The server address without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    /// Sends the call and reads the JSON answer.
    pub async fn json<T: DeserializeOwned>(&self, call: Call) -> Result<T, HyzmatError> {
        let (status, bytes) = self.send(call).await?;
        let text: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
        serde_json::from_slice(text).map_err(|error| {
            let message = "The server sent an answer that could not be read.";
            HyzmatError::new(status, "invalid_response", message).with_source(error)
        })
    }

    /// Sends the call and ignores the answer body.
    pub async fn empty(&self, call: Call) -> Result<(), HyzmatError> {
        self.send(call).await.map(drop)
    }

    /// Sends the call and returns the answer as text.
    pub async fn text(&self, call: Call) -> Result<String, HyzmatError> {
        let (_, bytes) = self.send(call).await?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Sends the call and returns the answer as it is.
    pub async fn bytes(&self, call: Call) -> Result<Vec<u8>, HyzmatError> {
        let call = Call {
            accept: "*/*",
            ..call
        };
        self.send(call).await.map(|(_, bytes)| bytes)
    }

    fn request(&self, call: Call) -> Result<RequestBuilder, HyzmatError> {
        // An empty part, `.` or `..` would silently reach another route.
        let mut parts = call.path.split('/').skip(1);
        if parts.any(|part| matches!(part, "" | "." | "..")) {
            let message = "An id is empty or is not a valid id.";
            return Err(HyzmatError::new(0, "invalid_argument", message));
        }
        let mut url =
            Url::parse(&format!("{}{}", self.inner.base_url, call.path)).map_err(|error| {
                HyzmatError::new(0, "invalid_argument", "The request address is not valid.")
                    .with_source(error)
            })?;
        if !call.query.is_empty() {
            url.query_pairs_mut().extend_pairs(&call.query);
        }
        let mut request = self
            .inner
            .http
            .request(call.method, url)
            .timeout(call.timeout.unwrap_or(self.inner.timeout))
            .header(ACCEPT, call.accept)
            .header(USER_AGENT, &self.inner.agent)
            .header(AUTHORIZATION, self.inner.authorization.clone());
        if let Some(content_type) = call.content_type {
            request = request.header(CONTENT_TYPE, content_type);
        }
        if let Some(key) = call.idempotency_key {
            request = request.header("Idempotency-Key", key);
        }
        if let Some(body) = call.body {
            request = request.body(body);
        }
        Ok(request)
    }

    async fn send(&self, call: Call) -> Result<(u16, Vec<u8>), HyzmatError> {
        let safe = (call.method != Method::POST && call.method != Method::PATCH)
            || call.idempotency_key.is_some();
        let mut request = self.request(call)?;
        let mut attempt = 0;
        loop {
            // A streamed body cannot be cloned, so it is sent only once.
            let spare = if safe && attempt < self.inner.max_retries {
                request.try_clone()
            } else {
                None
            };
            let (next, wait) = match request.send().await {
                Ok(response) if response.status().is_success() => {
                    let status = response.status().as_u16();
                    match response.bytes().await {
                        Ok(bytes) => return Ok((status, bytes.to_vec())),
                        Err(error) => match spare {
                            Some(next) => (next, backoff(attempt)),
                            None => return Err(transport_error(error)),
                        },
                    }
                }
                Ok(response) => {
                    let wait = retry_after(&response).unwrap_or_else(|| backoff(attempt));
                    match spare {
                        // A longer wait is a used-up quota, not a busy moment.
                        Some(next)
                            if RETRY_STATUS.contains(&response.status().as_u16())
                                && wait <= MAX_WAIT =>
                        {
                            (next, wait)
                        }
                        _ => return Err(api_error(response).await),
                    }
                }
                Err(error) => match spare {
                    Some(next) => (next, backoff(attempt)),
                    None => return Err(transport_error(error)),
                },
            };
            tokio::time::sleep(wait).await;
            request = next;
            attempt += 1;
        }
    }
}

/// One request, before the core adds the key and the retries.
#[derive(Debug)]
pub struct Call {
    method: Method,
    path: String,
    query: Vec<(String, String)>,
    content_type: Option<String>,
    idempotency_key: Option<String>,
    body: Option<Body>,
    accept: &'static str,
    timeout: Option<Duration>,
}

impl Call {
    fn new(method: Method, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            query: Vec::new(),
            content_type: None,
            idempotency_key: None,
            body: None,
            accept: "application/json",
            timeout: None,
        }
    }

    /// A `GET` of a path that starts with `/`.
    pub fn get(path: impl Into<String>) -> Self {
        Self::new(Method::GET, path)
    }

    /// A `POST` of a path that starts with `/`.
    pub fn post(path: impl Into<String>) -> Self {
        Self::new(Method::POST, path)
    }

    /// A `PUT` of a path that starts with `/`.
    pub fn put(path: impl Into<String>) -> Self {
        Self::new(Method::PUT, path)
    }

    /// A `PATCH` of a path that starts with `/`.
    pub fn patch(path: impl Into<String>) -> Self {
        Self::new(Method::PATCH, path)
    }

    /// A `DELETE` of a path that starts with `/`.
    pub fn delete(path: impl Into<String>) -> Self {
        Self::new(Method::DELETE, path)
    }

    /// Adds every field of `params` to the query. Empty fields are left out, lists are joined with commas.
    pub fn query(mut self, params: &impl Serialize) -> Result<Self, HyzmatError> {
        if let Value::Object(fields) = serde_json::to_value(params).map_err(encode_error)? {
            for (name, value) in fields {
                if let Some(text) = query_value(&value) {
                    self.query.push((name, text));
                }
            }
        }
        Ok(self)
    }

    /// Sends `body` as JSON.
    pub fn json(mut self, body: &impl Serialize) -> Result<Self, HyzmatError> {
        let bytes = serde_json::to_vec(body).map_err(encode_error)?;
        self.body = Some(bytes.into());
        self.content_type = Some("application/json".to_owned());
        Ok(self)
    }

    /// Sends `body` as it is.
    pub fn body(mut self, body: impl Into<Body>, content_type: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self.content_type = Some(content_type.into());
        self
    }

    /// Another time limit for this call.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Makes a `POST` safe to repeat.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

fn query_value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(query_value)
                .collect::<Vec<_>>()
                .join(","),
        ),
        other => Some(other.to_string()),
    }
}

fn encode_error(error: serde_json::Error) -> HyzmatError {
    HyzmatError::new(
        0,
        "invalid_argument",
        "The request could not be written as JSON.",
    )
    .with_source(error)
}

/// A part of a path, safely encoded.
pub fn segment(value: impl fmt::Display) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    for byte in value.to_string().bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    out
}

/// Waits. For clients that ask again and again.
pub async fn pause(duration: Duration) {
    tokio::time::sleep(duration).await;
}

fn random_u64() -> u64 {
    // Every `RandomState` has fresh random keys, so this needs no extra dependency.
    RandomState::new().hash_one(0_u8)
}

/// A new key for the `Idempotency-Key` header, in the form of a UUID.
pub fn idempotency_key() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hash = Sha256::new();
    hash.update(random_u64().to_le_bytes());
    hash.update(random_u64().to_le_bytes());
    hash.update(COUNTER.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    hash.update(std::process::id().to_le_bytes());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    hash.update(now.as_nanos().to_le_bytes());
    let digest = hash.finalize();

    let mut bytes = [0_u8; 16];
    for (target, source) in bytes.iter_mut().zip(digest.iter()) {
        *target = *source;
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex = format!("{:032x}", u128::from_be_bytes(bytes));
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// 0.5 s × 2^attempt, spread by ±25 %.
fn backoff(attempt: u32) -> Duration {
    let spread = 0.75 + (random_u64() % 1000) as f64 / 2000.0;
    let seconds = 0.5 * f64::from(2_u32.saturating_pow(attempt.min(10))) * spread;
    Duration::from_secs_f64(seconds).min(MAX_WAIT)
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds: f64 = response
        .headers()
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Duration::try_from_secs_f64(seconds).ok()
}

fn transport_error(error: reqwest::Error) -> HyzmatError {
    let (code, message) = if error.is_timeout() {
        ("timeout", "The server did not answer in time.")
    } else if error.is_builder() {
        (
            "invalid_argument",
            "The request could not be built. Check the values you passed.",
        )
    } else {
        ("network", "The server could not be reached.")
    };
    // The URL can carry phone numbers or search texts: keep it out of logs.
    HyzmatError::new(0, code, message).with_source(error.without_url())
}

async fn api_error(response: Response) -> HyzmatError {
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    // Not JSON: a proxy or an old server answered.
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    // Track puts its text in `message` and repeats the code in `error`.
    let text = |field: &str| body.get(field).and_then(Value::as_str);
    let message = match text("message").or_else(|| text("error")) {
        Some(message) => message.to_owned(),
        None => format!("The server answered {status}."),
    };
    let code = match body.get("code").and_then(Value::as_str) {
        Some(code) => code.to_owned(),
        None => format!("http_{status}"),
    };
    let error = HyzmatError::new(status, code, message);
    if body.is_object() {
        error.with_body(body)
    } else {
        error
    }
}
