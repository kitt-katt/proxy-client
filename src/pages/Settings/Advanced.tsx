import type { AppConfig, TunStack, LogLevel } from "@/types";

interface Props {
  config: AppConfig;
  onUpdate: (updates: Partial<AppConfig>) => Promise<void>;
}

export default function AdvancedSection({ config, onUpdate }: Props) {
  return (
    <section className="space-y-4">
      <h2 className="text-sm font-medium text-muted-foreground uppercase tracking-wide">
        Advanced
      </h2>

      <div className="space-y-3">
        <Field label="DNS Server">
          <input
            type="text"
            value={config.dns_server}
            onChange={(e) => onUpdate({ dns_server: e.target.value })}
            className="bg-secondary border border-border rounded px-3 py-1.5 text-sm w-full focus:outline-none focus:ring-1 focus:ring-ring"
            placeholder="8.8.8.8"
          />
        </Field>

        <Field label="TUN Stack">
          <select
            value={config.tun_stack}
            onChange={(e) => onUpdate({ tun_stack: e.target.value as TunStack })}
            className="bg-secondary border border-border rounded px-3 py-1.5 text-sm w-full focus:outline-none"
          >
            <option value="system">System</option>
            <option value="gvisor">gVisor</option>
            <option value="mixed">Mixed</option>
          </select>
        </Field>

        <Field label="Log Level">
          <select
            value={config.log_level}
            onChange={(e) => onUpdate({ log_level: e.target.value as LogLevel })}
            className="bg-secondary border border-border rounded px-3 py-1.5 text-sm w-full focus:outline-none"
          >
            {(["trace", "debug", "info", "warn", "error"] as LogLevel[]).map((l) => (
              <option key={l} value={l}>{l}</option>
            ))}
          </select>
        </Field>
      </div>
    </section>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-4">
      <span className="text-sm text-muted-foreground w-28 shrink-0">{label}</span>
      <div className="flex-1">{children}</div>
    </div>
  );
}