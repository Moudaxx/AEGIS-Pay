pub struct X402McpTool {
    pub name: String,
    pub description: String,
}

impl X402McpTool {
    pub fn new() -> Self {
        println!("[MCP-X402] Tool aegis.x402_pay registered");
        X402McpTool {
            name: "aegis.x402_pay".into(),
            description: "Securely pay for x402 services through AEGIS Pay".into(),
        }
    }
}
