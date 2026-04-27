import { cn } from "@/lib/utils";
import type { AppConfig, RoutingMode } from "@/types";

interface Props {
  config: AppConfig;
  onUpdate: (updates: Partial<AppConfig>) => Promise<void>;
}

const MODES: { value: RoutingMode; title: string; description: string }[] = [
  {
    value: { type: "global" },
    title: "Global",
    description: "Route all traffic through the proxy",
  },
  {
    value: { type: "selective_proxy", use_geo_blocked: true, use_custom_proxy: true },
    title: "Smart (recommended)",
    description: "Direct by default; proxy for blocked sites",
  },
  {
    value: { type: "selective_direct", use_geo_gov: true, use_custom_direct: true },
    title: "Proxy-first",
    description: "Proxy by default; direct for trusted sites",
  },
];

export default function RoutingModeSection({ config, onUpdate }: Props) {
  return (
    <section>
      <h2 className="text-sm font-medium text-muted-foreground uppercase tracking-wide mb-3">
        Routing Mode
      </h2>
      <div className="grid gap-3">
        {MODES.map(({ value, title, description }) => {
          const isActive = config.routing_mode.type === value.type;
          return (
            <button
              key={value.type}
              onClick={() => onUpdate({ routing_mode: value })}
              className={cn(
                "flex flex-col items-start p-4 rounded-lg border text-left transition-colors",
                isActive
                  ? "border-primary bg-primary/10"
                  : "border-border hover:border-muted-foreground",
              )}
            >
              <span className={cn("font-medium", isActive && "text-primary")}>{title}</span>
              <span className="text-sm text-muted-foreground mt-0.5">{description}</span>
            </button>
          );
        })}
      </div>
    </section>
  );
}