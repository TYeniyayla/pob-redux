#[test]
#[ignore = "live PoE2 catalogue exports, requires bundled PoB2 resources"]
fn live_poe2_exports() {
    pob_engine::install_tls_provider();
    let scratch = Scratch(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(".source-poe2-test-{}", std::process::id())));
    let current = pob_engine::Engine::boot(pob_engine::EngineConfig {
        pob_root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/pob"),
        user_dir: scratch.0.clone(), cache_dir: None, data_dir: None,
    }).unwrap();
    let catalogue = pobredux_plugin_external_builds::PLUGIN.command(&LiveHost(Game::Poe2), "catalogue", json!({"source":"poe2brain"})).unwrap();
    let entries = catalogue["builds"].as_array().unwrap();
    assert!(!entries.is_empty());
    for item in entries {
        let url = item["buildUrl"].as_str().unwrap();
        let before = current.call("save_build_xml", &Value::Null).unwrap();
        let values_before = current.call("get_stats", &json!({ "fields": ["Life", "CombinedDPS"] })).unwrap();
        let code = pobredux_plugin_external_builds::PLUGIN.command(&LiveHost(Game::Poe2), "export", json!({ "url": url })).unwrap().as_str().unwrap().to_string();
        let preview = tauri::async_runtime::block_on(read(&code, None)).unwrap();
        assert_eq!(preview["game"], "poe2");
        assert_eq!(before, current.call("save_build_xml", &Value::Null).unwrap());
        assert_eq!(values_before, current.call("get_stats", &json!({ "fields": ["Life", "CombinedDPS"] })).unwrap());
        current.call("load_build_code", &json!({"code":code})).unwrap();
        let character = current.call("get_build", &Value::Null).unwrap();
        let values = current.call("get_stats", &json!({ "fields": ["Life", "CombinedDPS"] })).unwrap();
        println!("{}: level={}, class={}; values={values}", item["title"], character["level"], character["className"]);
        assert!(character["level"].as_u64().unwrap_or(0) > 1);
        assert!(values["stats"]["Life"].as_f64().unwrap_or(0.0) > 0.0);
    }
}

fn live_guide(source: &str) {
    pob_engine::install_tls_provider();
    let scratch = Scratch(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(".source-{source}-test-{}", std::process::id())));
    let current = pob_engine::Engine::boot(pob_engine::EngineConfig {
        pob_root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/pob"),
        user_dir: scratch.0.clone(), cache_dir: None, data_dir: None,
    }).unwrap();
    let catalogue = pobredux_plugin_external_builds::PLUGIN.command(&LiveHost(Game::Poe2), "catalogue", json!({ "source": source })).unwrap();
    let entries = catalogue["builds"].as_array().unwrap();
    assert!(!entries.is_empty());
    let url = entries[0]["buildUrl"].as_str().unwrap();
    println!("{source}: {} entries, snapshot={}, {url}", entries.len(), catalogue["snapshot"]);
    let before = current.call("save_build_xml", &Value::Null).unwrap();
    let character_before = current.call("get_build", &Value::Null).unwrap();
    let values_before = current.call("get_sidebar", &Value::Null).unwrap();
    let variants = tauri::async_runtime::block_on(inspect(url, None, None)).expect("native guide discovery");
    let list = variants["variants"].as_array().unwrap();
    let variant = list.iter().find(|v| v["id"] != "pob").or_else(|| list.first()).unwrap()["id"].as_str().unwrap();
    let preview = tauri::async_runtime::block_on(inspect(url, None, Some(variant))).expect("selected export preview");
    assert_eq!(preview["game"], "poe2");
    assert!(matches!(preview["kind"].as_str(), Some("pob_export" | "planner_export")));
    let provider = part(preview.clone(), 0, None);
    assert!(serde_json::to_string(&provider).unwrap().chars().count() < 6000);
    assert_eq!(before, current.call("save_build_xml", &Value::Null).unwrap());
    assert_eq!(character_before, current.call("get_build", &Value::Null).unwrap());
    assert_eq!(values_before, current.call("get_sidebar", &Value::Null).unwrap());
    let payload = &preview["payload"];
    assert_eq!(payload["game"], "poe2");
    let imported = if payload["format"] == "pob" {
        current.call("load_build_code", &json!({ "code": payload["value"] }))
    } else {
        current.call("import_game_build", &json!({ "json": payload["value"] }))
    }.expect("actual selected export loads into isolated PoB engine");
    let character = current.call("get_build", &Value::Null).unwrap();
    let values = current.call("get_sidebar", &Value::Null).unwrap();
    let stats = current.call("get_stats", &json!({ "fields": ["Life", "EnergyShield", "CombinedDPS"] })).unwrap();
    println!("{source}: variant={variant}; summary={}; level={}, class={}; values={stats}; warnings={}", preview["text"], character["level"], character["className"], imported["warnings"].as_array().map_or(0, Vec::len));
    assert!(character["level"].as_u64().unwrap_or(0) > 1);
    assert!(stats["stats"]["Life"].as_f64().unwrap_or(0.0) > 0.0);
    assert_ne!(values, values_before);
}

#[test]
#[ignore = "live Maxroll PoE2 guide discovery; guides need not include a PoB export"]
fn live_maxroll_catalogue() {
    pob_engine::install_tls_provider();
    let catalogue = pobredux_plugin_external_builds::PLUGIN.command(&LiveHost(Game::Poe2), "catalogue", json!({ "source": "maxroll" })).unwrap();
    assert_eq!(catalogue["snapshot"], false);
    let entries = catalogue["builds"].as_array().unwrap();
    assert!(!entries.is_empty() && entries.len() <= 40);
    for item in entries {
        assert!(item["buildUrl"].as_str().unwrap().starts_with("https://maxroll.gg/poe2/build-guides/"));
    }
    println!("Maxroll: {} live guide links", entries.len());
}

#[test]
#[ignore = "live Mobalytics catalogue, selected native export and isolated PoB2 import"]
fn live_mobalytics_export() { live_guide("mobalytics"); }
