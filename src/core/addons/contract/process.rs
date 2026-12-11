use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One line-delimited JSON request sent to a `process_json_v1` addon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessRequest {
    /// Request id echoed by the matching response.
    pub id: u64,
    /// Method name: `tick`, `execute`, `frame` or `shutdown`.
    pub method: String,
    /// Method parameters (null when unused).
    #[serde(default)]
    pub params: Value,
}

impl ProcessRequest {
    /// Build a request with an explicit method and parameters.
    pub fn new(id: u64, method: impl Into<String>, params: Value) -> Self {
        Self {
            id,
            method: method.into(),
            params,
        }
    }

    /// Build a `tick` request.
    pub fn tick(id: u64) -> Self {
        Self::new(id, "tick", Value::Null)
    }

    /// Build an `execute` request.
    pub fn execute(id: u64, params: Value) -> Self {
        Self::new(id, "execute", params)
    }

    /// Build a `shutdown` request.
    pub fn shutdown(id: u64) -> Self {
        Self::new(id, "shutdown", Value::Null)
    }
}

/// One line-delimited JSON response written by a `process_json_v1` addon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessResponse {
    /// Request id this response answers.
    pub id: u64,
    /// Success payload, if any.
    #[serde(default)]
    pub result: Option<Value>,
    /// Error message on failure.
    #[serde(default)]
    pub error: Option<String>,
}

impl ProcessResponse {
    /// Build a successful response.
    pub fn ok(id: u64, result: Value) -> Self {
        Self {
            id,
            result: Some(result),
            error: None,
        }
    }

    /// Build a failed response.
    pub fn error(id: u64, message: impl Into<String>) -> Self {
        Self {
            id,
            result: None,
            error: Some(message.into()),
        }
    }

    /// Whether this response carries an error.
    pub fn is_error(&self) -> bool {
        self.error.is_some()
    }
}
