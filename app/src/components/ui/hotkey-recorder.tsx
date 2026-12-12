import { Keyboard } from "lucide-react";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { toast } from "sonner";
import { api } from "../../lib/api";
import { formatHotkey, isMac } from "../../lib/hotkey";
import { useI18n } from "../../lib/i18n";
import { cn } from "../../lib/utils";

const MODIFIER_KEYS = new Set([
  "Meta",
  "Control",
  "Alt",
  "Shift",
  "CapsLock",
  "OS",
]);

const NAMED_KEYS: Record<string, string> = {
  Space: "Space",
  Enter: "Enter",
  NumpadEnter: "NumpadEnter",
  Tab: "Tab",
  Backspace: "Backspace",
  Delete: "Delete",
  ArrowUp: "ArrowUp",
  ArrowDown: "ArrowDown",
  ArrowLeft: "ArrowLeft",
  ArrowRight: "ArrowRight",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Insert: "Insert",
  Minus: "Minus",
  Equal: "Equal",
  BracketLeft: "BracketLeft",
  BracketRight: "BracketRight",
  Backslash: "Backslash",
  Semicolon: "Semicolon",
  Quote: "Quote",
  Comma: "Comma",
  Period: "Period",
  Slash: "Slash",
  Backquote: "Backquote",
};

function keyFromEvent(event: KeyboardEvent): string | null {
  if (/^Key[A-Z]$/.test(event.code)) return event.code.slice(3);
  if (/^Digit[0-9]$/.test(event.code)) return event.code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(event.code)) return event.code;
  if (/^Numpad[0-9]$/.test(event.code)) return event.code;
  return NAMED_KEYS[event.code] ?? null;
}

export function HotkeyRecorder({
  value,
  onChange,
  onRecordingChange,
  action,
}: {
  value: string;
  onChange: (value: string) => void;
  onRecordingChange?: (recording: boolean) => void;
  action?: ReactNode;
}) {
  const { t } = useI18n();
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState<string | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  const activeRef = useRef(false);
  const mountedRef = useRef(true);
  const onRecordingChangeRef = useRef(onRecordingChange);
  onRecordingChangeRef.current = onRecordingChange;

  const stop = useCallback((message?: string) => {
    if (!activeRef.current) return;
    activeRef.current = false;
    setRecording(false);
    onRecordingChangeRef.current?.(false);
    setHint(message ?? null);
    buttonRef.current?.blur();
    void api
      .setHotkeyCapture(false)
      .catch((reason) => toast.error(String(reason)));
  }, [t]);

  const start = async () => {
    if (recording) {
      stop();
      return;
    }
    try {
      await api.setHotkeyCapture(true);
      if (!mountedRef.current) {
        void api.setHotkeyCapture(false).catch(() => undefined);
        return;
      }
      activeRef.current = true;
      setRecording(true);
      onRecordingChangeRef.current?.(true);
      setHint(t("hotkeyPressNew"));
      buttonRef.current?.focus();
    } catch (error) {
      toast.error(String(error));
    }
  };

  useEffect(() => {
    if (!recording) return;
    const onKeyDown = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();

      if (event.key === "Escape") {
        stop();
        return;
      }

      const key = keyFromEvent(event);
      if (!key) {
        setHint(
          MODIFIER_KEYS.has(event.key)
            ? t("hotkeyKeepPressing")
            : t("hotkeyUnsupported"),
        );
        return;
      }
      if (!event.metaKey && !event.ctrlKey && !event.altKey) {
        setHint(t("hotkeyNeedModifier"));
        return;
      }

      const parts: string[] = [];
      if (event.metaKey) parts.push(isMac ? "Command" : "Super");
      if (event.ctrlKey) parts.push("Control");
      if (event.altKey) parts.push("Alt");
      if (event.shiftKey) parts.push("Shift");
      parts.push(key);
      onChange(parts.join("+"));
      stop(t("hotkeyRecorded"));
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [recording, onChange, stop, t]);

  useEffect(() => {
    if (!recording) return;
    const onBlur = () => stop(t("hotkeyCancelled"));
    window.addEventListener("blur", onBlur);
    return () => window.removeEventListener("blur", onBlur);
  }, [recording, stop, t]);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (activeRef.current) {
        activeRef.current = false;
        onRecordingChangeRef.current?.(false);
        void api.setHotkeyCapture(false).catch(() => undefined);
      }
    };
  }, []);

  return (
    <div className="grid gap-1.5 text-xs text-muted-foreground">
      <div className="flex items-center justify-between gap-3">
        <span>{t("hotkeyTitle")}</span>
        {action}
      </div>
      <button
        ref={buttonRef}
        type="button"
        aria-label={t("hotkeyRecordAria")}
        onClick={() => void start()}
        className={cn(
          "flex h-9 items-center justify-between rounded-md border px-3 text-sm outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-offset-1 focus-visible:ring-offset-card",
          recording
            ? "border-primary bg-primary/5 text-foreground ring-1 ring-primary/20"
            : "border-input bg-card text-foreground hover:border-primary/40",
        )}
      >
        <span className={recording ? "animate-pulse" : ""}>
          {recording ? t("hotkeyRecording") : formatHotkey(value)}
        </span>
        <Keyboard
          size={14}
          className={recording ? "text-primary" : "text-muted-foreground"}
        />
      </button>
      <span className="text-[11px]">
        {hint ?? t("hotkeyHint")}
      </span>
    </div>
  );
}
