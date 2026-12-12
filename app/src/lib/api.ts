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

export const api = {
  bootstrap: () => invoke<BootstrapStatus>("bootstrap"),
  enhance: (draft: string, mode: EnhanceMode) =>
    invoke<Candidate[]>("enhance_draft", { draft, mode }),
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
