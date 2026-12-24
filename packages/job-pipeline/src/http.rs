use regex::Regex;
use std::sync::LazyLock;
use std::time::Duration;
static SCRIPT_STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(script|style|noscript)[^>]*>.*?</(script|style|noscript)>").unwrap());
static BREAK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<\s*(?:br|/p|/div|/li|/h[1-6]|/tr|/section|/article)\s*/?\s*>").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<[^>]+>").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\u{a0}]+").unwrap());
static YEARS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(\d{1,2})\s*\+?\s*(?:years?|yrs?)").unwrap());
static LEVEL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bL\s*([3-8])\b").unwrap());
static TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
pub async fn get_text(client: &reqwest::Client, url: &str) -> crate::Result<String> {
    Ok(client.get(url).send().await?.error_for_status()?.text().await?)
}
pub fn client() -> &'static reqwest::Client {
    static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
        reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::limited(10))
            .build().expect("reqwest client configuration is valid")
    });
    &CLIENT
}
pub fn html_to_lines(html: &str) -> Vec<String> {
    let without_scripts = SCRIPT_STYLE_RE.replace_all(html, " ");
    let with_breaks = BREAK_RE.replace_all(&without_scripts, "\n");
    let text = TAG_RE.replace_all(&with_breaks, "\n");
    let decoded = html_escape::decode_html_entities(&text);
    decoded.lines().map(|line| WS_RE.replace_all(line, " ").trim().to_string()).filter(|line| !line.is_empty()).collect()
}
pub fn html_to_text(html: &str) -> String { html_to_lines(html).join("\n") }
pub fn page_title(html: &str) -> Option<String> {
    TITLE_RE.captures(html).map(|captures| html_escape::decode_html_entities(&captures[1]).trim().to_string()).filter(|title| !title.is_empty())
}
pub fn min_experience_years(text: &str) -> Option<u32> {
    YEARS_RE.captures_iter(text).filter_map(|captures| captures[1].parse::<u32>().ok()).filter(|years| *years <= 20).min()
}
pub fn level_from_title(title: &str) -> Option<String> {
    if let Some(captures) = LEVEL_RE.captures(title) { return Some(format!("L{}", &captures[1])); }
    let lower = title.to_ascii_lowercase();
    for (needle, level) in [("principal", "Principal"), ("staff", "Staff"), ("senior", "Senior"), ("manager", "Manager"), ("director", "Director"), ("intern", "Intern"), ("new grad", "New Grad")] {
        if lower.contains(needle) { return Some(level.to_string()); }
    }
    None
}
const US_STATE_CODES: &str = "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY";
const US_STATE_NAMES: &str = "alabama|alaska|arizona|arkansas|california|colorado|connecticut|delaware|district of columbia|florida|georgia|hawaii|idaho|illinois|indiana|iowa|kansas|kentucky|louisiana|maine|maryland|massachusetts|michigan|minnesota|mississippi|missouri|montana|nebraska|nevada|new hampshire|new jersey|new mexico|new york|north carolina|north dakota|ohio|oklahoma|oregon|pennsylvania|rhode island|south carolina|south dakota|tennessee|texas|utah|vermont|virginia|washington|west virginia|wisconsin|wyoming";
const US_ALIASES: &str = "us|usa|united states|united states of america|the united states|the united states of america";
fn is_us_component(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase().replace('.', "");
    if normalized.is_empty() { return false; }
    US_ALIASES.split('|').any(|alias| alias == normalized) || US_STATE_CODES.split_whitespace().any(|code| code.eq_ignore_ascii_case(&normalized)) || US_STATE_NAMES.split('|').any(|name| name == normalized)
}
fn strip_remote_markers(raw: &str) -> Option<&str> {
    let mut current = raw.trim();
    loop {
        let lower = current.to_ascii_lowercase();
        if lower.starts_with("remote - ") { current = current[9..].trim(); }
        else if lower.ends_with(" - remote") { current = current[..current.len() - 9].trim(); }
        else { break; }
    }
    if current.is_empty() { return None; }
    let lower = current.to_ascii_lowercase();
    if matches!(lower.as_str(), "remote" | "remote only" | "remote-first" | "remote first") { return None; }
    Some(current)
}
fn country_from_single_location(raw: &str) -> Option<String> {
    let location = strip_remote_markers(raw)?;
    let pieces: Vec<&str> = location.split(',').map(str::trim).filter(|piece| !piece.is_empty()).collect();
    if pieces.is_empty() { return None; }
    if pieces.iter().any(|piece| is_us_component(piece)) || is_us_component(location) { return Some("United States".to_string()); }
    let region = pieces.last().copied().unwrap_or(location);
    let lower = region.to_ascii_lowercase();
    if lower.is_empty() || lower == "remote" { None } else { Some(region.to_string()) }
}
pub fn country_from_location(location: &str) -> Option<String> {
    let mut fallback = None;
    for part in location.split(';') {
        if let Some(country) = country_from_single_location(part) {
            if country == "United States" { return Some(country); }
            if fallback.is_none() { fallback = Some(country); }
        }
    }
    fallback
}
pub fn is_us_location(location: &str) -> bool { country_from_location(location).as_deref() == Some("United States") }
pub fn country_from_parts(country: &str, region: &str, locality: &str) -> Option<String> {
    let country = country.trim();
    if !country.is_empty() {
        if let Some(normalized) = country_from_location(country) { return Some(normalized); }
        if !country.eq_ignore_ascii_case("remote") { return Some(country.to_string()); }
    }
    let combined = [locality.trim(), region.trim()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ");
    if combined.is_empty() { None } else { country_from_location(&combined) }
}
