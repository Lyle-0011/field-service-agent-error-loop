use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    ok: bool,
    data: Option<Value>,
    error: Option<Value>,
    metadata: Option<Value>,
}

#[derive(Debug)]
enum AgentError {
    MissingKey,
    Transport(String),
    Api(Value),
    InvalidResponse(String),
}

struct Infrai {
    http: Client,
    key: String,
}

impl Infrai {
    fn from_env() -> Result<Self, AgentError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| AgentError::MissingKey)?;
        Ok(Self { http: Client::new(), key })
    }

    async fn capture(&self, payload: Value) -> Result<Value, AgentError> {
        // Infrai capability: errors.capture
        for attempt in 0..3 {
            let response = self.http
                .post("https://api.infrai.cc/v1/errors/capture")
                .header("Authorization", format!("Bearer {}", self.key))
                .json(&payload)
                .send().await.map_err(|e| AgentError::Transport(e.to_string()))?;
            let status = response.status();
            let body: Envelope = response.json().await
                .map_err(|e| AgentError::InvalidResponse(e.to_string()))?;
            if !body.ok {
                if status == StatusCode::TOO_MANY_REQUESTS && attempt < 2 {
                    let delay = Duration::from_millis(200 * 2_u64.pow(attempt));
                    tokio::time::sleep(delay).await;
                    continue;
                }
                return Err(AgentError::Api(body.error.unwrap_or_else(|| json!({"message":"capture rejected"}))));
            }
            return body.data.ok_or_else(|| AgentError::InvalidResponse("missing data".into()));
        }
        Err(AgentError::Transport("capture retries exhausted".into()))
    }
}

#[derive(Debug, Clone)]
struct WorkOrder {
    id: String,
    photo_count: usize,
    dispatched: bool,
    technician_note: Option<String>,
}

#[derive(Debug, PartialEq)]
enum FollowUp {
    RequestPhotoReview,
    AskTechnician,
    Close,
}

fn next_follow_up(order: &WorkOrder) -> FollowUp {
    if order.photo_count == 0 { FollowUp::RequestPhotoReview }
    else if !order.dispatched || order.technician_note.is_none() { FollowUp::AskTechnician }
    else { FollowUp::Close }
}

async fn run_once(order: &WorkOrder, infrai: &Infrai) -> Result<FollowUp, AgentError> {
    let decision = next_follow_up(order);
    if decision == FollowUp::Close { return Ok(decision); }
    let message = format!("work order {} needs {:?}", order.id, decision);
    let payload = json!({
        "title": "field-service agent follow-up",
        "message": message,
        "level": "warning",
        "fingerprint": ["work-order", order.id, format!("{:?}", decision)],
        "exception": {"type": "FollowUpRequired", "message": message},
        "context": {"work_order_id": order.id, "photo_count": order.photo_count, "dispatched": order.dispatched, "technician_note": order.technician_note}
    });
    infrai.capture(payload).await?;
    Ok(decision)
}

#[tokio::main]
async fn main() {
    let order = WorkOrder { id: "WO-1042".into(), photo_count: 2, dispatched: true, technician_note: None };
    let result = match Infrai::from_env() {
        Ok(client) => run_once(&order, &client).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(_) => println!("follow-up captured for {}", order.id),
        Err(AgentError::MissingKey) => eprintln!("set INFRAI_API_KEY before running"),
        Err(AgentError::Api(error)) => eprintln!("capture rejected: {error}"),
        Err(AgentError::Transport(error)) | Err(AgentError::InvalidResponse(error)) => eprintln!("capture failed: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_photo_takes_priority() {
        let order = WorkOrder { id: "WO-test".into(), photo_count: 0, dispatched: true, technician_note: Some("done".into()) };
        assert_eq!(next_follow_up(&order), FollowUp::RequestPhotoReview);
    }
}
