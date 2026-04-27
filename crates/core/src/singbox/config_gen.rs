use crate::config::{
    app_config::{AppConfig, LogLevel, RoutingMode, TunStack},
    proxy_config::{ProxyConfig, ProxyProtocol},
};
use serde_json::{json, Value};
use std::path::Path;

/// Генерирует полный `config.json` для sing-box из настроек приложения.
///
/// Центральная функция, переводящая пользовательские настройки в конфиг sing-box.
/// Все комбинации RoutingMode × ProxyProtocol обрабатываются здесь.
pub fn generate(app_config: &AppConfig, proxy_config: &ProxyConfig, rules_dir: &Path) -> Value {
    let log = build_log(&app_config.log_level);
    let dns = build_dns(&app_config.dns_server);
    let inbounds = build_inbounds(&app_config.tun_stack);
    let outbounds = build_outbounds(proxy_config);
    let route = build_route(app_config, rules_dir);

    json!({
        "log": log,
        "dns": dns,
        "inbounds": inbounds,
        "outbounds": outbounds,
        "route": route
    })
}

fn build_log(level: &LogLevel) -> Value {
    let level_str = match level {
        LogLevel::Trace => "trace",
        LogLevel::Debug => "debug",
        LogLevel::Info => "info",
        LogLevel::Warn => "warn",
        LogLevel::Error => "error",
    };
    json!({ "level": level_str })
}

fn build_dns(server: &str) -> Value {
    json!({
        "servers": [{ "type": "udp", "tag": "default", "server": server }],
        "strategy": "ipv4_only"
    })
}

fn build_inbounds(stack: &TunStack) -> Value {
    let stack_str = match stack {
        TunStack::System => "system",
        TunStack::Gvisor => "gvisor",
        TunStack::Mixed => "mixed",
    };
    json!([{
        "type": "tun",
        "tag": "tun-in",
        "interface_name": "tun0",
        "address": ["172.19.0.1/30"],
        "auto_route": true,
        "strict_route": true,
        "stack": stack_str
    }])
}

fn build_outbounds(proxy: &ProxyConfig) -> Value {
    let proxy_outbound = build_proxy_outbound(proxy);
    json!([proxy_outbound, { "type": "direct", "tag": "direct" }])
}

fn build_proxy_outbound(proxy: &ProxyConfig) -> Value {
    match &proxy.protocol {
        ProxyProtocol::VlessXtlsReality {
            uuid, flow, server_name, public_key, short_id, fingerprint,
        } => json!({
            "type": "vless",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "uuid": uuid,
            "flow": flow,
            "tls": {
                "enabled": true,
                "server_name": server_name,
                "utls": { "enabled": true, "fingerprint": fingerprint },
                "reality": {
                    "enabled": true,
                    "public_key": public_key,
                    "short_id": short_id
                }
            }
        }),
        ProxyProtocol::VlessWsTls { uuid, path, host } => json!({
            "type": "vless",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "uuid": uuid,
            "transport": { "type": "ws", "path": path, "headers": { "Host": host } },
            "tls": { "enabled": true, "server_name": host }
        }),
        ProxyProtocol::VmessWsTls { uuid, path, host, alter_id } => json!({
            "type": "vmess",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "uuid": uuid,
            "alter_id": alter_id,
            "transport": { "type": "ws", "path": path, "headers": { "Host": host } },
            "tls": { "enabled": true, "server_name": host }
        }),
        ProxyProtocol::Trojan { password, server_name } => json!({
            "type": "trojan",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "password": password,
            "tls": { "enabled": true, "server_name": server_name }
        }),
        ProxyProtocol::Hysteria2 { password, server_name } => json!({
            "type": "hysteria2",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "password": password,
            "tls": { "enabled": true, "server_name": server_name }
        }),
        ProxyProtocol::TuicV5 { uuid, password, server_name } => json!({
            "type": "tuic",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "uuid": uuid,
            "password": password,
            "congestion_control": "bbr",
            "tls": { "enabled": true, "server_name": server_name }
        }),
        ProxyProtocol::Shadowsocks { method, password } => json!({
            "type": "shadowsocks",
            "tag": "proxy",
            "server": proxy.server,
            "server_port": proxy.port,
            "method": method,
            "password": password
        }),
    }
}

fn build_route(app_config: &AppConfig, rules_dir: &Path) -> Value {
    let geo = &app_config.geo_sets;
    let rules_dir_str = rules_dir.to_string_lossy();

    let mut rule_sets: Vec<Value> = vec![
        json!({
            "tag": "custom-direct",
            "type": "local",
            "format": "source",
            "path": format!("{rules_dir_str}/custom-direct.json")
        }),
        json!({
            "tag": "custom-proxy",
            "type": "local",
            "format": "source",
            "path": format!("{rules_dir_str}/custom-proxy.json")
        }),
    ];

    if geo.use_geosite_gov_ru {
        rule_sets.push(json!({
            "tag": "geosite-category-gov-ru",
            "type": "local",
            "format": "binary",
            "path": format!("{rules_dir_str}/geosite-category-gov-ru.srs")
        }));
    }
    if geo.use_geosite_ru_blocked {
        rule_sets.push(json!({
            "tag": "geosite-ru-blocked",
            "type": "local",
            "format": "binary",
            "path": format!("{rules_dir_str}/geosite-ru-blocked.srs")
        }));
    }
    if geo.use_geoip_ru_blocked {
        rule_sets.push(json!({
            "tag": "geoip-ru-blocked",
            "type": "local",
            "format": "binary",
            "path": format!("{rules_dir_str}/geoip-ru-blocked.srs")
        }));
    }

    let routing_rules = build_routing_rules(app_config);

    json!({
        "auto_detect_interface": true,
        "rule_set": rule_sets,
        "rules": routing_rules,
        "final": route_final(&app_config.routing_mode)
    })
}

