import {
  ArrowLeft,
  FolderOpen,
  Loader2,
  RefreshCw,
  Save,
  Settings2,
} from "lucide-react";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import { Input } from "../components/ui/input";
import { Switch } from "../components/ui/switch";
import { api, type BootstrapStatus, type Config } from "../lib/api";

export function Settings({
  status,
  onRefresh,
  onBack,
}: {
  status: BootstrapStatus;
  onRefresh: () => void;
  onBack: () => void;
}) {
  const [config, setConfig] = useState<Config>(status.config);
  const [saving, setSaving] = useState(false);
  const [refreshing, setRefreshing] = useState(false);

  useEffect(() => {
    setConfig(status.config);
  }, [status.config]);

  const patchOllama = (patch: Partial<Config["ollama"]>) =>
    setConfig((current) => ({ ...current, ollama: { ...current.ollama, ...patch } }));
  const patchGeneral = (patch: Partial<Config["general"]>) =>
    setConfig((current) => ({ ...current, general: { ...current.general, ...patch } }));
  const patchHotkey = (patch: Partial<Config["hotkey"]>) =>
    setConfig((current) => ({ ...current, hotkey: { ...current.hotkey, ...patch } }));

  const save = async () => {
    setSaving(true);
    try {
      await api.saveConfig(config);
      toast.success("设置已保存并立即生效");
      onRefresh();
    } catch (error) {
      toast.error(String(error));
    } finally {
      setSaving(false);
    }
  };

  const refresh = async () => {
    setRefreshing(true);
    try {
      onRefresh();
      toast.success("已重新检测 Ollama");
    } finally {
      window.setTimeout(() => setRefreshing(false), 600);
    }
  };

  return (
    <div className="mx-auto flex max-w-2xl flex-col gap-3">
      <div className="flex items-center justify-between">
        <Button variant="ghost" size="sm" onClick={onBack}>
          <ArrowLeft size={14} />
          返回
        </Button>
        <Button variant="outline" size="sm" onClick={() => void refresh()}>
          {refreshing ? (
            <Loader2 size={13} className="animate-spin" />
          ) : (
            <RefreshCw size={13} />
          )}
          重新检测
        </Button>
      </div>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Settings2 size={15} className="text-primary" />
            本地模型
          </CardTitle>
          <CardDescription>
            prompt-filter 只调用你配置的 Ollama / OpenAI-compatible 端点。
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-3 pt-1">
          <div className="flex flex-wrap items-center gap-1.5 text-xs">
            <Badge tone={status.ollama.reachable ? "success" : "danger"}>
              {status.ollama.reachable ? "已连接" : "未连接"}
            </Badge>
            <Badge tone={status.ollama.model_present ? "success" : "danger"}>
              模型 {status.ollama.model}
            </Badge>
            <span className="text-muted-foreground">
              {status.ollama.reachable
                ? `发现 ${status.ollama.models.length} 个模型`
                : status.ollama.error ?? status.ollama.endpoint}
            </span>
          </div>

          <label className="grid gap-1.5 text-xs text-muted-foreground">
            Endpoint
            <Input
              value={config.ollama.endpoint}
              onChange={(event) => patchOllama({ endpoint: event.target.value })}
            />
          </label>
          <label className="grid gap-1.5 text-xs text-muted-foreground">
            模型
            <Input
              value={config.ollama.model}
              onChange={(event) => patchOllama({ model: event.target.value })}
            />
          </label>
          <p className="text-[11px] text-muted-foreground">
            模型不存在时执行：
            <code className="ml-1 rounded bg-secondary px-1">
              ollama pull {config.ollama.model}
            </code>
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>增强设置</CardTitle>
          <CardDescription>决定候选数量、默认模式和全局热键。</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-3 pt-1">
          <div className="grid grid-cols-2 gap-3">
            <label className="grid gap-1.5 text-xs text-muted-foreground">
              候选数量 (1-9)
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
              默认模式
              <select
                value={config.general.mode}
                onChange={(event) =>
                  patchGeneral({ mode: event.target.value as Config["general"]["mode"] })
                }
                className="h-9 rounded-md border border-input bg-card px-2 text-sm outline-none focus:border-primary"
              >
                <option value="dev">开发</option>
                <option value="image">出图</option>
                <option value="general">通用</option>
              </select>
            </label>
          </div>

          <label className="grid gap-1.5 text-xs text-muted-foreground">
            全局热键
            <Input
              value={config.hotkey.enhance}
              onChange={(event) => patchHotkey({ enhance: event.target.value })}
            />
          </label>

          <div className="flex items-center justify-between rounded-lg border border-border px-3 py-2.5">
            <div>
              <p className="text-xs font-medium">启用全局热键</p>
              <p className="mt-0.5 text-[11px] text-muted-foreground">
                复制草稿后按热键，直接生成候选。
              </p>
            </div>
            <Switch
              checked={config.hotkey.enabled}
              onChange={(checked) => patchHotkey({ enabled: checked })}
              label="启用全局热键"
            />
          </div>

          <div className="flex items-center justify-between rounded-lg border border-border px-3 py-2.5">
            <div>
              <p className="text-xs font-medium">开机自启</p>
              <p className="mt-0.5 text-[11px] text-muted-foreground">
                登录后隐藏启动，热键随时可用。
              </p>
            </div>
            <Switch
              checked={config.general.auto_start}
              onChange={(checked) => patchGeneral({ auto_start: checked })}
              label="开机自启"
            />
          </div>
        </CardContent>
      </Card>

      <div className="flex items-center justify-between pb-2">
        <Button
          variant="ghost"
          size="sm"
          onClick={() =>
            void api.openDataDir().catch((error) => toast.error(String(error)))
          }
        >
          <FolderOpen size={14} />
          打开配置目录
        </Button>
        <Button onClick={() => void save()} disabled={saving}>
          {saving ? <Loader2 size={14} className="animate-spin" /> : <Save size={14} />}
          保存并立即应用
        </Button>
      </div>
    </div>
  );
}
