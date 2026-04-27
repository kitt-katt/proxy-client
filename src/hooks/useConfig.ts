import { useCallback, useEffect } from "react";
import { getConfig, saveConfig } from "@/lib/tauri";
import { useConfigStore } from "@/store/configStore";
import type { AppConfig } from "@/types";

export function useConfig() {
  const { config, setConfig } = useConfigStore();

  useEffect(() => {
    getConfig().then(setConfig).catch(console.error);
  }, [setConfig]);

  const updateConfig = useCallback(
    async (updates: Partial<AppConfig>) => {
      if (!config) return;
      const next = { ...config, ...updates };
      await saveConfig(next);
      setConfig(next);
    },
    [config, setConfig],
  );

  return { config, updateConfig };
}