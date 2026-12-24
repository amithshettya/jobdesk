use crate::error::BrowserError;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message, WebSocket};
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(20);
const DEVTOOLS_FILE: &str = "DevToolsActivePort";
struct Cdp { ws: WebSocket<MaybeTlsStream<std::net::TcpStream>>, next_id: u64 }
impl Cdp {
    fn call(&mut self, method: &str, params: Value, session: Option<&str>) -> Result<Value, BrowserError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session { message["sessionId"] = json!(session); }
        self.ws.send(Message::Text(message.to_string())).map_err(|error| BrowserError::Chrome(format!("CDP send {method}: {error}")))?;
        loop {
            match self.ws.read().map_err(|error| BrowserError::Chrome(format!("CDP read {method}: {error}")))? {
                Message::Text(text) => {
                    let value: Value = serde_json::from_str(&text)?;
                    if value.get("id").and_then(Value::as_u64) != Some(id) { continue; }
                    if let Some(error) = value.get("error") {
                        let text = error["message"].as_str().unwrap_or("CDP error");
                        return Err(BrowserError::Chrome(format!("{method}: {text}")));
                    }
                    return Ok(value.get("result").cloned().unwrap_or(Value::Null));
                }
                Message::Binary(_) | Message::Frame(_) | Message::Ping(_) | Message::Pong(_) => continue,
                Message::Close(_) => return Err(BrowserError::Chrome(format!("CDP connection closed during {method}"))),
            }
        }
    }
    fn evaluate(&mut self, session: &str, script: &str) -> Result<Value, BrowserError> {
        let result = self.call("Runtime.evaluate", json!({ "expression": script, "returnByValue": true, "awaitPromise": true, "userGesture": true }), Some(session))?;
        if let Some(exception) = result.get("exceptionDetails") {
            let message = exception["exception"]["description"].as_str().or_else(|| exception["text"].as_str()).unwrap_or("JavaScript exception");
            return Err(BrowserError::Chrome(message.to_string()));
        }
        Ok(result.get("result").and_then(|v| v.get("value")).cloned().unwrap_or(Value::Null))
    }
}
pub fn dump_dom_url(url: &str) -> Result<String, BrowserError> { dump_dom_url_after(url, None, 0) }
pub fn dump_dom_url_after(url: &str, predicate: Option<&str>, timeout_ms: u64) -> Result<String, BrowserError> {
    let normalized = url.trim();
    if !(normalized.starts_with("https://") || normalized.starts_with("http://")) || normalized.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(BrowserError::InvalidInput(format!("invalid url: {url}")));
    }
    let profile = tempfile::Builder::new().prefix("jobdesk-dump-").tempdir()?;
    spawn_chrome(profile.path())?;
    let ws_url = wait_devtools(profile.path())?;
    let (ws, _) = connect(&ws_url).map_err(|error| BrowserError::Chrome(format!("CDP connect {ws_url}: {error}")))?;
    if let MaybeTlsStream::Plain(stream) = ws.get_ref() {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(180)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(180)));
    }
    let mut cdp = Cdp { ws, next_id: 1 };
    let outcome = (|| -> Result<String, BrowserError> {
        let target = page_target(&mut cdp)?;
        let session = attach(&mut cdp, &target)?;
        let _ = cdp.call("Page.enable", json!({}), Some(&session));
        let _ = cdp.call("Runtime.enable", json!({}), Some(&session));
        cdp.call("Page.navigate", json!({ "url": normalized }), Some(&session))?;
        wait_ready(&mut cdp, &session, 15000);
        if let Some(predicate) = predicate {
            wait_predicate(&mut cdp, &session, predicate, timeout_ms.max(1000));
            sleep(Duration::from_millis(500));
        }
        let value = cdp.evaluate(&session, "document.documentElement ? document.documentElement.outerHTML : ''")?;
        Ok(value.as_str().unwrap_or("").to_string())
    })();
    let _ = cdp.call("Browser.close", json!({}), None);
    outcome
}
fn page_target(cdp: &mut Cdp) -> Result<String, BrowserError> {
    let result = cdp.call("Target.getTargets", json!({}), None)?;
    if let Some(targets) = result["targetInfos"].as_array() {
        for target in targets {
            if target["type"].as_str() == Some("page") {
                if let Some(id) = target["targetId"].as_str() { return Ok(id.to_string()); }
            }
        }
    }
    let result = cdp.call("Target.createTarget", json!({ "url": "about:blank" }), None)?;
    result["targetId"].as_str().map(str::to_string).ok_or_else(|| BrowserError::Chrome("CDP createTarget returned no targetId".to_string()))
}
fn attach(cdp: &mut Cdp, target_id: &str) -> Result<String, BrowserError> {
    let result = cdp.call("Target.attachToTarget", json!({ "targetId": target_id, "flatten": true }), None)?;
    result["sessionId"].as_str().map(str::to_string).ok_or_else(|| BrowserError::Chrome("CDP attach returned no sessionId".to_string()))
}
fn wait_ready(cdp: &mut Cdp, session: &str, timeout_ms: u64) {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        let value = cdp.evaluate(session, "document.readyState").ok();
        let state = value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        if state == "complete" || state == "interactive" { sleep(Duration::from_millis(500)); return; }
        if Instant::now() >= deadline { return; }
        sleep(Duration::from_millis(120));
    }
}
fn wait_predicate(cdp: &mut Cdp, session: &str, predicate: &str, timeout_ms: u64) {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let wrapped = format!("Boolean({predicate})");
    loop {
        if let Ok(value) = cdp.evaluate(session, &wrapped) {
            if value.as_bool() == Some(true) { return; }
        }
        if Instant::now() >= deadline { return; }
        sleep(Duration::from_millis(200));
    }
}
fn spawn_chrome(profile_dir: &Path) -> Result<(), BrowserError> {
    let mut last_error = None;
    for candidate in chrome_candidates() {
        let mut command = Command::new(&candidate);
        command.arg(format!("--user-data-dir={}", profile_dir.display())).arg("--remote-debugging-port=0").arg("--remote-allow-origins=*").arg("--headless=new").arg("--disable-gpu").arg("--no-first-run").arg("--no-default-browser-check").arg("--password-store=basic").arg("about:blank").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        match command.spawn() { Ok(_child) => return Ok(()), Err(error) => last_error = Some(format!("{candidate}: {error}")) }
    }
    Err(BrowserError::Chrome(format!("Chrome is required for DOM dump; set CHROME_BIN ({})", last_error.unwrap_or_else(|| "no browser found".to_string()))))
}
fn chrome_candidates() -> Vec<String> {
    let mut candidates = Vec::new();
    if let Ok(value) = std::env::var("CHROME_BIN") {
        if !value.trim().is_empty() { candidates.push(value); }
    }
    candidates.extend(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string(), "/Applications/Chromium.app/Contents/MacOS/Chromium".to_string(), "google-chrome".to_string(), "chromium".to_string(), "chromium-browser".to_string()]);
    candidates
}
fn wait_devtools(profile_dir: &Path) -> Result<String, BrowserError> {
    let deadline = Instant::now() + LAUNCH_TIMEOUT;
    loop {
        if let Ok(content) = fs::read_to_string(profile_dir.join(DEVTOOLS_FILE)) {
            let mut lines = content.lines();
            if let (Some(port), Some(path)) = (lines.next(), lines.next()) {
                let (port, path) = (port.trim(), path.trim());
                if !port.is_empty() && !path.is_empty() { return Ok(format!("ws://127.0.0.1:{port}{path}")); }
            }
        }
        if Instant::now() >= deadline { return Err(BrowserError::Chrome("Chrome did not expose a DevTools endpoint".to_string())); }
        sleep(Duration::from_millis(150));
    }
}
