import { useEffect } from "react";
import { useProxy } from "@/hooks/useProxy";
import { initialize } from "@/lib/tauri";
import { cn } from "@/lib/utils";
import { Loader2 } from "lucide-react";

export default function Home() {
  const { status, isConnected, isConnecting, connect, disconnect } = useProxy();

  useEffect(() => {
    initialize().catch(console.error);
  }, []);

  const handleToggle = () => {
    if (isConnected || isConnecting) {
      disconnect();
    } else {
      connect();
    }
  };

  const statusLabel =
    isConnected ? "Connected"
    : isConnecting ? "Connecting..."
    : typeof status === "object" ? "Error"
    : "Disconnected";

  const statusColor =
    isConnected ? "text-primary"
    : isConnecting ? "text-yellow-400"
    : typeof status === "object" ? "text-destructive"
    : "text-muted-foreground";

  return (
    <div className="flex flex-col items-center justify-center h-full gap-8 p-8">
      <div className="text-center">
        <h1 className="text-2xl font-semibold text-foreground">Proxy Client</h1>
        <p className={cn("mt-1 text-sm", statusColor)}>{statusLabel}</p>
      </div>

      {/* Main toggle button */}
      <button
        onClick={handleToggle}
        disabled={isConnecting}
        className={cn(
          "relative w-32 h-32 rounded-full border-4 transition-all duration-300",
          "flex items-center justify-center",
          "focus:outline-none focus-visible:ring-2 focus-visible:ring-ring",
          isConnected
            ? "border-primary bg-primary/10 hover:bg-primary/20"
            : "border-border bg-secondary hover:bg-secondary/80",
          isConnecting && "opacity-70 cursor-not-allowed",
        )}
      >
        {isConnecting ? (
          <Loader2 size={40} className="animate-spin text-yellow-400" />
        ) : (
          <span
            className={cn(
              "text-4xl font-bold transition-colors",
              isConnected ? "text-primary" : "text-muted-foreground",
            )}
          >
            ⏻
          </span>
        )}
      </button>

      {typeof status === "object" && (
        <p className="text-destructive text-sm text-center max-w-xs">
          {status.error}
        </p>
      )}
    </div>
  );
}