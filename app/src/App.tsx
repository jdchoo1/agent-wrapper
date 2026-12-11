import { listen } from "@tauri-apps/api/event";
import { AlertCircle, Loader2, Settings2, Sparkles } from "lucide-react";
import { useEffect, useState } from "react";
import { Toaster, toast } from "sonner";
import { Badge } from "./components/ui/badge";
import { Button } from "./components/ui/button";
import { api, type BootstrapStatus } from "./lib/api";
import { Picker } from "./pages/Picker";
import { Settings } from "./pages/Settings";

type View = "picker" | "settings";

export default function App() {
  const [status, setStatus] = useState<BootstrapStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<View>("picker");
  const [quick, setQuick] = useState<{ text: string; nonce: number } | null>(null);

  const refresh = () => {
    api
      .bootstrap()
      .then((next) => {
        setStatus(next);
        setError(null);
      })
      .catch((reason) => {
        setError(String(reason));
        toast.error(String(reason));
      });
  };

  useEffect(() => {
    refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    const pending = listen<{ text?: string }>("quick-enhance", (event) => {
      setView("picker");
      setQuick({ text: event.payload.text ?? "", nonce: Date.now() });
    });
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  if (error && !status) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 bg-background">
        <AlertCircle size={28} className="text-red-500" />
        <p className="text-sm text-muted-foreground">初始化失败：{error}</p>
        <div className="flex gap-2">
          <Button onClick={refresh}>重试</Button>
          <Button
            variant="outline"
            onClick={() =>
              void api.openDataDir().catch((reason) => toast.error(String(reason)))
            }
          >
            打开配置目录
          </Button>
        </div>
      </div>
    );
  }

  if (!status) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 bg-background">
        <Loader2 size={26} className="animate-spin text-primary" />
        <p className="text-sm text-muted-foreground">正在检测本地 Ollama 与模型…</p>
      </div>
    );
  }

  const modelReady = status.ollama.reachable && status.ollama.model_present;

  return (
    <div className="flex h-full flex-col overflow-hidden bg-background text-foreground">
      <header className="flex shrink-0 items-center justify-between border-b border-border bg-card px-5 py-3">
        <div className="flex items-center gap-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
            <Sparkles size={16} />
          </div>
          <div>
            <h1 className="text-sm font-semibold">prompt-filter</h1>
            <p className="text-[11px] text-muted-foreground">
              发送前生成本地候选，选一个再发给 Agent
            </p>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          <Badge tone={modelReady ? "success" : "danger"}>
            <span
              className={`inline-block h-1.5 w-1.5 rounded-full ${
                modelReady ? "bg-emerald-500" : "bg-red-500"
              }`}
            />
            {status.ollama.reachable ? status.ollama.model : "Ollama 未连接"}
          </Badge>
          <Badge tone={status.hotkey_active ? "primary" : "neutral"}>
            {status.config.hotkey.enhance}
          </Badge>
          <Button
            variant={view === "settings" ? "secondary" : "ghost"}
            size="icon"
            title="设置"
            onClick={() => setView(view === "settings" ? "picker" : "settings")}
          >
            <Settings2 size={16} />
          </Button>
        </div>
      </header>

      <main className="flex-1 overflow-auto p-4">
        {view === "picker" ? (
          <Picker status={status} quick={quick} onStatusRefresh={refresh} />
        ) : (
          <Settings
            status={status}
            onRefresh={refresh}
            onBack={() => setView("picker")}
          />
        )}
      </main>

      <Toaster position="bottom-right" richColors closeButton />
    </div>
  );
}
