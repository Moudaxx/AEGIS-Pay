use std::collections::HashMap;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};

#[derive(Debug, Clone)]
pub struct PaymentRequest {
    pub agent_id: String,
    pub endpoint: String,
    pub recipient_wallet: String,
    pub amount: f64,
    pub currency: String,
    pub chain: String,
    pub purpose: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, PartialEq)]
pub enum PaymentDecision {
    Approved { tx_id: String },
    Denied { reason: String, policy: String },
    PendingApproval { reason: String },
}

#[derive(Debug, Clone)]
pub struct TransactionRecord {
    pub tx_id: String,
    pub agent_id: String,
    pub endpoint: String,
    pub amount: f64,
    pub currency: String,
    pub chain: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

pub struct X402PaymentGuard {
    max_per_tx: f64,
    max_per_day: f64,
    max_per_month: f64,
    human_threshold: f64,
    allowed_domains: Vec<String>,
    role_limits: HashMap<String, f64>,
    daily_spent: HashMap<String, f64>,
    monthly_spent: HashMap<String, f64>,
    transactions: Vec<TransactionRecord>,
}

impl X402PaymentGuard {
    pub fn new() -> Self {
        let mut roles = HashMap::new();
        roles.insert("Admin".into(), 1000.0);
        roles.insert("Operator".into(), 100.0);
        roles.insert("Agent".into(), 10.0);
        roles.insert("Viewer".into(), 0.0);

        println!("[X402] Payment Guard initialized");
        X402PaymentGuard {
            max_per_tx: 10.0,
            max_per_day: 500.0,
            max_per_month: 5000.0,
            human_threshold: 100.0,
            allowed_domains: vec![
                "api.openai.com".into(),
                "api.groq.com".into(),
                "api.anthropic.com".into(),
                "api.mistral.ai".into(),
                "integrate.api.nvidia.com".into(),
            ],
            role_limits: roles,
            daily_spent: HashMap::new(),
            monthly_spent: HashMap::new(),
            transactions: Vec::new(),
        }
    }

    pub fn process(&mut self, req: &PaymentRequest, role: &str) -> PaymentDecision {
        println!("[X402] Processing: {} → {} | ${}", req.agent_id, req.endpoint, req.amount);

        // Layer 1: RBAC
        if let Some(limit) = self.role_limits.get(role) {
            if *limit == 0.0 {
                return PaymentDecision::Denied {
                    reason: format!("Role {} has no payment permission", role),
                    policy: "RBAC".into(),
                };
            }
            if req.amount > *limit {
                return PaymentDecision::Denied {
                    reason: format!("${} exceeds role limit ${}", req.amount, limit),
                    policy: "RBAC".into(),
                };
            }
        }

        // Layer 2: Budget
        if req.amount > self.max_per_tx {
            return PaymentDecision::Denied {
                reason: format!("${} exceeds ${}/tx limit", req.amount, self.max_per_tx),
                policy: "Budget".into(),
            };
        }
        let daily = self.daily_spent.get(&req.agent_id).unwrap_or(&0.0);
        if daily + req.amount > self.max_per_day {
            return PaymentDecision::Denied {
                reason: format!("Daily limit: ${:.2}/${}", daily, self.max_per_day),
                policy: "Budget".into(),
            };
        }

        // Layer 3: Allowlist
        let domain = req.endpoint.replace("https://", "").replace("http://", "");
        let domain = domain.split('/').next().unwrap_or("unknown");
        if !self.allowed_domains.iter().any(|d| domain.contains(d.as_str())) {
            return PaymentDecision::Denied {
                reason: format!("Domain '{}' not in allowlist", domain),
                policy: "Allowlist".into(),
            };
        }

        // Layer 4: Human approval
        if req.amount > self.human_threshold {
            return PaymentDecision::PendingApproval {
                reason: format!("${} needs human approval (>${})", req.amount, self.human_threshold),
            };
        }

        // Approved
        let tx_id = gen_tx_id(req);
        *self.daily_spent.entry(req.agent_id.clone()).or_insert(0.0) += req.amount;
        *self.monthly_spent.entry(req.agent_id.clone()).or_insert(0.0) += req.amount;

        self.transactions.push(TransactionRecord {
            tx_id: tx_id.clone(),
            agent_id: req.agent_id.clone(),
            endpoint: req.endpoint.clone(),
            amount: req.amount,
            currency: req.currency.clone(),
            chain: req.chain.clone(),
            status: "approved".into(),
            timestamp: Utc::now(),
        });

        println!("[X402] APPROVED: {} | ${} | tx: {}", req.agent_id, req.amount, tx_id);
        PaymentDecision::Approved { tx_id }
    }

    pub fn add_domain(&mut self, d: &str) { self.allowed_domains.push(d.into()); }
    pub fn total_tx(&self) -> usize { self.transactions.len() }
    pub fn status(&self) {
        println!("[X402] Transactions: {} | Domains: {} | Agents: {}",
            self.transactions.len(), self.allowed_domains.len(), self.daily_spent.len());
    }
}

fn gen_tx_id(req: &PaymentRequest) -> String {
    let mut h = Sha256::new();
    h.update(format!("{}:{}:{}", req.agent_id, req.amount, Utc::now().timestamp_millis()).as_bytes());
    format!("tx_{}", &format!("{:x}", h.finalize())[..12])
}
