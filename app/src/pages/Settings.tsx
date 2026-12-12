import {
  Check,
  ChevronDown,
  CircleHelp,
  Cpu,
  Eye,
  EyeOff,
  List,
  Loader2,
  SlidersHorizontal,
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "../components/ui/card";
import { HotkeyRecorder } from "../components/ui/hotkey-recorder";
import { Input } from "../components/ui/input";
import { Switch } from "../components/ui/switch";
import {
  api,
  type BootstrapStatus,
  type Config,
  type ModelConfig,
  type ModelReport,
} from "../lib/api";
import { useI18n, type Language } from "../lib/i18n";
import { cn } from "../lib/utils";

const DEFAULT_ENDPOINTS: Record<ModelConfig["provider"], string> = {
  ollama: "http://localhost:11434",
  openai: "https://api.openai.com/v1",
};

type SaveState = "idle" | "saving" | "saved" | "invalid" | "error";

function configsEqual(left: Config, right: Config) {
  return JSON.stringify(left) === JSON.stringify(right);
}

function isDraftValid(config: Config) {
  const endpoint = config.model.endpoint.trim();
  return (
    (endpoint.startsWith("http://") || endpoint.startsWith("https://")) &&
    config.model.model.trim().length > 0 &&
    config.general.candidate_count >= 1 &&
    config.general.candidate_count <= 9 &&
    config.hotkey.enhance.trim().length > 0
  );
}

function ModelCombobox({
  value,
  options,
  open,
  onOpenChange,
  onChange,
  placeholder,
}: {
  value: string;
  options: string[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChange: (value: string) => void;
  placeholder: string;
}) {
  const { t } = useI18n();
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const handlePointerDown = (event: PointerEvent) => {
      if (!containerRef.current?.contains(event.target as Node)) {
        onOpenChange(false);
      }
    };
    document.addEventListener("pointerdown", handlePointerDown);
    return () => document.removeEventListener("pointerdown", handlePointerDown);
  }, [open, onOpenChange]);

  return (
    <div ref={containerRef} className="relative">
      <Input
        value={value}
        onChange={(event) => {
          onChange(event.target.value);
          if (!open && options.length > 0) onOpenChange(true);
        }}
        onFocus={() => {
          if (options.length > 0) onOpenChange(true);
        }}
        placeholder={placeholder}
        autoComplete="off"
        className={options.length > 0 ? "pr-9" : undefined}
      />
      {options.length > 0 && (
        <button
          type="button"
          aria-label={open ? t("collapseModelList") : t("expandModelList")}
          onClick={() => onOpenChange(!open)}
          className="absolute right-2 top-1/2 -translate-y-1/2 rounded p-0.5 text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
        >
          <ChevronDown
            size={14}
            className={cn("transition-transform", open && "rotate-180")}
          />
        </button>
      )}
      {open && options.length > 0 && (
        <div className="absolute left-0 right-0 top-full z-30 mt-1 max-h-56 overflow-auto rounded-md border border-border bg-card py-1 shadow-lg">
          {options.map((option) => (
            <button
              key={option}
              type="button"
              onClick={() => {
                onChange(option);
                onOpenChange(false);
              }}
              className="flex w-full items-center justify-between gap-2 px-3 py-1.5 text-left text-sm transition-colors hover:bg-secondary"
            >
              <span className="truncate">{option}</span>
              {option === value && (
                <Check size={13} className="shrink-0 text-primary" />
              )}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function Settings({
  status,
  onRefresh,
  onLanguageChange,
}: {
  status: BootstrapStatus;
  onRefresh: () => void;
  onLanguageChange: (language: Language) => void;
}) {
  const { t } = useI18n();
  const [config, setConfig] = useState<Config>(status.config);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [saveError, setSaveError] = useState<string | null>(null);
  const [fetching, setFetching] = useState(false);
  const [fetchReport, setFetchReport] = useState<ModelReport | null>(null);
  const [discoveredModels, setDiscoveredModels] = useState<string[]>(() =>
    status.model.provider === "ollama" && status.model.checked
      ? status.model.models
      : [],
  );
  const [showKey, setShowKey] = useState(false);
  const [modelMenuOpen, setModelMenuOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [clearOpen, setClearOpen] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [capturingHotkey, setCapturingHotkey] = useState(false);
  const savedConfigRef = useRef<Config>(status.config);
  const configRef = useRef(config);
  configRef.current = config;
  const onRefreshRef = useRef(onRefresh);
  onRefreshRef.current = onRefresh;
  const lastSaveErrorRef = useRef<string | null>(null);
  const capturingHotkeyRef = useRef(capturingHotkey);
  capturingHotkeyRef.current = capturingHotkey;

  useEffect(() => {
    if (configsEqual(configRef.current, savedConfigRef.current)) {
      savedConfigRef.current = status.config;
      if (!configsEqual(configRef.current, status.config)) {
        setConfig(status.config);
      }
    }
    setFetchReport((current) =>
      current &&
      status.config.model.provider === current.provider &&
      status.config.model.endpoint === current.endpoint
        ? current
        : null,
    );
    if (status.model.provider === "ollama" && status.model.checked) {
      setDiscoveredModels(status.model.models);
    }
  }, [status.config, status.model]);

  useEffect(() => {
    // Saving re-registers the global shortcut, so wait until recording ends.
    if (capturingHotkey) return;
    if (configsEqual(config, savedConfigRef.current)) {
      setSaveState("idle");
      setSaveError(null);
      return;
    }
    if (!isDraftValid(config)) {
      setSaveState("invalid");
      return;
    }

    setSaveState("saving");
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          const applied = await api.saveConfig(config);
          savedConfigRef.current = applied;
          lastSaveErrorRef.current = null;
          setSaveError(null);
          if (configsEqual(configRef.current, applied)) {
            setSaveState("saved");
          }
          onRefreshRef.current();
        } catch (error) {
          const message = String(error);
          setSaveState("error");
          setSaveError(message);
          if (lastSaveErrorRef.current !== message) {
            lastSaveErrorRef.current = message;
            toast.error(message);
          }
        }
      })();
    }, 350);

    return () => window.clearTimeout(timer);
  }, [config, capturingHotkey]);

  useEffect(
    () => () => {
      const pending = configRef.current;
      if (
        capturingHotkeyRef.current ||
        configsEqual(pending, savedConfigRef.current) ||
        !isDraftValid(pending)
      ) {
        return;
      }
      // Switching views unmounts Settings; flush edits that are still inside
      // the debounce window.
      void api
        .saveConfig(pending)
        .then((applied) => {
          savedConfigRef.current = applied;
          onRefreshRef.current();
        })
        .catch((error) =>
          toast.error(t("autosaveFailed", { error: String(error) })),
        );
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [],
  );

  useEffect(() => {
    if (!helpOpen && !clearOpen) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setHelpOpen(false);
        setClearOpen(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [helpOpen, clearOpen]);

  const patchConnection = (patch: Partial<ModelConfig>) => {
    setFetchReport(null);
    setDiscoveredModels([]);
    setModelMenuOpen(false);
    setConfig((current) => ({ ...current, model: { ...current.model, ...patch } }));
  };
  const setModel = (model: string) =>
    setConfig((current) => ({
      ...current,
      model: { ...current.model, model },
    }));
  const patchGeneral = (patch: Partial<Config["general"]>) =>
    setConfig((current) => ({ ...current, general: { ...current.general, ...patch } }));
  const patchHotkey = (patch: Partial<Config["hotkey"]>) =>
    setConfig((current) => ({ ...current, hotkey: { ...current.hotkey, ...patch } }));

  const changeProvider = (provider: ModelConfig["provider"]) => {
    if (provider === config.model.provider) return;
    setFetchReport(null);
    setDiscoveredModels([]);
    setModelMenuOpen(false);
    setConfig((current) => {
      const previousDefault = DEFAULT_ENDPOINTS[current.model.provider];
      const endpoint =
        !current.model.endpoint.trim() || current.model.endpoint === previousDefault
          ? DEFAULT_ENDPOINTS[provider]
          : current.model.endpoint;
      return {
        ...current,
        model: { ...current.model, provider, endpoint },
      };
    });
  };

  const changeLanguage = (language: Language) => {
    onLanguageChange(language);
    patchGeneral({ language });
  };

  const fetchModels = async () => {
    setFetching(true);
    setFetchReport(null);
    try {
      const report = await api.fetchModels(config.model);
      setFetchReport(report);
      if (report.reachable) {
        setDiscoveredModels(report.models);
        setModelMenuOpen(report.models.length > 0);
        toast.success(t("modelsFetched", { count: report.models.length }));
      } else {
        setDiscoveredModels([]);
        setModelMenuOpen(false);
        toast.error(report.error ?? t("fetchModelsFailed"));
      }
    } catch (error) {
      toast.error(String(error));
    } finally {
      setFetching(false);
    }
  };

  const clearCache = async () => {
    setClearing(true);
    try {
      await api.clearCache();
      setClearOpen(false);
      toast.success(t("cacheCleared"));
      onRefreshRef.current();
    } catch (error) {
      toast.error(String(error));
    } finally {
      setClearing(false);
    }
  };

  const provider = config.model.provider;
  const isOllama = provider === "ollama";
  const connectionMatchesSaved =
    config.model.provider === status.config.model.provider &&
    config.model.endpoint === status.config.model.endpoint &&
    config.model.api_key === status.config.model.api_key;
  const report = fetchReport ?? (connectionMatchesSaved ? status.model : null);
  const modelInList = discoveredModels.includes(config.model.model);

  const statusTone = isOllama
    ? report?.checked
      ? report.reachable
        ? "success"
        : "danger"
      : "neutral"
    : report?.checked
      ? report.reachable
        ? "success"
        : "danger"
      : "primary";
  const statusLabel = isOllama
    ? report?.checked
      ? report.reachable
        ? t("connected")
        : t("disconnected")
      : t("untested")
    : report?.checked
      ? report.reachable
        ? t("connected")
        : t("connectionFailed")
      : t("externalProvider");

  const modelTone =
    report?.checked && report.reachable
      ? modelInList
        ? "success"
        : "danger"
      : "neutral";

  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-3 pb-4">
      <Card className="rounded-lg">
        <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-3">
          <div>
            <CardTitle className="flex items-center gap-2 text-base">
              <Cpu size={16} className="text-primary" />
              {t("modelConfigTitle")}
              <button
                type="button"
                title={t("modelConfigHelpTitle")}
                aria-label={t("modelConfigHelpTitle")}
                onClick={() => setHelpOpen(true)}
                className="rounded p-0.5 text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
              >
                <CircleHelp size={14} />
              </button>
            </CardTitle>
            <CardDescription>{t("modelConfigDesc")}</CardDescription>
          </div>
          <div className="flex shrink-0 flex-col items-end gap-2">
            <Badge tone={statusTone}>{statusLabel}</Badge>
            <Button
              variant="outline"
              size="sm"
              onClick={() => void fetchModels()}
              disabled={fetching}
              title={
                isOllama ? t("fetchModelsOllamaTitle") : t("fetchModelsOpenaiTitle")
              }
            >
              {fetching ? (
                <Loader2 size={13} className="animate-spin" />
              ) : (
                <List size={13} />
              )}
              {t("fetchModels")}
            </Button>
          </div>
        </CardHeader>
        <CardContent className="grid gap-3 px-5 pb-4 pt-2">
          <div className="flex items-center gap-1.5 text-xs">
            <Badge tone={modelTone}>
              {t("modelBadgeLabel", {
                model: config.model.model || t("notSet"),
              })}
            </Badge>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              {t("provider")}
              <select
                value={provider}
                onChange={(event) =>
                  changeProvider(event.target.value as ModelConfig["provider"])
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-ring/20"
              >
                <option value="ollama">{t("providerOllama")}</option>
                <option value="openai">{t("providerOpenai")}</option>
              </select>
            </label>
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              {t("model")}
              <ModelCombobox
                value={config.model.model}
                options={discoveredModels}
                open={modelMenuOpen}
                onOpenChange={setModelMenuOpen}
                onChange={setModel}
                placeholder={
                  isOllama
                    ? t("modelPlaceholderOllama")
                    : t("modelPlaceholderOpenai")
                }
              />
            </label>
          </div>

          <label className="grid gap-1.5 text-xs text-muted-foreground">
            {isOllama ? "Endpoint" : "Base URL"}
            <Input
              value={config.model.endpoint}
              onChange={(event) => patchConnection({ endpoint: event.target.value })}
              placeholder={DEFAULT_ENDPOINTS[provider]}
            />
          </label>

          {!isOllama && (
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              API Key
              <div className="relative">
                <Input
                  type={showKey ? "text" : "password"}
                  value={config.model.api_key}
                  onChange={(event) => patchConnection({ api_key: event.target.value })}
                  placeholder="sk-..."
                  autoComplete="off"
                  className="pr-9"
                />
                <button
                  type="button"
                  aria-label={showKey ? t("hideApiKey") : t("showApiKey")}
                  onClick={() => setShowKey((current) => !current)}
                  className="absolute right-2 top-1/2 -translate-y-1/2 rounded p-0.5 text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
                >
                  {showKey ? <EyeOff size={14} /> : <Eye size={14} />}
                </button>
              </div>
            </label>
          )}
        </CardContent>
      </Card>

      <Card className="rounded-lg">
        <CardHeader>
          <CardTitle className="flex items-center gap-2 text-base">
            <SlidersHorizontal size={16} className="text-primary" />
            {t("enhancementSettings")}
          </CardTitle>
          <CardDescription>{t("enhancementSettingsDesc")}</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-3 px-5 pb-4 pt-2">
          <div className="grid gap-3 md:grid-cols-3">
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              <span className="flex h-5 items-center">
                {t("candidateCountLabel")}
              </span>
              <Input
                type="number"
                min={1}
                max={9}
                value={config.general.candidate_count}
                onChange={(event) =>
                  patchGeneral({ candidate_count: Number(event.target.value) || 3 })
                }
              />
            </label>
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              <span className="flex h-5 items-center">{t("defaultMode")}</span>
              <select
                value={config.general.mode}
                onChange={(event) =>
                  patchGeneral({ mode: event.target.value as Config["general"]["mode"] })
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-ring/20"
              >
                <option value="dev">{t("modeDev")}</option>
                <option value="image">{t("modeImage")}</option>
                <option value="general">{t("modeGeneral")}</option>
              </select>
            </label>
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              <span className="flex h-5 items-center">
                {t("interfaceLanguage")}
              </span>
              <select
                value={config.general.language ?? "zh"}
                onChange={(event) =>
                  changeLanguage(event.target.value as Language)
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-ring/20"
              >
                <option value="zh">{t("languageZh")}</option>
                <option value="en">{t("languageEn")}</option>
              </select>
            </label>
          </div>

          <div className="rounded-lg border border-border p-3">
            <HotkeyRecorder
              value={config.hotkey.enhance}
              onChange={(enhance) => patchHotkey({ enhance })}
              onRecordingChange={setCapturingHotkey}
              action={
                <div className="flex items-center gap-2 text-[11px] text-muted-foreground">
                  <span>{t("enabled")}</span>
                  <Switch
                    checked={config.hotkey.enabled}
                    onChange={(checked) => patchHotkey({ enabled: checked })}
                    label={t("enableHotkey")}
                  />
                </div>
              }
            />
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">{t("readAgentContext")}</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  {t("readAgentContextDesc")}
                </p>
              </div>
              <Switch
                checked={config.general.include_agent_context}
                onChange={(checked) =>
                  patchGeneral({ include_agent_context: checked })
                }
                label={t("readAgentContext")}
              />
            </div>

            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">{t("autoStart")}</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  {t("autoStartDesc")}
                </p>
              </div>
              <Switch
                checked={config.general.auto_start}
                onChange={(checked) => patchGeneral({ auto_start: checked })}
                label={t("autoStart")}
              />
            </div>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">{t("autoEnterTitle")}</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  {t("autoEnterDesc")}
                </p>
              </div>
              <Switch
                checked={config.general.auto_enter}
                onChange={(checked) => patchGeneral({ auto_enter: checked })}
                label={t("autoEnterTitle")}
              />
            </div>

            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">{t("autoIdleTitle")}</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  {t("autoIdleDesc")}
                </p>
              </div>
              <Switch
                checked={config.general.auto_idle}
                onChange={(checked) => patchGeneral({ auto_idle: checked })}
                label={t("autoIdleTitle")}
              />
            </div>
          </div>
        </CardContent>
      </Card>

      <Card className="rounded-lg">
        <CardHeader>
          <CardTitle className="flex items-center gap-2 text-base">
            <Trash2 size={16} className="text-primary" />
            {t("maintenanceTitle")}
          </CardTitle>
          <CardDescription>{t("cacheDesc")}</CardDescription>
        </CardHeader>
        <CardContent className="px-5 pb-4 pt-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => setClearOpen(true)}
          >
            <Trash2 size={13} />
            {t("clearCache")}
          </Button>
        </CardContent>
      </Card>

      <div
        className="flex min-h-4 items-center justify-end gap-1.5 text-[11px] text-muted-foreground"
        aria-live="polite"
        title={saveState === "error" ? saveError ?? undefined : undefined}
      >
        {saveState === "saving" && (
          <>
            <Loader2 size={11} className="animate-spin" />
            {t("saving")}
          </>
        )}
        {saveState === "saved" && (
          <>
            <Check size={11} className="text-emerald-600" />
            {t("saved")}
          </>
        )}
        {saveState === "invalid" && (
          <span className="text-amber-600">{t("invalidConfig")}</span>
        )}
        {saveState === "error" && (
          <span className="text-red-500">{t("autosaveFailedShort")}</span>
        )}
      </div>

      {helpOpen && (
        <div
          role="presentation"
          onClick={(event) => {
            if (event.target === event.currentTarget) setHelpOpen(false);
          }}
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 p-4 backdrop-blur-sm"
        >
          <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="model-help-title"
            className="w-full max-w-md rounded-xl border border-border bg-card p-5 shadow-xl"
          >
            <div className="flex items-start justify-between gap-3">
              <div>
                <h3 id="model-help-title" className="text-sm font-semibold">
                  {t("modelConfigHelpTitle")}
                </h3>
                <p className="mt-1 text-xs text-muted-foreground">
                  {t("currentProvider", {
                    provider: isOllama ? "Ollama" : "OpenAI Compatible",
                  })}
                </p>
              </div>
              <button
                type="button"
                aria-label={t("close")}
                onClick={() => setHelpOpen(false)}
                className="rounded p-1 text-muted-foreground transition-colors hover:bg-secondary hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
              >
                <X size={16} />
              </button>
            </div>

            <div className="mt-4 grid gap-2 text-xs leading-relaxed text-muted-foreground">
              {isOllama ? (
                <>
                  <p>{t("ollamaNoKey")}</p>
                  <p>
                    {t("ollamaPullBefore")}
                    <code className="ml-1 rounded bg-secondary px-1">
                      ollama pull {config.model.model || t("ollamaPullModel")}
                    </code>
                  </p>
                  <p>{t("ollamaFetchHint")}</p>
                </>
              ) : (
                <>
                  <p>{t("openaiBaseUrl")}</p>
                  <p>{t("openaiKeyHint")}</p>
                  <p>{t("openaiNoModels")}</p>
                </>
              )}
            </div>

            <div className="mt-5 flex justify-end">
              <Button size="sm" onClick={() => setHelpOpen(false)}>
                {t("gotIt")}
              </Button>
            </div>
          </div>
        </div>
      )}

      {clearOpen && (
        <div
          role="presentation"
          onClick={(event) => {
            if (event.target === event.currentTarget && !clearing) {
              setClearOpen(false);
            }
          }}
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 p-4 backdrop-blur-sm"
        >
          <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="clear-cache-title"
            className="w-full max-w-md rounded-xl border border-border bg-card p-5 shadow-xl"
          >
            <div className="flex items-start gap-3">
              <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-red-500/10 text-red-500">
                <Trash2 size={18} />
              </div>
              <div className="min-w-0 flex-1">
                <h3 id="clear-cache-title" className="text-sm font-semibold">
                  {t("clearCacheConfirmTitle")}
                </h3>
                <p className="mt-1 text-xs leading-relaxed text-muted-foreground">
                  {t("clearCacheConfirmBody")}
                </p>
              </div>
              <button
                type="button"
                aria-label={t("close")}
                disabled={clearing}
                onClick={() => setClearOpen(false)}
                className="rounded p-1 text-muted-foreground transition-colors hover:bg-secondary hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40 disabled:opacity-50"
              >
                <X size={16} />
              </button>
            </div>

            <div className="mt-5 flex justify-end gap-2">
              <Button
                variant="outline"
                size="sm"
                disabled={clearing}
                onClick={() => setClearOpen(false)}
              >
                {t("cancel")}
              </Button>
              <Button
                variant="danger"
                size="sm"
                disabled={clearing}
                onClick={() => void clearCache()}
              >
                {clearing ? (
                  <Loader2 size={12} className="animate-spin" />
                ) : (
                  <Trash2 size={12} />
                )}
                {t("clear")}
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
