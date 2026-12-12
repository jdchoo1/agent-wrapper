import appIcon from "../assets/app-icon.png";
import { useI18n } from "../lib/i18n";
import { cn } from "../lib/utils";

const FLOATING_PIXELS = [
  { className: "left-1 top-6 h-2 w-2 bg-primary/70", delay: "0ms" },
  {
    className: "right-0 top-1 h-2.5 w-2.5 bg-amber-400/80",
    delay: "180ms",
  },
  {
    className: "-left-4 bottom-3 h-1.5 w-1.5 bg-emerald-400/80",
    delay: "360ms",
  },
  {
    className: "-right-5 bottom-6 h-2 w-2 bg-violet-400/80",
    delay: "540ms",
  },
];

export function BootScreen({
  ready,
  exiting,
}: {
  ready: boolean;
  exiting: boolean;
}) {
  const { t } = useI18n();
  return (
    <div
      role="status"
      aria-live="polite"
      className={cn(
        "fixed inset-0 z-[100] flex flex-col items-center justify-center overflow-hidden bg-background",
        exiting ? "animate-boot-out pointer-events-none" : "animate-boot-in",
      )}
    >
      <div
        className="pointer-events-none absolute inset-0 opacity-70"
        style={{
          backgroundImage:
            "linear-gradient(to right, rgba(100,116,139,0.06) 1px, transparent 1px), linear-gradient(to bottom, rgba(100,116,139,0.06) 1px, transparent 1px)",
          backgroundSize: "28px 28px",
        }}
      />
      <div className="pointer-events-none absolute left-1/2 top-[38%] h-80 w-80 -translate-x-1/2 -translate-y-1/2 rounded-full bg-primary/10 blur-3xl" />

      <div className="relative flex flex-col items-center gap-5">
        <div className="relative animate-boot-bob">
          <div className="absolute inset-2 animate-boot-glow rounded-2xl bg-primary/30 blur-xl" />
          <img
            src={appIcon}
            alt=""
            className="relative h-32 w-32 rounded-2xl shadow-2xl ring-1 ring-border"
            style={{ imageRendering: "pixelated" }}
          />
          {FLOATING_PIXELS.map((pixel) => (
            <span
              key={pixel.delay}
              className={cn(
                "absolute animate-boot-float rounded-sm",
                pixel.className,
              )}
              style={{ animationDelay: pixel.delay }}
            />
          ))}
        </div>

        <div className="text-center">
          <p className="text-[10px] font-medium uppercase tracking-[0.35em] text-primary/70">
            local-first prompt
          </p>
          <h1 className="mt-1 text-2xl font-semibold tracking-[0.12em]">
            agent-wrapper
          </h1>
          <p className="mt-1.5 text-xs text-muted-foreground">
            {t("bootTagline")}
          </p>
        </div>

        <div className="flex flex-col items-center gap-2">
          <div className="h-1.5 w-44 overflow-hidden rounded-full bg-secondary">
            <div className="h-full w-1/3 animate-boot-progress rounded-full bg-primary" />
          </div>
          <p className="text-[11px] text-muted-foreground">
            {ready ? t("bootReady") : t("bootLoading")}
          </p>
        </div>
      </div>
    </div>
  );
}
