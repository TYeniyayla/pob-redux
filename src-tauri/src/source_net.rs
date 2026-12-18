//! Public HTTPS only: resolve once, reject every non-public answer, and pin the connection.
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use reqwest::Url;

pub(crate) fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            !(a == 0 || a == 10 || a == 127 || a >= 224 || (a == 100 && (64..=127).contains(&b))
                || (a == 169 && b == 254) || (a == 172 && (16..=31).contains(&b))
                || (a == 192 && (b == 168 || b == 0 || b == 2 || (b == 88 && c == 99)))
                || (a == 198 && (b == 18 || b == 19 || (b == 51 && c == 100)))
                || (a == 203 && b == 0 && c == 113))
        }
        // Only global unicast; exclude transition mechanisms and documentation prefixes.
        IpAddr::V6(v) => {
            let s = v.segments();
            (s[0] & 0xe000) == 0x2000 && s[0] != 0x2002
                && !(s[0] == 0x2001 && (s[1] < 0x200 || s[1] == 0xdb8))
                && !(s[0] == 0x3fff && s[1] < 0x1000)
        }
    }
}

pub(crate) fn url(raw: &str) -> Result<Url, String> {
    if raw.len() > 2048 || raw.chars().any(char::is_control) { return Err("source_invalid_url".into()); }
    let mut u = Url::parse(raw).map_err(|_| "source_invalid_url")?;
    if u.scheme() != "https" || u.port().is_some() || !u.username().is_empty() || u.password().is_some() {
        return Err("source_invalid_url".into());
    }
    let h = u.host_str().ok_or("source_invalid_url")?;
    if !h.split('.').all(|label| !label.is_empty() && label.len() <= 63
        && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !label.starts_with('-') && !label.ends_with('-'))
        || h.ends_with('.') || !h.contains('.') || h.ends_with(".local") || h.ends_with(".localhost")
        || h.ends_with(".internal") || h.ends_with(".home.arpa") || h.parse::<IpAddr>().is_ok()
        || h.starts_with('[')
    {
        return Err("source_invalid_url".into());
    }
    u.set_fragment(None);
    Ok(u)
}

pub(crate) async fn fetch(raw: &str, max: usize) -> Result<(String, String), String> {
    tokio::time::timeout(Duration::from_secs(20), fetch_inner(raw, max.min(4 << 20)))
        .await.map_err(|_| "source_timeout".to_string())?
}

async fn fetch_inner(raw: &str, max: usize) -> Result<(String, String), String> {
    let (kind, body) = request(raw, None, max).await?;
    Ok((kind, body))
}

pub(crate) async fn post_json(raw: &str, body: serde_json::Value, max: usize) -> Result<String, String> {
    tokio::time::timeout(Duration::from_secs(20), request(raw, Some(body), max.min(4 << 20)))
        .await.map_err(|_| "source_timeout".to_string())?.map(|(_, text)| text)
}

async fn request(raw: &str, body: Option<serde_json::Value>, max: usize) -> Result<(String, String), String> {
    let u = url(raw)?;
    let host = u.host_str().ok_or("source_invalid_url")?;
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, 443)).await.map_err(|_| "source_network")?.collect();
    if addresses.is_empty() || addresses.iter().any(|a| !public_ip(a.ip())) {
        return Err("source_private_address".into());
    }
    let client = reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none())
        .user_agent("pob-redux/0.1 Path of Building").timeout(Duration::from_secs(15))
        .resolve_to_addrs(host, &addresses).build().map_err(|_| "source_network")?;
    let request = if let Some(body) = body {
        client.post(u.clone()).header("content-type", "application/json").body(body.to_string())
    } else { client.get(u.clone()) };
    let mut r = request.send().await.map_err(|_| "source_network")?;
    if !r.status().is_success() {
        return Err(format!("source_http:{}", r.status().as_u16()));
    }
    let kind = r.headers().get(reqwest::header::CONTENT_TYPE).and_then(|s| s.to_str().ok()).unwrap_or("")
        .split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if !matches!(kind.as_str(), "text/plain" | "text/html" | "text/markdown" | "application/json" | "application/xml" | "text/xml" | "application/atom+xml" | "application/rss+xml") {
        return Err("source_not_text".into());
    }
    if r.content_length().is_some_and(|n| n > max as u64) { return Err("source_too_large".into()); }
    let mut bytes = Vec::new();
    while let Some(chunk) = r.chunk().await.map_err(|_| "source_network")? {
        if bytes.len() + chunk.len() > max { return Err("source_too_large".into()); }
        bytes.extend_from_slice(&chunk);
    }
    let body = String::from_utf8(bytes).map_err(|_| "source_not_text")?;
    if body.contains('\0') { return Err("source_not_text".into()); }
    Ok((kind, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ssrf_addresses_and_urls() {
        for ip in ["0.0.0.0", "127.0.0.1", "10.0.0.1", "100.100.100.200", "169.254.169.254", "172.31.1.1", "192.168.0.1", "192.88.99.1", "198.18.0.1", "224.0.0.1", "::1", "::ffff:127.0.0.1", "fc00::1", "fe80::1", "2002:7f00:1::", "2001:db8::1", "64:ff9b::7f00:1"] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "8.8.8.8", "2606:4700:4700::1111"] { assert!(public_ip(ip.parse().unwrap())); }
        for u in ["http://example.com", "https://user:pass@example.com", "https://example.com:444", "https://127.1", "https://2130706433", "https://[::1]", "https://localhost", "https://x.local", "https://example.com."] { assert!(url(u).is_err(), "{u}"); }
        assert!(url("https://example.com/page").is_ok());
    }
}
