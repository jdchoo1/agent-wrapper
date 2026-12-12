import {
  AlertTriangle,
  Check,
  Code2,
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
  Square,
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
  type AutoTriggerInfo,
  type BootstrapStatus,
  type Candidate,
  type EnhanceMode,
  type QuickEnhancePayload,
  type QuickSession,
} from "../lib/api";
import { formatHotkey } from "../lib/hotkey";
import { useI18n } from "../lib/i18n";
import { cn } from "../lib/utils";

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
  quick: (QuickEnhancePayload & { nonce: number }) | null;
}) {
  const { t } = useI18n();
  const [draft, setDraft] = useState("");
  const [mode, setMode] = useState<EnhanceMode>(status.config.general.mode);
  const [candidates, setCandidates] = useState<Candidate[]>([]);
  const [selected, setSelected] = useState(0);
  const [busy, setBusy] = useState(false);
  const [elapsed, setElapsed] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [contextInfo, setContextInfo] = useState<{
    text: string | null;
  } | null>(null);
  const [contextOpen, setContextOpen] = useState(true);
  const [activeSession, setActiveSession] = useState<QuickSession | null>(null);
  const lastNonce = useRef(0);
  const cardsRef = useRef<HTMLDivElement | null>(null);
  const nextRequestId = useRef(0);
  const activeRequest = useRef<number | null>(null);
  const generatedAutoRef = useRef<AutoTriggerInfo | null>(null);
  const generatedDraftRef = useRef("");
  const draftRef = useRef(draft);
  draftRef.current = draft;
  const lastInjectedRef = useRef<string | null>(null);

  const modes: { id: EnhanceMode; label: string; hint: string; icon: ReactNode }[] = [
    {
      id: "dev",
      label: t("modeDev"),
      hint: t("modeDevHint"),
      icon: <Code2 size={16} />,
    },
    {
      id: "image",
      label: t("modeImage"),
      hint: t("modeImageHint"),
      icon: <ImageIcon size={16} />,
    },
    {
      id: "general",
      label: t("modeGeneral"),
      hint: t("modeGeneralHint"),
      icon: <MessageSquareText size={16} />,
    },
  ];

  const count = status.config.general.candidate_count;
  const activeMode = modes.find((item) => item.id === mode) ?? modes[0];

  const generate = async (
    text: string,
    nextMode = mode,
    sessionId = activeSession?.id ?? null,
    auto: AutoTriggerInfo | null = null,
  ) => {
    if (!text.trim()) {
      toast.error(t("emptyDraft"));
      return;
    }
    if (busy) {
      toast.info(t("generatingPleaseWait"));
      return;
    }
    const requestId = ++nextRequestId.current;
    activeRequest.current = requestId;
    generatedAutoRef.current = auto;
    generatedDraftRef.current = text;
    setBusy(true);
    setElapsed(0);
    setError(null);
    setContextInfo(null);
    setCandidates([]);
    setSelected(0);
    try {
      const result = await api.enhance(text, nextMode, sessionId, requestId);
      if (activeRequest.current !== requestId) return;
      const list = result.candidates;
      setContextInfo({ text: result.context });
      setContextOpen(true);
      if (auto && sessionId) {
        try {
          const current = await api.sessionDraft(sessionId);
          if (!current.available || current.draft !== text) {
            toast.warning(t("autoDraftChanged"));
            return;
          }
        } catch (reason) {
          toast.error(String(reason));
          return;
        }
      }
      setCandidates(list);
      setSelected(0);
      window.setTimeout(
        () => cardsRef.current?.focus({ preventScroll: true }),
        50,
      );
      if (list.length === 0) {
        toast.error(t("noCandidates"));
      } else if (list.length < count) {
        toast.warning(
          t("partialCandidates", { returned: list.length, expected: count }),
        );
      } else {
        toast.success(t("generatedCandidates", { count: list.length }), {
          action: {
            label: t("viewCandidates"),
            onClick: () =>
              cardsRef.current?.scrollIntoView({
                behavior: "smooth",
                block: "nearest",
              }),
          },
        });
      }
    } catch (reason) {
      if (activeRequest.current !== requestId) return;
      setError(String(reason));
      toast.error(String(reason));
    } finally {
      if (activeRequest.current === requestId) {
        activeRequest.current = null;
        setBusy(false);
      }
    }
  };

  const stopGeneration = () => {
    const requestId = activeRequest.current;
    if (requestId === null) return;
    activeRequest.current = null;
    void api.cancelEnhance(requestId).catch(() => undefined);
    setBusy(false);
    setElapsed(0);
    setCandidates([]);
    setSelected(0);
    setError(null);
    toast.info(t("stopped"));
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

    // Never auto-enhance the candidate we just injected; it is already the
    // enhanced result. A manual hotkey (auto == null) may still re-enhance it.
    if (
      quick.auto &&
      quick.source === "terminal" &&
      quick.text === lastInjectedRef.current
    ) {
      return;
    }

    if (busy) {
      toast.info(t("quickBusy"));
      return;
    }
    setActiveSession(quick.session ?? null);
    setDraft(quick.text);
    setCandidates([]);
    if (quick.text.trim()) {
      if (quick.session) {
        toast.info(
          t("readFromTerminal", {
            agent: quick.session.agent,
            project: quick.session.project,
          }),
        );
      } else {
        toast.info(t("readFromClipboard"));
      }
      void generate(
        quick.text,
        mode,
        quick.session?.id ?? null,
        quick.auto ?? null,
      );
    } else {
      toast.warning(t("noDraft"));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [quick]);

  useEffect(() => {
    if (!activeSession) return;
    const sessionId = activeSession.id;
    let cancelled = false;
    let syncing = false;

    const sync = async () => {
      if (syncing) return;
      syncing = true;
      try {
        const current = await api.sessionDraft(sessionId);
        if (cancelled || !current.available || current.draft === draftRef.current) {
          return;
        }
        // Do not overwrite active editing in the app; the terminal is the
        // source of truth whenever the user is not typing in this textarea.
        const active = document.activeElement;
        if (active instanceof HTMLElement && active.tagName === "TEXTAREA") {
          return;
        }
        setDraft(current.draft);
        if (current.draft !== generatedDraftRef.current) {
          const requestId = activeRequest.current;
          if (requestId !== null) {
            activeRequest.current = null;
            void api.cancelEnhance(requestId).catch(() => undefined);
            setBusy(false);
            setElapsed(0);
          }
          setCandidates([]);
          setSelected(0);
          setContextInfo(null);
          generatedAutoRef.current = null;
          generatedDraftRef.current = "";
          toast.info(t("terminalDraftChanged"));
        }
      } catch {
        // A closing session is expected to fail transiently.
      } finally {
        syncing = false;
      }
    };

    const timer = window.setInterval(() => void sync(), 1000);
    void sync();
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeSession, t]);

  const useCandidate = async (candidate: Candidate) => {
    if (activeSession) {
      const expectedDraft = generatedDraftRef.current || null;
      try {
        await api.injectCandidate(
          activeSession.id,
          candidate.content,
          expectedDraft,
        );
        lastInjectedRef.current = candidate.content;
        toast.success(t("injected", { agent: activeSession.agent }));
        await api.hideMain();
      } catch (reason) {
        await api.copyToClipboard(candidate.content).catch(() => undefined);
        toast.error(t("injectFailed", { error: String(reason) }));
      }
      return;
    }

    try {
      await api.copyToClipboard(candidate.content);
      toast.success(t("copiedToPaste"));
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
  }, [candidates, selected, t]);

  const hotkeyLabel = status.config.hotkey.enabled
    ? formatHotkey(status.config.hotkey.enhance)
    : t("hotkeyDisabled");

  return (
    <div className="mx-auto flex max-w-6xl flex-col gap-3 pb-4">
      {status.model.provider === "ollama" &&
        status.model.checked &&
        !status.model.reachable && (
          <div className="flex items-center gap-3 rounded-lg border border-amber-200 bg-amber-50 px-4 py-2.5 text-amber-700 dark:border-amber-900 dark:bg-amber-950/30 dark:text-amber-300">
            <AlertTriangle size={16} className="shrink-0 text-amber-500" />
            <span className="min-w-0 flex-1 truncate text-sm" title={status.model.error ?? ""}>
              {t("connectFailed", { endpoint: status.model.endpoint })}
              {status.model.error ? `: ${status.model.error}` : ""}
            </span>
            <span className="shrink-0 text-[11px]">{t("retryStatus")}</span>
          </div>
        )}

      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        <StatCard
          title={t("modelProvider")}
          value={status.model.model}
          label={
            status.model.provider === "ollama"
              ? status.model.checked
                ? status.model.reachable
                  ? status.model.model_present
                    ? t("ollamaConnectedLabel")
                    : t("ollamaModelMissingLabel")
                  : t("ollamaDisconnectedLabel")
                : t("ollamaLabel")
              : t("externalProviderLabel", {
                  provider: status.model.provider_label,
                })
          }
          icon={<Cpu size={15} />}
          tone="blue"
        />
        <StatCard
          title={t("candidateCount")}
          value={t("candidateCountValue", { count })}
          label={t("perGeneration")}
          icon={<Layers size={15} />}
          tone="violet"
        />
        <StatCard
          title={t("currentMode")}
          value={activeMode.label}
          label={activeMode.hint}
          icon={<SlidersHorizontal size={15} />}
          tone="emerald"
        />
        <StatCard
          title={t("globalHotkey")}
          value={hotkeyLabel}
          label={
            !status.config.hotkey.enabled
              ? t("hotkeyOff")
              : status.hotkey_active
                ? t("hotkeyOn")
                : t("hotkeyInactive")
          }
          icon={<Keyboard size={15} />}
          tone="amber"
        />
      </div>

      <div className="flex flex-wrap items-center gap-1 border-b border-border pb-3">
        {modes.map((item) => (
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
          disabled={busy}
          title={busy ? t("generatingButton") : undefined}
          onClick={() => void generate(draft)}
        >
          {busy ? (
            <Loader2 size={14} className="animate-spin" />
          ) : (
            <Wand2 size={14} />
          )}
          {busy ? t("generatingButton") : t("generateCandidates")}
        </Button>
      </div>

      <Card className="rounded-lg">
        <CardHeader className="flex flex-row items-start justify-between gap-3">
          <div className="min-w-0">
            <CardTitle className="flex items-center gap-2">
              <FileText size={16} className="text-primary" />
              {t("draftTitle")}
            </CardTitle>
            {activeSession && (
              <CardDescription>
                {t("draftDescTerminal", {
                  agent: activeSession.agent,
                  project: activeSession.project,
                })}
              </CardDescription>
            )}
          </div>
          <Badge
            tone={activeSession ? "success" : "primary"}
            className="shrink-0"
          >
            {activeSession
              ? t("terminalBadge", { agent: activeSession.agent })
              : t("modelBadge")}
          </Badge>
        </CardHeader>
        <CardContent className="px-5 pb-4 pt-2">
          <Textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            readOnly={Boolean(activeSession)}
            placeholder={t("draftPlaceholder")}
            className={
              activeSession ? "min-h-[110px] bg-secondary/40" : "min-h-[110px]"
            }
          />
          <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted-foreground">
            <span className="flex items-center gap-1.5">
              {t("pressHotkeyBefore")}
              <kbd className="rounded border border-border bg-secondary px-1.5 py-0.5 font-sans text-[10px] text-foreground">
                {hotkeyLabel}
              </kbd>
              {t("pressHotkeyAfter")}
            </span>
            <span className="tabular-nums">
              {t("charCount", { count: draft.length })}
            </span>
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
                  {t("generatingWith", {
                    model: status.model.model,
                    count,
                  })}
                </span>
                <span className="tabular-nums text-muted-foreground">{elapsed}s</span>
              </div>
              <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-primary/10">
                <div className="h-full w-1/3 animate-progress-slide rounded-full bg-primary" />
              </div>
              <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <p className="text-[11px] text-muted-foreground">
                  {t("generationHint")}
                </p>
                <div className="flex items-center gap-1.5">
                  <Button
                    variant="danger"
                    size="sm"
                    title={t("stopNowTitle")}
                    onClick={stopGeneration}
                  >
                    <Square size={12} />
                    {t("stop")}
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    title={t("backgroundHint")}
                    onClick={() => void api.hideMain()}
                  >
                    <Minimize2 size={12} />
                    {t("runInBackground")}
                  </Button>
                </div>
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

      {contextInfo && (
        <Card className="rounded-lg">
          <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
            <div>
              <CardTitle className="flex items-center gap-2">
                <FileText size={16} className="text-primary" />
                {t("contextTitle")}
              </CardTitle>
              <CardDescription>{t("contextDesc")}</CardDescription>
            </div>
            <div className="flex items-center gap-2">
              <Badge tone={contextInfo.text ? "success" : "neutral"}>
                {contextInfo.text
                  ? t("contextUsed")
                  : status.config.general.include_agent_context
                    ? t("contextNone")
                    : t("contextDisabled")}
              </Badge>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setContextOpen((open) => !open)}
              >
                {contextOpen ? t("contextHide") : t("contextShow")}
              </Button>
            </div>
          </CardHeader>
          {contextOpen && (
            <CardContent className="px-5 pb-4 pt-2">
              <pre className="max-h-56 overflow-auto whitespace-pre-wrap rounded-md bg-secondary/60 p-2.5 font-mono text-[11px] leading-relaxed">
                {contextInfo.text ??
                  (status.config.general.include_agent_context
                    ? t("contextNoneDetail")
                    : t("contextDisabledDetail"))}
              </pre>
            </CardContent>
          )}
        </Card>
      )}

      <Card className="flex min-h-[220px] flex-col rounded-lg">
        <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
          <CardTitle className="flex items-center gap-2">
            <ListChecks size={16} className="text-primary" />
            {t("candidatesTitle")}
            {candidates.length > 0 && (
              <span className="text-xs font-normal text-muted-foreground">
                {t("candidatesCount", { count: candidates.length })}
              </span>
            )}
          </CardTitle>
          {candidates.length > 0 && (
            <span className="text-[11px] text-muted-foreground">
              {t("candidateKeys")}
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
                <p>{busy ? t("generatingCandidates") : t("emptyHint")}</p>
                <p className="text-[11px]">
                  {busy
                    ? t("waitHint")
                    : activeSession
                      ? t("selectTerminalHint")
                      : t("selectClipboardHint")}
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
                      <Button
                        size="sm"
                        variant={selected === index ? "default" : "outline"}
                        title={
                          activeSession
                            ? t("useTerminalTitle")
                            : t("useClipboardTitle")
                        }
                        onClick={(event) => {
                          event.stopPropagation();
                          void useCandidate(candidate);
                        }}
                      >
                        <Check size={12} />
                        {t("use")}
                      </Button>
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
