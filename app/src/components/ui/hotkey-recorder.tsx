import { Keyboard } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { api } from "../../lib/api";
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

const isMac =
  typeof navigator !== "undefined" &&
  /Mac|iPhone|iPad/.test(`${navigator.platform} ${navigator.userAgent}`);

const MODIFIER_LABELS: Record<string, string> = isMac
  ? {
      CmdOrCtrl: "⌘",
      Command: "⌘",
      Cmd: "⌘",
      Super: "⌘",
      Control: "⌃",
      Ctrl: "⌃",
      Alt: "⌥",
      Option: "⌥",
      Shift: "⇧",
    }
  : {
      CmdOrCtrl: "Ctrl",
      Command: "Win",
      Cmd: "Win",
      Super: "Win",
      Control: "Ctrl",
      Ctrl: "Ctrl",
      Alt: "Alt",
      Option: "Alt",
      Shift: "Shift",
    };

function displayAccelerator(value: string): string {
  return value
    .split("+")
    .map((part) => {
      if (MODIFIER_LABELS[part]) return MODIFIER_LABELS[part];
      if (part === "ArrowUp") return "↑";
      if (part === "ArrowDown") return "↓";
      if (part === "ArrowLeft") return "←";
      if (part === "ArrowRight") return "→";
      return part;
    })
    .join(isMac ? " " : " + ");
}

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
}: {
  value: string;
  onChange: (value: string) => void;
}) {
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState<string | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  const activeRef = useRef(false);
  const mountedRef = useRef(true);

  const stop = useCallback((message?: string) => {
    if (!activeRef.current) return;
    activeRef.current = false;
    setRecording(false);
    setHint(message ?? null);
    buttonRef.current?.blur();
    void api
      .setHotkeyCapture(false)
      .catch((reason) => toast.error(String(reason)));
  }, []);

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
      setHint("请按下新的组合键，Esc 取消");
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
            ? "继续按下一个普通键…"
            : "该按键不支持，请换一个组合",
        );
        return;
      }
      if (!event.metaKey && !event.ctrlKey && !event.altKey) {
        setHint("请至少按住 ⌘/Ctrl 或 Alt，可再加 Shift");
        return;
      }

      const parts: string[] = [];
      if (event.metaKey) parts.push(isMac ? "Command" : "Super");
      if (event.ctrlKey) parts.push("Control");
      if (event.altKey) parts.push("Alt");
      if (event.shiftKey) parts.push("Shift");
      parts.push(key);
      onChange(parts.join("+"));
      stop("已记录，点击「保存并立即应用」生效");
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [recording, onChange, stop]);

  useEffect(() => {
    if (!recording) return;
    const onBlur = () => stop("已取消录制");
    window.addEventListener("blur", onBlur);
    return () => window.removeEventListener("blur", onBlur);
  }, [recording, stop]);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (activeRef.current) {
        activeRef.current = false;
        void api.setHotkeyCapture(false).catch(() => undefined);
      }
    };
  }, []);

  return (
    <div className="grid gap-1.5 text-xs text-muted-foreground">
      <span>全局热键</span>
      <button
        ref={buttonRef}
        type="button"
        aria-label="录制全局热键"
        onClick={() => void start()}
        className={cn(
          "flex h-9 items-center justify-between rounded-md border px-3 text-sm outline-none transition-colors",
          recording
            ? "border-primary bg-primary/5 text-foreground ring-1 ring-primary/20"
            : "border-input bg-card text-foreground hover:border-primary/40",
        )}
      >
        <span className={recording ? "animate-pulse" : ""}>
          {recording ? "请按下组合键…" : displayAccelerator(value)}
        </span>
        <Keyboard
          size={14}
          className={recording ? "text-primary" : "text-muted-foreground"}
        />
      </button>
      <span className="text-[11px]">
        {hint ?? "点击后直接按下组合键，Esc 取消；保存后生效。"}
      </span>
    </div>
  );
}
