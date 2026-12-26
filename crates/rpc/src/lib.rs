//! Synchronous, read-bounded JSON-RPC over HTTPS. Never retry a submission implicitly.
#![forbid(unsafe_code)]
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::time::Duration;

pub fn call(url: &str, method: &str, params: Value) -> Result<Value> {
    ensure!(
        url.starts_with("https://") && params.is_array(),
        "invalid RPC parameters"
    );
    let response = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(25))
        .build()
        .post(url)
        .send_json(json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
        .with_context(|| format!("RPC {method}"))?;
    let mut body: Value = response.into_json()?;
    ensure!(
        body["id"] == 1 && body["jsonrpc"] == "2.0",
        "unexpected RPC envelope"
    );
    if !body["error"].is_null() {
        bail!("{method}: {}", body["error"])
    }
    Ok(body.get_mut("result").context("missing RPC result")?.take())
}
