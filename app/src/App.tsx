import { listen } from "@tauri-apps/api/event";
import {
  AlertCircle,
  FolderOpen,
  Loader2,
  RefreshCw,
  Settings as SettingsIcon,
  Sparkles,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Toaster, toast } from "sonner";
import appIcon from "./assets/app-icon.png";
import { BootScreen } from "./components/BootScreen";
import { Button } from "./components/ui/button";
import {
  api,
  type BootstrapStatus,
  type QuickEnhancePayload,
} from "./lib/api";
import { I18nProvider, useI18n, type Language } from "./lib/i18n";
import { cn } from "./lib/utils";
import { Picker } from "./pages/Picker";
import { Settings } from "./pages/Settings";

type View = "picker" | "settings";

function RailButton({
  active = false,
  title,
  onClick,
  children,
}: {
  active?: boolean;
  title: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      title={title}
      aria-label={title}
      onClick={onClick}
      className={cn(
        "relative flex h-10 w-10 items-center justify-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-offset-1 focus-visible:ring-offset-card",
        active
          ? "bg-primary/10 text-primary"
          : "text-muted-foreground hover:bg-secondary hover:text-foreground",
      )}
    >
      {active && (
        <span className="absolute -left-[7px] top-1/2 h-5 w-[3px] -translate-y-1/2 rounded-r-full bg-primary" />
      )}
      {children}
    </button>
  );
}

export default function App() {
  const [language, setLanguage] = useState<Language>("zh");
  return (
    <I18nProvider language={language}>
      <AppShell onLanguageChange={setLanguage} />
    </I18nProvider>
  );
}

