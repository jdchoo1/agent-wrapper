import { invoke } from "@tauri-apps/api/core";

export type EnhanceMode = "dev" | "image" | "general";
export type ModelProvider = "ollama" | "openai";

export interface ModelConfig {
  provider: ModelProvider;
  endpoint: string;
  model: string;
  api_key: string;
  timeout_secs: number;
  temperature: number;
}

export interface GeneralConfig {
  candidate_count: number;
  mode: EnhanceMode;
  auto_start: boolean;
  include_agent_context: boolean;
}

export interface HotkeyConfig {
  enabled: boolean;
  enhance: string;
}

export interface Config {
  model: ModelConfig;
  general: GeneralConfig;
  hotkey: HotkeyConfig;
}

export interface Candidate {
  label: string;
  content: string;
}

export interface ModelReport {
  provider: ModelProvider;
  provider_label: string;
  checked: boolean;
  reachable: boolean;
  endpoint: string;
  api_style: string;
  models: string[];
  model: string;
  model_present: boolean;
  error: string | null;
}

export interface BootstrapStatus {
  config: Config;
  model: ModelReport;
  hotkey_active: boolean;
}

export interface QuickSession {
  id: string;
  agent: string;
  project: string;
  cwd: string;
}

export interface QuickEnhancePayload {
  text: string;
  source: "terminal" | "clipboard";
  session: QuickSession | null;
}

export const api = {
  bootstrap: () => invoke<BootstrapStatus>("bootstrap"),
  enhance: (
    draft: string,
    mode: EnhanceMode,
    sessionId: string | null,
    requestId: number,
  ) =>
    invoke<Candidate[]>("enhance_draft", {
      draft,
      mode,
      sessionId,
      requestId,
    }),
  cancelEnhance: (requestId: number) =>
    invoke<void>("cancel_enhance", { requestId }),
  injectCandidate: (sessionId: string, text: string) =>
    invoke<void>("inject_candidate", { sessionId, text }),
  fetchModels: (model: ModelConfig) =>
    invoke<ModelReport>("fetch_models", { model }),
  copyToClipboard: (text: string) => invoke<void>("copy_to_clipboard", { text }),
  hideMain: () => invoke<void>("hide_main"),
  getConfig: () => invoke<Config>("get_config"),
  saveConfig: (config: Config) => invoke<Config>("save_config", { config }),
  setHotkeyCapture: (active: boolean) =>
    invoke<void>("set_hotkey_capture", { active }),
  openDataDir: () => invoke<void>("open_data_dir"),
};
