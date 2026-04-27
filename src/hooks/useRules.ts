import { useCallback, useEffect, useState } from "react";
import {
  addDirectDomain,
  addProxyDomain,
  getCustomDirect,
  getCustomProxy,
  removeDirectDomain,
  removeProxyDomain,
} from "@/lib/tauri";
import type { CustomRuleSet } from "@/types";

export function useDirectRules() {
  const [rules, setRules] = useState<CustomRuleSet | null>(null);

  const refresh = useCallback(() => {
    getCustomDirect().then(setRules).catch(console.error);
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  const addDomain = useCallback(async (domain: string) => {
    await addDirectDomain(domain);
    refresh();
  }, [refresh]);

  const removeDomain = useCallback(async (domain: string) => {
    await removeDirectDomain(domain);
    refresh();
  }, [refresh]);

  return { rules, addDomain, removeDomain };
}

export function useProxyRules() {
  const [rules, setRules] = useState<CustomRuleSet | null>(null);

  const refresh = useCallback(() => {
    getCustomProxy().then(setRules).catch(console.error);
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  const addDomain = useCallback(async (domain: string) => {
    await addProxyDomain(domain);
    refresh();
  }, [refresh]);

  const removeDomain = useCallback(async (domain: string) => {
    await removeProxyDomain(domain);
    refresh();
  }, [refresh]);

  return { rules, addDomain, removeDomain };
}