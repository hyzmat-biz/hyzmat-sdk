/// Everything that can go wrong. [`code`](Self::code) is stable and made for your code,
/// [`message`](Self::message) is for people.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct HyzmatError {
    status: u16,
    code: String,
    message: String,
    body: Option<Box<serde_json::Value>>,
    source: Option<Box<dyn std::error::Error + Send + Sync + 'static>>,
}

impl HyzmatError {
    /// Creates an error. Useful in your own tests.
    pub fn new(status: u16, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            body: None,
            source: None,
        }
    }

    /// Adds the whole JSON of an error answer.
    pub fn with_body(mut self, body: serde_json::Value) -> Self {
        self.body = Some(Box::new(body));
        self
    }

    /// Adds the error that caused this one.
    pub fn with_source(mut self, source: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    /// The whole JSON of an error answer, for fields that only some errors have.
    /// `None` when there was none.
    pub fn body(&self) -> Option<&serde_json::Value> {
        self.body.as_deref()
    }

    /// The HTTP status, 0 when no answer came.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// A stable code, for example `quota_exceeded`, `not_found`, `network`, `timeout`
    /// or `invalid_signature`.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// An English text for people.
    pub fn message(&self) -> &str {
        &self.message
    }
}
