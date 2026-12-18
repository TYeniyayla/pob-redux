use pobredux_plugin_api::{Game, Host, Plugin};
use regex::Regex;
use serde_json::{json, Value};

pub struct ExternalBuilds;
pub static PLUGIN: ExternalBuilds = ExternalBuilds;
const POHX: &str = "https://pohx.net/";
const QUANTRIK: &str = "https://gist.githubusercontent.com/Quantrik/fa28c91162b907b74951d359b8aba307/raw/dcee902b522c24979d4ac059e3aa89d8af0852e0/builds.md";
const QUANTRIK_PAGE: &str = "https://gist.github.com/Quantrik/fa28c91162b907b74951d359b8aba307";

fn entry(title: &str, author: &str, url: &str, catalogue: &str) -> Value {
    json!({ "title": title.trim(), "author": author.trim(), "buildUrl": url, "url": catalogue, "catalogue": catalogue })
}

fn pohx(body: &str) -> Vec<Value> {
    let labels = Regex::new(r#"(?s)<label\b[^>]*title="(https://pobb\.in/[A-Za-z0-9_-]+)"[^>]*>\s*([^<]+)\s*</label>"#).unwrap();
    labels.captures_iter(body).take(40).map(|c| entry(&c[2], "Pohx", &c[1], POHX)).collect()
}

fn quantrik(body: &str) -> Vec<Value> {
    let links = Regex::new(r"\[([^\]]+)\]\(\s*(https://pobb\.in/[A-Za-z0-9_-]+)\s*\)").unwrap();
    let mut builds = Vec::new();
    for line in body.lines().filter(|l| l.starts_with('|')).take(100) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        if cols.len() < 5 { continue; }
        for c in links.captures_iter(line).take(8) {
            builds.push(entry(&format!("3.19 · {} · {} · {}", cols[2], cols[3], &c[1]), cols[1], &c[2], QUANTRIK_PAGE));
        }
    }
    builds
}

