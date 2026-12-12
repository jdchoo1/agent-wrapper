export const isMac =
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

export function formatHotkey(value: string): string {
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
