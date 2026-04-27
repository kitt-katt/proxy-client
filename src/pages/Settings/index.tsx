import { useConfig } from "@/hooks/useConfig";
import RoutingModeSection from "./RoutingMode";
import AdvancedSection from "./Advanced";

export default function SettingsPage() {
  const { config, updateConfig } = useConfig();

  if (!config) {
    return (
      <div className="flex items-center justify-center h-full text-muted-foreground">
        Loading…
      </div>
    );
  }

  return (
    <div className="p-6 max-w-2xl mx-auto space-y-8">
      <h1 className="text-xl font-semibold">Settings</h1>
      <RoutingModeSection config={config} onUpdate={updateConfig} />
      <AdvancedSection config={config} onUpdate={updateConfig} />
    </div>
  );
}