function AppShell({
  onLanguageChange,
}: {
  onLanguageChange: (language: Language) => void;
}) {
  const { t } = useI18n();
  const [status, setStatus] = useState<BootstrapStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [view, setView] = useState<View>("picker");
  const [quick, setQuick] = useState<
    (QuickEnhancePayload & { nonce: number }) | null
  >(null);
  const bootStarted = useRef(Date.now());
  const [bootVisible, setBootVisible] = useState(true);
  const [bootExiting, setBootExiting] = useState(false);
  const refreshSeq = useRef(0);

  const refresh = () => {
    const seq = ++refreshSeq.current;
    setRefreshing(true);
    api
      .bootstrap()
      .then((next) => {
        if (seq !== refreshSeq.current) return;
        setStatus(next);
        setError(null);
      })
      .catch((reason) => {
        if (seq !== refreshSeq.current) return;
        setError(String(reason));
        toast.error(String(reason));
      })
      .finally(() => {
        if (seq === refreshSeq.current) setRefreshing(false);
      });
  };

  useEffect(() => {
    refresh();
    void api.frontendReady().catch(() => undefined);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!status) return;
    onLanguageChange(
      status.config.general.language === "en" ? "en" : "zh",
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [status?.config.general.language]);

  useEffect(() => {
    const pending = listen<QuickEnhancePayload>("quick-enhance", (event) => {
      setView("picker");
      setQuick({
        text: event.payload.text ?? "",
        source: event.payload.source === "terminal" ? "terminal" : "clipboard",
        session: event.payload.session ?? null,
        auto: event.payload.auto ?? null,
        nonce: Date.now(),
      });
    });
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    if (!status || !bootVisible) return;
    const remaining = Math.max(0, 1100 - (Date.now() - bootStarted.current));
    const exitTimer = window.setTimeout(() => setBootExiting(true), remaining);
    const removeTimer = window.setTimeout(
      () => setBootVisible(false),
      remaining + 340,
    );
    return () => {
      window.clearTimeout(exitTimer);
      window.clearTimeout(removeTimer);
    };
  }, [status, bootVisible]);

  if (error && !status) {
    return (
      <div className="flex h-screen w-screen items-center justify-center bg-background p-6">
        <div className="w-full max-w-md rounded-lg border border-border bg-card p-6 shadow-sm">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-red-500/10 text-red-500">
              <AlertCircle size={18} />
            </div>
            <div>
              <h1 className="text-sm font-semibold">{t("initFailed")}</h1>
              <p className="mt-1 break-words text-xs text-muted-foreground">{error}</p>
            </div>
          </div>
          <div className="mt-5 flex gap-2">
            <Button onClick={refresh} disabled={refreshing}>
              {refreshing ? (
                <Loader2 size={14} className="animate-spin" />
              ) : (
                <RefreshCw size={14} />
              )}
              {t("retry")}
            </Button>
            <Button
              variant="outline"
              onClick={() =>
                void api.openDataDir().catch((reason) => toast.error(String(reason)))
              }
            >
              <FolderOpen size={14} />
              {t("openDataDir")}
            </Button>
          </div>
        </div>
        <Toaster position="bottom-right" richColors closeButton />
      </div>
    );
  }

  if (!status) {
    return <BootScreen ready={false} exiting={false} />;
  }

  const pageMeta = {
    picker: {
      title: t("pagePickerTitle"),
      desc: t("pagePickerDesc"),
    },
    settings: {
      title: t("pageSettingsTitle"),
      desc: t("pageSettingsDesc"),
    },
  }[view];
  const isOllama = status.model.provider === "ollama";
  const modelReady = isOllama
    ? status.model.checked &&
      status.model.reachable &&
      status.model.model_present
    : Boolean(status.config.model.model.trim());
  const statusText = isOllama
    ? status.model.checked
      ? status.model.reachable
        ? status.model.model_present
          ? t("statusOllamaConnected")
          : t("statusModelMissing")
        : t("statusOllamaDisconnected")
      : t("statusOllama")
    : t("statusOpenAiCompatible");
  const statusDot = isOllama
    ? modelReady
      ? "bg-emerald-500"
      : "bg-red-500"
    : "bg-primary";

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-background text-foreground">
      <aside className="flex w-14 shrink-0 select-none flex-col items-center border-r border-border bg-card py-3">
        <div
          className="mb-3 h-8 w-8 overflow-hidden rounded-lg"
          title="agent-wrapper"
        >
          <img
            src={appIcon}
            alt="agent-wrapper"
            className="h-full w-full object-cover"
          />
        </div>

        <nav className="flex flex-col items-center gap-1">
          <RailButton
            active={view === "picker"}
            title={t("pagePickerTitle")}
            onClick={() => setView("picker")}
          >
            <Sparkles size={19} />
          </RailButton>
        </nav>

        <div className="mt-auto flex flex-col items-center gap-1 pt-2">
          <RailButton
            title={t("openDataDir")}
            onClick={() =>
              void api
                .openDataDir()
                .catch((reason) => toast.error(String(reason)))
            }
          >
            <FolderOpen size={19} />
          </RailButton>
          <RailButton
            active={view === "settings"}
            title={t("pageSettingsTitle")}
            onClick={() => setView("settings")}
          >
            <SettingsIcon size={19} />
          </RailButton>
        </div>
      </aside>

      <div className="flex flex-1 flex-col overflow-hidden">
        <header className="flex h-14 shrink-0 items-center justify-between border-b border-border bg-card px-6">
          <div>
            <h1 className="text-lg font-semibold leading-tight">{pageMeta.title}</h1>
            <p className="text-xs text-muted-foreground">{pageMeta.desc}</p>
          </div>
          <div className="flex items-center gap-2">
            {modelReady ? (
              <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-secondary/60 px-2.5 py-1 text-[11px] text-muted-foreground">
                <span className={cn("h-1.5 w-1.5 rounded-full", statusDot)} />
                {statusText}
              </span>
            ) : (
              <button
                type="button"
                onClick={refresh}
                disabled={refreshing}
                title={t("retryCheck")}
                className="group inline-flex items-center gap-1.5 rounded-full border border-border bg-secondary/60 px-2.5 py-1 text-[11px] text-muted-foreground transition-colors hover:border-primary/30 hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-offset-1 focus-visible:ring-offset-card disabled:opacity-60"
              >
                <span className={cn("h-1.5 w-1.5 rounded-full", statusDot)} />
                {statusText}
                {refreshing ? (
                  <Loader2 size={12} className="animate-spin" />
                ) : (
                  <RefreshCw
                    size={12}
                    className="text-muted-foreground transition-colors group-hover:text-foreground"
                  />
                )}
              </button>
            )}
          </div>
        </header>

        <main className="flex-1 overflow-auto px-6 py-4">
          <div key={view} className="animate-fade-in h-full">
            {view === "picker" ? (
              <Picker status={status} quick={quick} />
            ) : (
              <Settings
                status={status}
                onRefresh={refresh}
                onLanguageChange={onLanguageChange}
              />
            )}
          </div>
        </main>
      </div>

      <Toaster position="bottom-right" richColors closeButton />
      {bootVisible && <BootScreen ready exiting={bootExiting} />}
    </div>
  );
}