fn build_routing_rules(cfg: &AppConfig) -> Value {
    let geo = &cfg.geo_sets;
    let mut rules = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "ip_is_private": true, "action": "route", "outbound": "direct" }),
    ];

    match &cfg.routing_mode {
        RoutingMode::Global => {
            // После проверки приватных IP весь трафик идёт через прокси
            rules.push(json!({ "action": "route", "outbound": "proxy" }));
        }
        RoutingMode::SelectiveProxy {
            use_geo_blocked,
            use_custom_proxy,
        } => {
            // Напрямую: custom-direct + госсайты
            let mut direct_sets: Vec<&str> = vec!["custom-direct"];
            if geo.use_geosite_gov_ru {
                direct_sets.push("geosite-category-gov-ru");
            }
            rules.push(json!({
                "rule_set": direct_sets,
                "action": "route",
                "outbound": "direct"
            }));

            // Через прокси: custom-proxy + заблокированные гео-наборы
            let mut proxy_sets: Vec<&str> = vec![];
            if *use_custom_proxy {
                proxy_sets.push("custom-proxy");
            }
            if *use_geo_blocked {
                if geo.use_geosite_ru_blocked {
                    proxy_sets.push("geosite-ru-blocked");
                }
                if geo.use_geoip_ru_blocked {
                    proxy_sets.push("geoip-ru-blocked");
                }
            }
            if !proxy_sets.is_empty() {
                rules.push(json!({
                    "rule_set": proxy_sets,
                    "action": "route",
                    "outbound": "proxy"
                }));
            }
        }
        RoutingMode::SelectiveDirect {
            use_geo_gov,
            use_custom_direct,
        } => {
            // Исключения для прямого подключения
            let mut direct_sets: Vec<&str> = vec![];
            if *use_custom_direct {
                direct_sets.push("custom-direct");
            }
            if *use_geo_gov && geo.use_geosite_gov_ru {
                direct_sets.push("geosite-category-gov-ru");
            }
            if !direct_sets.is_empty() {
                rules.push(json!({
                    "rule_set": direct_sets,
                    "action": "route",
                    "outbound": "direct"
                }));
            }
        }
    }

    json!(rules)
}

fn route_final(mode: &RoutingMode) -> &'static str {
    match mode {
        RoutingMode::Global | RoutingMode::SelectiveDirect { .. } => "proxy",
        RoutingMode::SelectiveProxy { .. } => "direct",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        app_config::{AppConfig, GeoSetConfig, RoutingMode},
        proxy_config::{ProxyConfig, ProxyProtocol},
    };
    use std::path::PathBuf;

    fn test_proxy() -> ProxyConfig {
        ProxyConfig {
            server: "1.2.3.4".to_string(),
            port: 443,
            protocol: ProxyProtocol::VlessXtlsReality {
                uuid: "test-uuid".to_string(),
                flow: "xtls-rprx-vision".to_string(),
                server_name: "www.microsoft.com".to_string(),
                public_key: "pubkey".to_string(),
                short_id: "shortid".to_string(),
                fingerprint: "chrome".to_string(),
            },
        }
    }

    #[test]
    fn global_mode_routes_all_to_proxy() {
        let mut cfg = AppConfig::default();
        cfg.routing_mode = RoutingMode::Global;
        let config = generate(&cfg, &test_proxy(), &PathBuf::from("/etc/sing-box/rules"));
        let final_route = &config["route"]["final"];
        assert_eq!(final_route, "proxy");
    }

    #[test]
    fn selective_proxy_final_is_direct() {
        let cfg = AppConfig::default(); // defaults to SelectiveProxy
        let config = generate(&cfg, &test_proxy(), &PathBuf::from("/etc/sing-box/rules"));
        assert_eq!(config["route"]["final"], "direct");
    }

    #[test]
    fn selective_direct_final_is_proxy() {
        let mut cfg = AppConfig::default();
        cfg.routing_mode = RoutingMode::SelectiveDirect {
            use_geo_gov: true,
            use_custom_direct: true,
        };
        let config = generate(&cfg, &test_proxy(), &PathBuf::from("/etc/sing-box/rules"));
        assert_eq!(config["route"]["final"], "proxy");
    }

    #[test]
    fn no_geo_sets_produces_no_binary_rule_sets() {
        let mut cfg = AppConfig::default();
        cfg.geo_sets = GeoSetConfig {
            use_geoip_ru_blocked: false,
            use_geosite_ru_blocked: false,
            use_geosite_gov_ru: false,
        };
        let config = generate(&cfg, &test_proxy(), &PathBuf::from("/rules"));
        let sets = config["route"]["rule_set"].as_array().unwrap();
        // Должны остаться только custom-direct и custom-proxy
        assert_eq!(sets.len(), 2);
    }
}
