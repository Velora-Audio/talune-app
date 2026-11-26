use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub status: Value,
    pub queue: Value,
}

impl Snapshot {
    pub fn new(status: Value, queue: Value) -> Self {
        Self { status, queue }
    }

    pub fn into_state(self) -> Value {
        json!({
            "status": self.status,
            "queue": self.queue,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotError;

pub trait SnapshotSource: Send + Sync + 'static {
    fn snapshot(&self) -> Result<Snapshot, SnapshotError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_carries_status_and_queue() {
        let state = Snapshot::new(json!({"status": "Stopped"}), json!({"tracks": []})).into_state();
        assert_eq!(state.get("status"), Some(&json!({"status": "Stopped"})));
        assert_eq!(state.get("queue"), Some(&json!({"tracks": []})));
        assert!(state.is_object());
    }
}
