import {
  AlertTriangle,
  Check,
  Code2,
  Copy,
  Cpu,
  FileText,
  Image as ImageIcon,
  Keyboard,
  Layers,
  ListChecks,
  Loader2,
  MessageSquareText,
  Minimize2,
  SlidersHorizontal,
  Sparkles,
  Wand2,
} from "lucide-react";
import type { ReactNode } from "react";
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
import { Textarea } from "../components/ui/textarea";
import {
  api,
  type BootstrapStatus,
  type Candidate,
  type EnhanceMode,
} from "../lib/api";
import { formatHotkey } from "../lib/hotkey";
import { cn } from "../lib/utils";

const MODES: {
  id: EnhanceMode;
  label: string;
  hint: string;
  icon: ReactNode;
}[] = [
  {
    id: "dev",
    label: "开发",
    hint: "系统开发 / 代码 / 架构",
    icon: <Code2 size={16} />,
  },
  {
    id: "image",
    label: "出图",
    hint: "电商主图 / 场景 / 海报",
    icon: <ImageIcon size={16} />,
  },
  {
    id: "general",
    label: "通用",
    hint: "通用结构化提示词",
    icon: <MessageSquareText size={16} />,
  },
];

function StatCard({
  title,
  value,
  label,
  icon,
  tone,
}: {
  title: string;
  value: string;
  label: string;
  icon: ReactNode;
  tone: "blue" | "violet" | "emerald" | "amber";
}) {
  const tones = {
    blue: "bg-blue-50 text-blue-600 dark:bg-blue-950/30 dark:text-blue-400",
    violet:
      "bg-violet-50 text-violet-600 dark:bg-violet-950/30 dark:text-violet-400",
    emerald:
      "bg-emerald-50 text-emerald-600 dark:bg-emerald-950/30 dark:text-emerald-400",
    amber:
      "bg-amber-50 text-amber-600 dark:bg-amber-950/30 dark:text-amber-400",
  };

  return (
    <div className="rounded-lg border border-border bg-card p-3 shadow-sm">
      <div className="flex items-start justify-between gap-2">
        <span className="text-xs font-medium text-muted-foreground">{title}</span>
        <span className={cn("rounded-md p-1.5", tones[tone])}>{icon}</span>
      </div>
      <div className="mt-2 truncate text-base font-bold" title={value}>
        {value}
      </div>
      <p className="mt-0.5 truncate text-[11px] text-muted-foreground" title={label}>
        {label}
      </p>
    </div>
  );
}

