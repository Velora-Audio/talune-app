use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainError {
    pub code: String,
    pub message: String,
}

impl DomainError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

pub trait DomainHandler: Send + Sync + 'static {
    fn handle(&mut self, method: &str, params: &Value) -> Result<Value, DomainError>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NullHandler;

impl DomainHandler for NullHandler {
    fn handle(&mut self, _method: &str, _params: &Value) -> Result<Value, DomainError> {
        Err(DomainError::new(
            super::protocol::errors::UNSUPPORTED_METHOD,
            "método não suportado",
        ))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn null_handler_rejects_every_domain_method() {
        let response = NullHandler.handle("catalog.search", &json!({}));
        let error = response.expect_err("rejeição");
        assert_eq!(error.code, "unsupported_method");
        assert_eq!(error.message, "método não suportado");
    }
}
