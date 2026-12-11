import { Check, Copy, Loader2, RefreshCw, Sparkles, Wand2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Textarea } from "../components/ui/textarea";
import {
  api,
  type BootstrapStatus,
  type Candidate,
  type EnhanceMode,
} from "../lib/api";

const MODES: { id: EnhanceMode; label: string; hint: string }[] = [
  { id: "dev", label: "开发", hint: "系统开发 / 代码 / 架构" },
  { id: "image", label: "出图", hint: "电商主图 / 场景 / 海报" },
  { id: "general", label: "通用", hint: "通用结构化提示词" },
];

export function Picker({
  status,
  quick,
  onStatusRefresh,
}: {
  status: BootstrapStatus;
  quick: { text: string; nonce: number } | null;
  onStatusRefresh: () => void;
}) {
  const [draft, setDraft] = useState("");
  const [mode, setMode] = useState<EnhanceMode>(status.config.general.mode);
  const [candidates, setCandidates] = useState<Candidate[]>([]);
  const [selected, setSelected] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const lastNonce = useRef(0);
  const cardsRef = useRef<HTMLDivElement | null>(null);

  const generate = async (text: string, nextMode = mode) => {
    if (!text.trim()) {
      toast.error("请先输入草稿");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const list = await api.enhance(text, nextMode);
      setCandidates(list);
      setSelected(0);
      window.setTimeout(() => cardsRef.current?.focus(), 50);
      if (list.length === 0) {
        toast.error("模型没有返回候选");
      } else if (list.length < status.config.general.candidate_count) {
        toast.warning(
          `模型只返回了 ${list.length}/${status.config.general.candidate_count} 个候选`,
        );
      }
    } catch (reason) {
      setError(String(reason));
      toast.error(String(reason));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    if (!quick || quick.nonce === lastNonce.current) return;
    lastNonce.current = quick.nonce;
    setDraft(quick.text);
    setCandidates([]);
    if (quick.text.trim()) {
      void generate(quick.text);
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

  const count = status.config.general.candidate_count;

  return (
    <div className="mx-auto flex h-full max-w-3xl flex-col gap-3">
      <div className="flex flex-wrap items-center gap-1.5 rounded-xl border border-border bg-card p-1.5">
        {MODES.map((item) => (
          <button
            key={item.id}
            type="button"
            title={item.hint}
            onClick={() => {
              setMode(item.id);
              setCandidates([]);
            }}
            className={`rounded-lg px-3 py-1.5 text-xs font-medium transition-colors ${
              mode === item.id
                ? "bg-primary text-primary-foreground"
                : "text-muted-foreground hover:bg-accent hover:text-foreground"
            }`}
          >
            {item.label}
          </button>
        ))}
        <div className="ml-auto pr-2 text-[11px] text-muted-foreground">
          {status.ollama.reachable
            ? `${status.ollama.model} · ${count} 个候选`
            : "Ollama 未连接"}
        </div>
      </div>

      {!status.ollama.reachable && (
        <div className="flex items-center justify-between gap-3 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-700 dark:border-amber-900 dark:bg-amber-950/30 dark:text-amber-300">
          <span>
            无法连接 {status.ollama.endpoint}
            {status.ollama.error ? `：${status.ollama.error}` : ""}
          </span>
          <Button variant="outline" size="sm" onClick={onStatusRefresh}>
            <RefreshCw size={12} />
            重新检测
          </Button>
        </div>
      )}

      <div className="grid gap-2 rounded-xl border border-border bg-card p-3">
        <Textarea
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          placeholder="输入口语化草稿，例如：帮我加一个登录接口，要有错误处理和测试"
          className="min-h-[110px]"
          autoFocus
        />
        <div className="flex items-center justify-between">
          <span className="text-[11px] text-muted-foreground">
            在任意 App 复制草稿后按全局热键，也会自动生成候选。
          </span>
          <Button onClick={() => void generate(draft)} disabled={busy}>
            {busy ? (
              <Loader2 size={14} className="animate-spin" />
            ) : (
              <Wand2 size={14} />
            )}
            {busy ? "生成中…" : `生成 ${count} 个方案`}
          </Button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-600 dark:border-red-900 dark:bg-red-950/30 dark:text-red-400">
          {error}
        </div>
      )}

      <div
        ref={cardsRef}
        tabIndex={-1}
        className="flex-1 overflow-auto outline-none"
      >
        {candidates.length === 0 ? (
          <div className="flex h-full min-h-[180px] flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-border text-sm text-muted-foreground">
            <Sparkles size={22} className="text-primary" />
            <p>输入草稿后生成；或复制草稿后按全局热键。</p>
            <p className="text-[11px]">选择后只写入剪贴板，不会自动发送。</p>
          </div>
        ) : (
          <div className="grid gap-2">
            {candidates.map((candidate, index) => (
              <div
                key={`${index}-${candidate.label}`}
                onClick={() => setSelected(index)}
                className={`animate-fade-in cursor-pointer rounded-xl border bg-card p-3 transition-colors ${
                  selected === index
                    ? "border-primary/50 ring-1 ring-primary/20"
                    : "border-border hover:border-primary/30"
                }`}
              >
                <div className="mb-1.5 flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1.5">
                    <Badge tone="primary">{index + 1}</Badge>
                    <span className="text-xs font-semibold">{candidate.label}</span>
                  </div>
                  <div className="flex gap-1.5">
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
                <pre className="max-h-44 overflow-auto whitespace-pre-wrap rounded-md bg-secondary p-2.5 font-mono text-[11px] leading-relaxed">
                  {candidate.content}
                </pre>
              </div>
            ))}
          </div>
        )}
      </div>

      {candidates.length > 0 && (
        <p className="pb-1 text-center text-[11px] text-muted-foreground">
          1-9 直接使用 · ↑↓ 选择 · Enter 使用 · Esc 清空
        </p>
      )}
    </div>
  );
}
