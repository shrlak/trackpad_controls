import { AppWindow } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";

const icons = new Map<string, Promise<string | null>>();

export function AppIcon({ bundleId, size = 18 }: { bundleId: string; size?: number }) {
  const [source, setSource] = useState<string | null>(null);
  useEffect(() => {
    let current = true;
    if (!icons.has(bundleId)) icons.set(bundleId, api.appIcon(bundleId).catch(() => null));
    void icons.get(bundleId)!.then((icon) => current && setSource(icon));
    return () => { current = false; };
  }, [bundleId]);
  return source
    ? <img src={source} width={size} height={size} alt="" />
    : <AppWindow size={size} aria-hidden />;
}