export function Picker({
  status,
  quick,
}: {
  status: BootstrapStatus;
  quick: { text: string; nonce: number } | null;
}) {
  const [draft, setDraft] = useState("");
  const [mode, setMode] = useState<EnhanceMode>(status.config.general.mode);
  const [candidates, setCandidates] = useState<Candidate[]>([]);
  const [selected, setSelected] = useState(0);
  const [busy, setBusy] = useState(false);
  const [elapsed, setElapsed] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const lastNonce = useRef(0);
  const cardsRef = useRef<HTMLDivElement | null>(null);

  const count = status.config.general.candidate_count;
  const activeMode = MODES.find((item) => item.id === mode) ?? MODES[0];

  const generate = async (text: string, nextMode = mode) => {
    if (!text.trim()) {
      toast.error("请先输入草稿");
      return;
    }
    if (busy) {
      toast.info("正在生成，请稍候");
      return;
    }
    setBusy(true);
    setElapsed(0);
    setError(null);
    setCandidates([]);
    setSelected(0);
    try {
      const list = await api.enhance(text, nextMode);
      setCandidates(list);
      setSelected(0);
      window.setTimeout(
        () => cardsRef.current?.focus({ preventScroll: true }),
        50,
      );
      if (list.length === 0) {
        toast.error("模型没有返回候选");
      } else if (list.length < count) {
        toast.warning(`模型只返回了 ${list.length}/${count} 个候选`);
      } else {
        toast.success(`已生成 ${list.length} 个候选`, {
          action: {
            label: "查看候选",
            onClick: () =>
              cardsRef.current?.scrollIntoView({
                behavior: "smooth",
                block: "nearest",
              }),
          },
        });
      }
    } catch (reason) {
      setError(String(reason));
      toast.error(String(reason));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    if (!busy) return;
    const started = Date.now();
    const timer = window.setInterval(() => {
      setElapsed(Math.max(1, Math.floor((Date.now() - started) / 1000)));
    }, 500);
    return () => window.clearInterval(timer);
  }, [busy]);

  useEffect(() => {
    if (!quick || quick.nonce === lastNonce.current) return;
    lastNonce.current = quick.nonce;
    if (busy) {
      toast.info("正在生成，请稍候再试");
      return;
    }
    setDraft(quick.text);
    setCandidates([]);
    if (quick.text.trim()) {
      toast.info("已从剪贴板读取草稿");
      void generate(quick.text);
    } else {
      toast.warning("剪贴板为空：请先复制草稿，或直接在下方输入");
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [quick]);

  const useCandidate = async (candidate: Candidate) => {
    try {
      await api.copyToClipboard(candidate.content);
      toast.success("已复制，回到输入框粘贴后发送");
      await api.hideMain();
    } catch (reason) {
      toast.error(String(reason));
    }
  };

  useEffect(() => {
    if (candidates.length === 0) return;
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "TEXTAREA" ||
          target.tagName === "INPUT" ||
          target.tagName === "SELECT" ||
          target.tagName === "BUTTON")
      ) {
        return;
      }

      if (/^[1-9]$/.test(event.key)) {
        const index = Number(event.key) - 1;
        if (candidates[index]) {
          event.preventDefault();
          void useCandidate(candidates[index]);
        }
        return;
      }
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setSelected((current) => Math.min(candidates.length - 1, current + 1));
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        setSelected((current) => Math.max(0, current - 1));
      } else if (event.key === "Enter") {
        event.preventDefault();
        void useCandidate(candidates[selected]);
      } else if (event.key === "Escape") {
        setCandidates([]);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [candidates, selected]);

  const hotkeyLabel = status.config.hotkey.enabled
    ? formatHotkey(status.config.hotkey.enhance)
    : "已禁用";

  return (
    <div className="mx-auto flex max-w-6xl flex-col gap-3 pb-4">
      {status.model.provider === "ollama" &&
        status.model.checked &&
        !status.model.reachable && (
          <div className="flex items-center gap-3 rounded-lg border border-amber-200 bg-amber-50 px-4 py-2.5 text-amber-700 dark:border-amber-900 dark:bg-amber-950/30 dark:text-amber-300">
            <AlertTriangle size={16} className="shrink-0 text-amber-500" />
            <span className="min-w-0 flex-1 truncate text-sm" title={status.model.error ?? ""}>
              无法连接 {status.model.endpoint}
              {status.model.error ? `：${status.model.error}` : ""}
            </span>
            <span className="shrink-0 text-[11px]">点击右上角状态重试</span>
          </div>
        )}

      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        <StatCard
          title="模型 Provider"
          value={status.model.model}
          label={
            status.model.provider === "ollama"
              ? status.model.checked
                ? status.model.reachable
                  ? status.model.model_present
                    ? "Ollama · 已连接"
                    : "Ollama · 模型未安装"
                  : "Ollama · 未连接"
                : "Ollama"
              : `${status.model.provider_label} · 外部`
          }
          icon={<Cpu size={15} />}
          tone="blue"
        />
        <StatCard
          title="候选数量"
          value={`${count} 个`}
          label="每次生成"
          icon={<Layers size={15} />}
          tone="violet"
        />
        <StatCard
          title="当前模式"
          value={activeMode.label}
          label={activeMode.hint}
          icon={<SlidersHorizontal size={15} />}
          tone="emerald"
        />
        <StatCard
          title="全局热键"
          value={hotkeyLabel}
          label={
            !status.config.hotkey.enabled
              ? "热键已关闭"
              : status.hotkey_active
                ? "已启用"
                : "未生效"
          }
          icon={<Keyboard size={15} />}
          tone="amber"
        />
      </div>

      <div className="flex flex-wrap items-center gap-1 border-b border-border pb-3">
        {MODES.map((item) => (
          <button
            key={item.id}
            type="button"
            title={item.hint}
            disabled={busy}
            onClick={() => {
              setMode(item.id);
              setCandidates([]);
            }}
            className={cn(
              "flex items-center gap-2 rounded-lg px-4 py-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-offset-1 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50",
              mode === item.id
                ? "bg-primary/10 text-primary"
                : "text-muted-foreground hover:bg-secondary hover:text-foreground",
            )}
          >
            {item.icon}
            {item.label}
          </button>
        ))}
        <Button
          className="ml-auto h-9 gap-1.5"
          onClick={() => void generate(draft)}
          disabled={busy}
        >
          {busy ? (
            <Loader2 size={14} className="animate-spin" />
          ) : (
            <Wand2 size={14} />
          )}
          {busy ? "生成中…" : `生成方案`}
        </Button>
      </div>

      <Card className="rounded-lg">
        <CardHeader className="flex flex-row items-start justify-between gap-3">
          <div className="min-w-0">
            <CardTitle className="flex items-center gap-2">
              <FileText size={16} className="text-primary" />
              输入草稿
            </CardTitle>
            <CardDescription>
              热键读取剪贴板，不会读取 Claude 输入框里未发送的文字。
            </CardDescription>
          </div>
          <Badge tone="primary" className="shrink-0">
            模型生成
          </Badge>
        </CardHeader>
        <CardContent className="px-5 pb-4 pt-2">
          <Textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            placeholder="输入口语化草稿，例如：帮我加一个登录接口，要有错误处理和测试"
            className="min-h-[110px]"
          />
          <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted-foreground">
            <span className="flex items-center gap-1.5">
              复制草稿后按
              <kbd className="rounded border border-border bg-secondary px-1.5 py-0.5 font-sans text-[10px] text-foreground">
                {hotkeyLabel}
              </kbd>
              自动读取
            </span>
            <span className="tabular-nums">{draft.length} 字符</span>
          </div>

          {busy && (
            <div
              role="status"
              aria-live="polite"
              className="mt-3 rounded-lg border border-primary/20 bg-primary/5 p-3"
            >
              <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                <span className="flex items-center gap-2 font-medium">
                  <Loader2 size={14} className="animate-spin text-primary" />
                  正在用 {status.model.model} 生成 {count} 个候选…
                </span>
                <span className="tabular-nums text-muted-foreground">{elapsed}s</span>
              </div>
              <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-primary/10">
                <div className="h-full w-1/3 animate-progress-slide rounded-full bg-primary" />
              </div>
              <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <p className="text-[11px] text-muted-foreground">
                  模型生成通常需要 20–30 秒；生成期间界面可以正常操作。
                </p>
                <Button
                  variant="outline"
                  size="sm"
                  title="隐藏窗口，生成完成后发送系统通知"
                  onClick={() => void api.hideMain()}
                >
                  <Minimize2 size={12} />
                  后台生成
                </Button>
              </div>
            </div>
          )}

          {error && (
            <div className="mt-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-600 dark:border-red-900 dark:bg-red-950/30 dark:text-red-400">
              {error}
            </div>
          )}
        </CardContent>
      </Card>

      <Card className="flex min-h-[220px] flex-col rounded-lg">
        <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
          <CardTitle className="flex items-center gap-2">
            <ListChecks size={16} className="text-primary" />
            候选方案
            {candidates.length > 0 && (
              <span className="text-xs font-normal text-muted-foreground">
                {candidates.length} 个
              </span>
            )}
          </CardTitle>
          {candidates.length > 0 && (
            <span className="text-[11px] text-muted-foreground">
              1-9 直接使用 · ↑↓ 选择 · Enter 使用 · Esc 清空
            </span>
          )}
        </CardHeader>
        <CardContent className="flex-1 px-5 pb-5 pt-2">
          <div ref={cardsRef} tabIndex={-1} className="h-full outline-none">
            {candidates.length === 0 ? (
              <div className="flex h-full min-h-[150px] flex-col items-center justify-center gap-2 text-sm text-muted-foreground">
                {busy ? (
                  <Loader2 size={22} className="animate-spin text-primary" />
                ) : (
                  <Sparkles size={22} className="text-primary" />
                )}
                <p>{busy ? "正在生成候选…" : "复制草稿后按热键，或在上方输入草稿。"}</p>
                <p className="text-[11px]">
                  {busy
                    ? "模型生成需要一些时间，请稍候。"
                    : "选择后只写入剪贴板，不会自动发送。"}
                </p>
              </div>
            ) : (
              <div className="grid gap-3">
                {candidates.map((candidate, index) => (
                  <div
                    key={`${index}-${candidate.label}`}
                    onClick={() => setSelected(index)}
                    className={cn(
                      "animate-fade-in cursor-pointer rounded-lg border bg-card p-3 transition-colors",
                      selected === index
                        ? "border-primary/50 ring-1 ring-primary/20"
                        : "border-border hover:border-primary/30",
                    )}
                  >
                    <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
                      <div className="flex min-w-0 items-center gap-2">
                        <span className="flex h-5 w-5 shrink-0 items-center justify-center rounded-md bg-primary/10 text-[11px] font-semibold text-primary">
                          {index + 1}
                        </span>
                        <span className="truncate text-sm font-semibold">
                          {candidate.label}
                        </span>
                      </div>
                      <div className="flex shrink-0 gap-1.5">
                        <Button
                          variant="outline"
                          size="sm"
                          onClick={(event) => {
                            event.stopPropagation();
                            void api.copyToClipboard(candidate.content).then(() => {
                              toast.success("已复制");
                            });
                          }}
                        >
                          <Copy size={12} />
                          复制
                        </Button>
                        <Button
                          size="sm"
                          variant={selected === index ? "default" : "outline"}
                          title="复制该方案并返回输入框"
                          onClick={(event) => {
                            event.stopPropagation();
                            void useCandidate(candidate);
                          }}
                        >
                          <Check size={12} />
                          使用
                        </Button>
                      </div>
                    </div>
                    <pre className="max-h-56 overflow-auto whitespace-pre-wrap rounded-md bg-secondary/60 p-2.5 font-mono text-[11px] leading-relaxed">
                      {candidate.content}
                    </pre>
                  </div>
                ))}
              </div>
            )}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
