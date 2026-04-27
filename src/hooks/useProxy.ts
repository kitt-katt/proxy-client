import { useCallback, useEffect } from "react";
import { connect, disconnect, getStatus, onStatusChange } from "@/lib/tauri";
import { useProxyStore } from "@/store/proxyStore";

export function useProxy() {
  const { status, setStatus } = useProxyStore();

  useEffect(() => {
    getStatus().then(setStatus).catch(console.error);
    const unlisten = onStatusChange(setStatus);
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [setStatus]);

  const handleConnect = useCallback(async () => {
    setStatus("connecting");
    try {
      await connect();
    } catch (e) {
      setStatus({ error: String(e) });
    }
  }, [setStatus]);

  const handleDisconnect = useCallback(async () => {
    try {
      await disconnect();
    } catch (e) {
      setStatus({ error: String(e) });
    }
  }, [setStatus]);

  const isConnected = status === "connected";
  const isConnecting = status === "connecting";

  return { status, isConnected, isConnecting, connect: handleConnect, disconnect: handleDisconnect };
}