import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppConfig, ProxyStatus, CustomRuleSet } from "@/types";

// --- Proxy ---
export const connect = () => invoke<void>("connect");
export const disconnect = () => invoke<void>("disconnect");
export const getStatus = () => invoke<ProxyStatus>("get_status");

// --- Config ---
export const getConfig = () => invoke<AppConfig>("get_config");
export const saveConfig = (config: AppConfig) =>
  invoke<void>("save_config", { config });

// --- Rules ---
export const getCustomDirect = () =>
  invoke<CustomRuleSet>("get_custom_direct");
export const getCustomProxy = () => invoke<CustomRuleSet>("get_custom_proxy");
export const addDirectDomain = (domain: string) =>
  invoke<void>("add_direct_domain", { domain });
export const addProxyDomain = (domain: string) =>
  invoke<void>("add_proxy_domain", { domain });
export const removeDirectDomain = (domain: string) =>
  invoke<void>("remove_direct_domain", { domain });
export const removeProxyDomain = (domain: string) =>
  invoke<void>("remove_proxy_domain", { domain });

// --- Server ---
export const initialize = () => invoke<void>("initialize");

// --- Events ---
export const onStatusChange = (cb: (status: ProxyStatus) => void) =>
  listen<ProxyStatus>("proxy:status", (e) => cb(e.payload));

export const onUpdateAvailable = (cb: (version: string) => void) =>
  listen<string>("update:available", (e) => cb(e.payload));