use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct FraudAlert {
    pub agent_id: String,
    pub reason: String,
    pub score: f64,
    pub timestamp: DateTime<Utc>,
}

pub struct FraudDetector {
    history: Vec<(String, f64, DateTime<Utc>)>,
    alerts: Vec<FraudAlert>,
}

impl FraudDetector {
    pub fn new() -> Self {
        println!("[FRAUD] Detector initialized");
        FraudDetector { history: Vec::new(), alerts: Vec::new() }
    }

    pub fn check(&mut self, agent_id: &str, amount: f64, endpoint: &str) -> f64 {
        let now = Utc::now();
        let mut score = 0.0;

        // Rate check
        let recent = self.history.iter()
            .filter(|(id, _, ts)| id == agent_id && (now - *ts).num_seconds() < 60)
            .count();
        if recent > 5 { score += 0.3; }
        if recent > 10 { score += 0.3; }

        // Amount anomaly
        let avg_amounts: Vec<f64> = self.history.iter()
            .filter(|(id, _, _)| id == agent_id)
            .map(|(_, a, _)| *a).collect();
        if !avg_amounts.is_empty() {
            let avg = avg_amounts.iter().sum::<f64>() / avg_amounts.len() as f64;
            if amount > avg * 10.0 { score += 0.4; }
        }

        self.history.push((agent_id.into(), amount, now));

        if score > 0.7 {
            self.alerts.push(FraudAlert {
                agent_id: agent_id.into(),
                reason: format!("Score {:.2}: rate={}, amount={}", score, recent, amount),
                score, timestamp: now,
            });
            println!("[FRAUD] ALERT: {} | Score: {:.2}", agent_id, score);
        }
        score
    }

    pub fn alert_count(&self) -> usize { self.alerts.len() }
}
