use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct PaymentAuditEvent {
    pub tx_id: String,
    pub agent_id: String,
    pub amount: f64,
    pub endpoint: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

pub struct PaymentAuditLog {
    events: Vec<PaymentAuditEvent>,
}

impl PaymentAuditLog {
    pub fn new() -> Self {
        println!("[PAY-AUDIT] Payment Audit Log initialized");
        PaymentAuditLog { events: Vec::new() }
    }

    pub fn log(&mut self, event: PaymentAuditEvent) {
        println!("[PAY-AUDIT] {} | {} | ${} → {} | {}",
            event.status, event.agent_id, event.amount, event.endpoint, event.tx_id);
        self.events.push(event);
    }

    pub fn count(&self) -> usize { self.events.len() }
}
