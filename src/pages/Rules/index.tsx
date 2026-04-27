import { useState } from "react";
import { cn } from "@/lib/utils";
import CustomDirect from "./CustomDirect";
import CustomProxy from "./CustomProxy";

type Tab = "direct" | "proxy";

export default function RulesPage() {
  const [tab, setTab] = useState<Tab>("proxy");

  return (
    <div className="p-6 max-w-2xl mx-auto">
      <h1 className="text-xl font-semibold mb-6">Rules</h1>

      <div className="flex gap-1 p-1 bg-secondary rounded-lg mb-6 w-fit">
        {(["proxy", "direct"] as Tab[]).map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={cn(
              "px-4 py-1.5 rounded text-sm font-medium transition-colors capitalize",
              tab === t
                ? "bg-background text-foreground shadow-sm"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            {t === "proxy" ? "Proxy list" : "Direct list"}
          </button>
        ))}
      </div>

      {tab === "proxy" ? <CustomProxy /> : <CustomDirect />}
    </div>
  );
}