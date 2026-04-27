import { create } from "zustand";
import type { ProxyStatus } from "@/types";

interface ProxyStore {
  status: ProxyStatus;
  setStatus: (status: ProxyStatus) => void;
}

export const useProxyStore = create<ProxyStore>((set) => ({
  status: "disconnected",
  setStatus: (status) => set({ status }),
}));