fn guides(body: &str, source: &str) -> Vec<Value> {
    let (origin, path) = if source == "maxroll" { ("https://maxroll.gg", "/poe2/build-guides/") }
        else { ("https://mobalytics.gg", "/poe-2/builds/") };
    let links = Regex::new(&format!(r#"(?:https://{})?{}([a-z0-9][a-z0-9-]{{1,179}})[/"?#<\s]"#, regex::escape(origin.trim_start_matches("https://")), path)).unwrap();
    let mut out = Vec::new();
    for capture in links.captures_iter(body).take(200) {
        let url = format!("{origin}{path}{}", &capture[1]);
        if out.iter().any(|b: &Value| b["buildUrl"] == url) { continue; }
        out.push(entry(&capture[1].replace('-', " "), source, &url, &format!("{origin}{}", path.trim_end_matches('/'))));
        if out.len() == 40 { break; }
    }
    out
}

fn snapshot(source: &str) -> Vec<Value> {
    match source {
        "maxroll" => vec![
            entry("Lightning Arrow Deadeye", "Maxroll", "https://maxroll.gg/poe2/build-guides/lightning-arrow-deadeye", "https://maxroll.gg/poe2/build-guides"),
            entry("Lightning Spear Amazon", "Maxroll", "https://maxroll.gg/poe2/build-guides/lightning-spear-amazon", "https://maxroll.gg/poe2/build-guides"),
        ],
        "mobalytics" => vec![
            entry("(Nerfed) 0.2 Lightning Spear/Serpent's Fury Deadeye", "Fubgun", "https://mobalytics.gg/poe-2/builds/fubgun-spear-deadeye", "https://mobalytics.gg/poe-2/builds"),
            entry("Deadeye Lightning Crossbow", "Ben_", "https://mobalytics.gg/poe-2/builds/ben-deadeye-lightning-crossbow", "https://mobalytics.gg/poe-2/builds"),
        ],
        _ => Vec::new(),
    }
}

impl Plugin for ExternalBuilds {
    fn id(&self) -> &'static str { "external-builds" }
    fn games(&self) -> &'static [Game] { &[Game::Poe1, Game::Poe2] }
    fn command(&self, host: &dyn Host, name: &str, args: Value) -> Result<Value, String> {
        if name == "export" && matches!(host.game(), Game::Poe2) {
            let url = args["url"].as_str().unwrap_or_default();
            let guide = url.strip_prefix("https://poe2brain.clifan.com/guides/").and_then(|s| s.strip_suffix("/PoB2_ShareCode.txt"))
                .filter(|s| !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
                .ok_or("external_builds_unknown_source")?;
            return host.fetch_public_text(&format!("https://poe2brain.clifan.com/guides/{guide}/PoB2_ShareCode.txt"), 1024 * 1024).map(Value::String);
        }
        if name != "catalogue" { return Err("external_builds_unknown_command".into()); }
        let source = args["source"].as_str().unwrap_or_default();
        if matches!(host.game(), Game::Poe2) {
            if source == "ninja" {
                return Ok(json!({ "builds": [], "unavailable": "source_ninja_browser_required" }));
            }
            if matches!(source, "maxroll" | "mobalytics") {
                let url = if source == "maxroll" { "https://maxroll.gg/poe2/build-guides" } else { "https://mobalytics.gg/poe-2/builds" };
                let live = host.fetch_public_text(url, 2 << 20).and_then(|body| {
                    let builds = guides(&body, source);
                    if builds.is_empty() { Err("source_invalid_catalogue".into()) } else { Ok(builds) }
                });
                return match live {
                    Ok(builds) => Ok(json!({ "builds": builds, "snapshot": false })),
                    Err(error) => Ok(json!({ "builds": snapshot(source), "snapshot": true, "unavailable": error })),
                };
            }
        }
        if source == "poe2brain" && matches!(host.game(), Game::Poe2) {
            // Links from web_builds.json, not a mirror of the authors' exports.
            let index = "https://github.com/lifan-builds/poe2brain/releases/tag/build-index";
            return Ok(json!({ "builds": [
                entry("Explosive Concoction Pathfinder", "poe2brain", "https://poe2brain.clifan.com/guides/explosive-concoction-pathfinder-1-0/PoB2_ShareCode.txt", index),
                entry("Poison Pathfinder", "poe2brain", "https://poe2brain.clifan.com/guides/poison-pathfinder-1-0/PoB2_ShareCode.txt", index)
            ] }));
        }
        if !matches!(host.game(), Game::Poe1) { return Err("external_builds_unknown_source".into()); }
        let url = match source { "pohx" => POHX, "quantrik" => QUANTRIK, _ => return Err("external_builds_unknown_source".into()) };
        let body = host.fetch_public_text(url, 512 * 1024)?;
        let builds = match source { "pohx" => pohx(&body), _ => quantrik(&body) };
        if builds.is_empty() { return Err("external_builds_unavailable".into()); }
        Ok(json!({ "builds": builds }))
    }
    fn guide(&self, _game: Game) -> Option<&'static str> {
        Some(include_str!("../library/guide.md"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pobredux_plugin_api::Dir;
    use std::path::{Path, PathBuf};

    struct Offline(Game);
    impl Host for Offline {
        fn game(&self) -> Game { self.0 }
        fn engine(&self, _: &str, _: Value) -> Result<Value, String> { panic!("read-only catalogue") }
        fn dir(&self, _: Dir) -> Result<PathBuf, String> { panic!("no user files") }
        fn download(&self, _: &str, _: &Path, _: u64, _: &str) -> Result<(), String> { panic!("no downloads") }
        fn fetch(&self, _: &str, _: u64) -> Result<Vec<u8>, String> { panic!("no network") }
        fn write_atomic(&self, _: &Path, _: &[u8]) -> Result<(), String> { panic!("no writes") }
        fn emit(&self, _: &str, _: Value) { panic!("no state changes") }
    }

    #[test]
    fn game_and_export_scope_are_enforced_before_fetching() {
        for source in ["maxroll", "mobalytics", "ninja", "poe2brain"] {
            assert!(PLUGIN.command(&Offline(Game::Poe1), "catalogue", json!({ "source": source })).is_err());
        }
        for source in ["pohx", "quantrik"] {
            assert!(PLUGIN.command(&Offline(Game::Poe2), "catalogue", json!({ "source": source })).is_err());
        }
        for url in ["https://poe2brain.clifan.com.evil.org/guides/a/PoB2_ShareCode.txt", "https://poe2brain.clifan.com/guides/../PoB2_ShareCode.txt", "https://poe2brain.clifan.com/guides/a%2fb/PoB2_ShareCode.txt", "https://127.0.0.1/PoB2_ShareCode.txt"] {
            assert_eq!(PLUGIN.command(&Offline(Game::Poe2), "export", json!({ "url": url })).unwrap_err(), "external_builds_unknown_source");
        }
        let result = PLUGIN.command(&Offline(Game::Poe2), "catalogue", json!({ "source": "mobalytics" })).unwrap();
        assert_eq!(result["snapshot"], true);
        assert_eq!(result["builds"][0]["author"], "Fubgun");
        assert_eq!(PLUGIN.command(&Offline(Game::Poe2), "catalogue", json!({ "source": "ninja" })).unwrap()["unavailable"], "source_ninja_browser_required");
    }

    #[test]
    fn real_catalogue_formats_and_attribution() {
        let builds = pohx(include_str!("../../tests/pohx.html"));
        assert_eq!(builds.len(), 3);
        assert_eq!(builds[0]["author"], "Pohx");
        assert_eq!(builds[0]["buildUrl"], "https://pobb.in/cYgy70giDjbo");
        let builds = quantrik(include_str!("../../tests/quantrik.md"));
        assert_eq!(builds[0]["author"], "Ruetoo");
        assert_eq!(builds[0]["buildUrl"], "https://pobb.in/Ol4vcjp6bBun");
        assert!(builds[0]["title"].as_str().unwrap().contains("3.19"));
        assert!(pohx("<title>Just a moment</title>").is_empty());
        assert!(quantrik("unavailable").is_empty());
    }
}
