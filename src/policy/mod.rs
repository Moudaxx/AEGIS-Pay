pub struct PaymentPolicy {
    pub max_per_tx: f64,
    pub max_per_day: f64,
    pub max_per_month: f64,
    pub human_approval_above: f64,
    pub allowed_chains: Vec<String>,
    pub default_currency: String,
}

impl PaymentPolicy {
    pub fn default() -> Self {
        println!("[POLICY] Payment Policy loaded (defaults)");
        PaymentPolicy {
            max_per_tx: 10.0,
            max_per_day: 500.0,
            max_per_month: 5000.0,
            human_approval_above: 100.0,
            allowed_chains: vec!["base".into(), "solana".into(), "stellar".into(), "ethereum".into()],
            default_currency: "USDC".into(),
        }
    }
}
