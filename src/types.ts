// Mirror of Rust types in crates/core/src/ — keep in sync

export type ProxyStatus =
  | "disconnected"
  | "connecting"
  | "connected"
  | { error: string };

export type LogLevel = "trace" | "debug" | "info" | "warn" | "error";
export type TunStack = "system" | "gvisor" | "mixed";

export type RoutingMode =
  | { type: "global" }
  | { type: "selective_proxy"; use_geo_blocked: boolean; use_custom_proxy: boolean }
  | { type: "selective_direct"; use_geo_gov: boolean; use_custom_direct: boolean };

export interface GeoSetConfig {
  use_geoip_ru_blocked: boolean;
  use_geosite_ru_blocked: boolean;
  use_geosite_gov_ru: boolean;
}

export interface AppConfig {
  routing_mode: RoutingMode;
  domain_pool: string[];
  dns_server: string;
  tun_stack: TunStack;
  log_level: LogLevel;
  geo_sets: GeoSetConfig;
}

export interface RuleEntry {
  domain_suffix: string[];
  ip_cidr: string[];
  process_name: string[];
}

export interface CustomRuleSet {
  version: number;
  rules: RuleEntry[];
}