import { useState } from "react";
import { useDirectRules } from "@/hooks/useRules";
import { Plus, Trash2 } from "lucide-react";

export default function CustomDirect() {
  const { rules, addDomain, removeDomain } = useDirectRules();
  const [input, setInput] = useState("");

  const domains = rules?.rules[0]?.domain_suffix ?? [];

  const handleAdd = async () => {
    const d = input.trim();
    if (!d) return;
    await addDomain(d);
    setInput("");
  };

  return (
    <div className="space-y-3">
      <p className="text-sm text-muted-foreground">
        These domains always connect directly, bypassing the proxy.
      </p>

      <div className="flex gap-2">
        <input
          type="text"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && handleAdd()}
          placeholder="example.com"
          className="flex-1 bg-secondary border border-border rounded px-3 py-2 text-sm focus:outline-none focus:ring-1 focus:ring-ring"
        />
        <button
          onClick={handleAdd}
          className="flex items-center gap-1 bg-primary text-primary-foreground px-3 py-2 rounded text-sm font-medium hover:bg-primary/90 transition-colors"
        >
          <Plus size={14} /> Add
        </button>
      </div>

      <ul className="space-y-1">
        {domains.map((d) => (
          <li
            key={d}
            className="flex items-center justify-between px-3 py-2 bg-secondary rounded text-sm"
          >
            <span className="font-mono">{d}</span>
            <button
              onClick={() => removeDomain(d)}
              className="text-muted-foreground hover:text-destructive transition-colors"
            >
              <Trash2 size={14} />
            </button>
          </li>
        ))}
        {domains.length === 0 && (
          <p className="text-muted-foreground text-sm py-2">No custom rules yet.</p>
        )}
      </ul>
    </div>
  );
}