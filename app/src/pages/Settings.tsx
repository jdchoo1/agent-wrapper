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
          aria-label={open ? "收起模型列表" : "展开模型列表"}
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
}: {
  status: BootstrapStatus;
  onRefresh: () => void;
}) {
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
        .catch((error) => toast.error(`自动保存失败：${error}`));
    },
    [],
  );

  useEffect(() => {
    if (!helpOpen) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setHelpOpen(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [helpOpen]);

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

  const fetchModels = async () => {
    setFetching(true);
    setFetchReport(null);
    try {
      const report = await api.fetchModels(config.model);
      setFetchReport(report);
      if (report.reachable) {
        setDiscoveredModels(report.models);
        setModelMenuOpen(report.models.length > 0);
        toast.success(`已获取 ${report.models.length} 个模型`);
      } else {
        setDiscoveredModels([]);
        setModelMenuOpen(false);
        toast.error(report.error ?? "获取模型列表失败");
      }
    } catch (error) {
      toast.error(String(error));
    } finally {
      setFetching(false);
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
        ? "已连接"
        : "未连接"
      : "未测试"
    : report?.checked
      ? report.reachable
        ? "已连接"
        : "连接失败"
      : "外部 Provider";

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
              模型配置
              <button
                type="button"
                title="模型配置说明"
                aria-label="模型配置说明"
                onClick={() => setHelpOpen(true)}
                className="rounded p-0.5 text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
              >
                <CircleHelp size={14} />
              </button>
            </CardTitle>
            <CardDescription>兼容 Ollama 与 OpenAI-compatible API。</CardDescription>
          </div>
          <div className="flex shrink-0 flex-col items-end gap-2">
            <Badge tone={statusTone}>{statusLabel}</Badge>
            <Button
              variant="outline"
              size="sm"
              onClick={() => void fetchModels()}
              disabled={fetching}
              title={
                isOllama
                  ? "读取 /api/tags 获取本机模型列表"
                  : "读取 /models 获取外部 Provider 模型列表"
              }
            >
              {fetching ? (
                <Loader2 size={13} className="animate-spin" />
              ) : (
                <List size={13} />
              )}
              获取模型列表
            </Button>
          </div>
        </CardHeader>
        <CardContent className="grid gap-3 px-5 pb-4 pt-2">
          <div className="flex items-center gap-1.5 text-xs">
            <Badge tone={modelTone}>模型 {config.model.model || "未填写"}</Badge>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              Provider
              <select
                value={provider}
                onChange={(event) =>
                  changeProvider(event.target.value as ModelConfig["provider"])
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-ring/20"
              >
                <option value="ollama">Ollama（本地 / 自托管）</option>
                <option value="openai">OpenAI Compatible（外部 Provider）</option>
              </select>
            </label>
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              模型
              <ModelCombobox
                value={config.model.model}
                options={discoveredModels}
                open={modelMenuOpen}
                onOpenChange={setModelMenuOpen}
                onChange={setModel}
                placeholder={
                  isOllama ? "例如 qwen3.5:9b" : "例如 gpt-4o-mini / deepseek-chat"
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
                  aria-label={showKey ? "隐藏 API Key" : "显示 API Key"}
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
            增强设置
          </CardTitle>
          <CardDescription>候选数量、热键、上下文与启动行为。</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-3 px-5 pb-4 pt-2">
          <div className="grid gap-3 md:grid-cols-2">
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              <span className="flex h-5 items-center">候选数量 (1-9)</span>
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
              <span className="flex h-5 items-center">默认模式</span>
              <select
                value={config.general.mode}
                onChange={(event) =>
                  patchGeneral({ mode: event.target.value as Config["general"]["mode"] })
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-ring/20"
              >
                <option value="dev">开发</option>
                <option value="image">出图</option>
                <option value="general">通用</option>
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
                  <span>启用</span>
                  <Switch
                    checked={config.hotkey.enabled}
                    onChange={(checked) => patchHotkey({ enabled: checked })}
                    label="启用全局热键"
                  />
                </div>
              }
            />
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">读取 Agent 上下文</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  附带最近对话和仓库状态；外部 Provider 请按需关闭。
                </p>
              </div>
              <Switch
                checked={config.general.include_agent_context}
                onChange={(checked) =>
                  patchGeneral({ include_agent_context: checked })
                }
                label="读取 Agent 上下文"
              />
            </div>

            <div className="flex h-full items-start justify-between gap-3 rounded-lg border border-border px-3 py-2.5">
              <div>
                <p className="text-xs font-medium">开机自启</p>
                <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
                  登录后隐藏启动，热键随时可用。
                </p>
              </div>
              <Switch
                checked={config.general.auto_start}
                onChange={(checked) => patchGeneral({ auto_start: checked })}
                label="开机自启"
              />
            </div>
          </div>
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
            正在自动保存…
          </>
        )}
        {saveState === "saved" && (
          <>
            <Check size={11} className="text-emerald-600" />
            已自动保存
          </>
        )}
        {saveState === "invalid" && (
          <span className="text-amber-600">配置不完整，完成后自动保存</span>
        )}
        {saveState === "error" && (
          <span className="text-red-500">自动保存失败，修改后重试</span>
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
                  模型配置说明
                </h3>
                <p className="mt-1 text-xs text-muted-foreground">
                  当前 Provider：{isOllama ? "Ollama" : "OpenAI Compatible"}
                </p>
              </div>
              <button
                type="button"
                aria-label="关闭"
                onClick={() => setHelpOpen(false)}
                className="rounded p-1 text-muted-foreground transition-colors hover:bg-secondary hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
              >
                <X size={16} />
              </button>
            </div>

            <div className="mt-4 grid gap-2 text-xs leading-relaxed text-muted-foreground">
              {isOllama ? (
                <>
                  <p>本地 Ollama 不需要 API Key。</p>
                  <p>
                    模型不存在时执行：
                    <code className="ml-1 rounded bg-secondary px-1">
                      ollama pull {config.model.model || "模型名"}
                    </code>
                  </p>
                  <p>点击「获取模型列表」可读取本机模型并直接选择。</p>
                </>
              ) : (
                <>
                  <p>
                    Base URL 通常以{" "}
                    <code className="rounded bg-secondary px-1">/v1</code> 结尾。
                  </p>
                  <p>
                    API Key 只保存在本地 config.toml（Unix 权限 0600），不会写入日志。
                  </p>
                  <p>如果 Provider 不提供 /models，可以直接手动输入模型名。</p>
                </>
              )}
            </div>

            <div className="mt-5 flex justify-end">
              <Button size="sm" onClick={() => setHelpOpen(false)}>
                知道了
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
