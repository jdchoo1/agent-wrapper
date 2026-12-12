import {
  createContext,
  useContext,
  useMemo,
  type ReactNode,
} from "react";

export type Language = "zh" | "en";

const zh = {
  pagePickerTitle: "提示词增强",
  pagePickerDesc: "本地或外部模型生成候选，选择后回填终端或复制到剪贴板",
  pageSettingsTitle: "设置",
  pageSettingsDesc: "模型、候选数量、全局热键与启动行为",
  initFailed: "初始化失败",
  retry: "重试",
  openDataDir: "打开配置目录",
  statusOllamaConnected: "Ollama 已连接",
  statusModelMissing: "模型未安装",
  statusOllamaDisconnected: "Ollama 未连接",
  statusOllama: "Ollama",
  statusOpenAiCompatible: "OpenAI Compatible",
  retryCheck: "点击重新检测",

  modeDev: "开发",
  modeDevHint: "系统开发 / 代码 / 架构",
  modeImage: "出图",
  modeImageHint: "电商主图 / 场景 / 海报",
  modeGeneral: "通用",
  modeGeneralHint: "通用结构化提示词",
  emptyDraft: "请先输入草稿",
  generatingPleaseWait: "正在生成，请稍候",
  noCandidates: "模型没有返回候选",
  partialCandidates: "模型只返回了 {returned}/{expected} 个候选",
  generatedCandidates: "已生成 {count} 个候选",
  viewCandidates: "查看候选",
  stopped: "已停止生成",
  quickBusy: "正在生成，请稍候再试",
  readFromTerminal: "已从 {agent} · {project} 读取草稿",
  readFromClipboard: "已从剪贴板读取草稿",
  noDraft: "没有可用的草稿：请在终端输入，或先复制内容",
  injected: "已回填到 {agent}，检查后按 Enter 发送",
  injectFailed: "回填失败，已复制到剪贴板：{error}",
  copiedToPaste: "已复制，回到输入框粘贴后发送",
  hotkeyDisabled: "已禁用",
  connectFailed: "无法连接 {endpoint}",
  retryStatus: "点击右上角状态重试",
  modelProvider: "模型 Provider",
  candidateCount: "候选数量",
  perGeneration: "每次生成",
  currentMode: "当前模式",
  globalHotkey: "全局热键",
  hotkeyOff: "热键已关闭",
  hotkeyOn: "已启用",
  hotkeyInactive: "未生效",
  candidateCountValue: "{count} 个",
  ollamaConnectedLabel: "Ollama · 已连接",
  ollamaModelMissingLabel: "Ollama · 模型未安装",
  ollamaDisconnectedLabel: "Ollama · 未连接",
  ollamaLabel: "Ollama",
  externalProviderLabel: "{provider} · 外部",
  generateCandidates: "生成方案",
  generatingButton: "生成中…",
  draftTitle: "输入草稿",
  draftDescTerminal: "已连接 {agent} · {project}；热键直接读取终端里的草稿。",
  draftDesc: "热键优先读取通过 aw 启动的终端会话；没有会话时读取剪贴板。",
  terminalBadge: "终端 · {agent}",
  modelBadge: "模型生成",
  draftPlaceholder:
    "输入口语化草稿，例如：帮我加一个登录接口，要有错误处理和测试",
  pressHotkeyBefore: "按",
  pressHotkeyAfter: "读取终端输入；没有终端会话时读取剪贴板",
  charCount: "{count} 字符",
  generatingWith: "正在用 {model} 生成 {count} 个候选…",
  generationHint: "模型生成通常需要 20–30 秒；生成期间界面可以正常操作。",
  stop: "停止",
  stopNowTitle: "立即停止当前生成",
  runInBackground: "后台生成",
  backgroundHint: "隐藏窗口，生成完成后发送系统通知",
  candidatesTitle: "候选方案",
  candidatesCount: "{count} 个",
  candidateKeys: "1-9 直接使用 · ↑↓ 选择 · Enter 使用 · Esc 清空",
  generatingCandidates: "正在生成候选…",
  emptyHint: "在终端输入草稿后按热键，或在上方输入草稿。",
  waitHint: "模型生成需要一些时间，请稍候。",
  selectTerminalHint: "选择后会回填到终端，不会自动发送。",
  selectClipboardHint: "选择后只写入剪贴板，不会自动发送。",
  use: "使用",
  useTerminalTitle: "回填该方案到终端输入框",
  useClipboardTitle: "复制该方案并返回输入框",

  modelsFetched: "已获取 {count} 个模型",
  fetchModelsFailed: "获取模型列表失败",
  autosaveFailed: "自动保存失败：{error}",
  connected: "已连接",
  disconnected: "未连接",
  untested: "未测试",
  connectionFailed: "连接失败",
  externalProvider: "外部 Provider",
  modelConfigTitle: "模型配置",
  modelConfigHelpTitle: "模型配置说明",
  modelConfigDesc: "兼容 Ollama 与 OpenAI-compatible API。",
  fetchModelsOllamaTitle: "读取 /api/tags 获取本机模型列表",
  fetchModelsOpenaiTitle: "读取 /models 获取外部 Provider 模型列表",
  fetchModels: "获取模型列表",
  modelBadgeLabel: "模型 {model}",
  notSet: "未填写",
  provider: "Provider",
  providerOllama: "Ollama（本地 / 自托管）",
  providerOpenai: "OpenAI Compatible（外部 Provider）",
  model: "模型",
  modelPlaceholderOllama: "例如 qwen3.5:9b",
  modelPlaceholderOpenai: "例如 gpt-4o-mini / deepseek-chat",
  showApiKey: "显示 API Key",
  hideApiKey: "隐藏 API Key",
  enhancementSettings: "增强设置",
  enhancementSettingsDesc: "候选数量、热键、上下文与启动行为。",
  candidateCountLabel: "候选数量 (1-9)",
  defaultMode: "默认模式",
  interfaceLanguage: "界面语言",
  languageZh: "中文",
  languageEn: "English",
  enabled: "启用",
  enableHotkey: "启用全局热键",
  readAgentContext: "读取 Agent 上下文",
  readAgentContextDesc: "附带最近对话和仓库状态；外部 Provider 请按需关闭。",
  autoStart: "开机自启",
  autoStartDesc: "登录后隐藏启动，热键随时可用。",
  autoEnterTitle: "Enter 自动增强",
  autoEnterDesc:
    "终端草稿可靠时拦截 Enter，先展示候选；取消或生成失败会发送原文。",
  autoIdleTitle: "空闲自动增强",
  autoIdleDesc: "停止输入约 2.5 秒后自动生成候选，不拦截 Enter。",
  autoDraftChanged: "终端草稿已变化，已丢弃本次候选",
  autoEnterBanner: "已拦截 Enter，正在生成候选；按 Esc 取消并发送原文",
  saving: "正在自动保存…",
  saved: "已自动保存",
  invalidConfig: "配置不完整，完成后自动保存",
  autosaveFailedShort: "自动保存失败，修改后重试",
  currentProvider: "当前 Provider：{provider}",
  close: "关闭",
  ollamaNoKey: "本地 Ollama 不需要 API Key。",
  ollamaPullBefore: "模型不存在时执行：",
  ollamaPullModel: "模型名",
  ollamaFetchHint: "点击「获取模型列表」可读取本机模型并直接选择。",
  openaiBaseUrl: "Base URL 通常以 /v1 结尾。",
  openaiKeyHint:
    "API Key 只保存在本地 config.toml（Unix 权限 0600），不会写入日志。",
  openaiNoModels: "如果 Provider 不提供 /models，可以直接手动输入模型名。",
  gotIt: "知道了",
  expandModelList: "展开模型列表",
  collapseModelList: "收起模型列表",

  hotkeyTitle: "全局热键",
  hotkeyPressNew: "请按下新的组合键，Esc 取消",
  hotkeyKeepPressing: "继续按下一个普通键…",
  hotkeyUnsupported: "该按键不支持，请换一个组合",
  hotkeyNeedModifier: "请至少按住 ⌘/Ctrl 或 Alt，可再加 Shift",
  hotkeyRecorded: "已记录，自动保存后生效",
  hotkeyCancelled: "已取消录制",
  hotkeyRecordAria: "录制全局热键",
  hotkeyRecording: "请按下组合键…",
  hotkeyHint: "点击后直接按下组合键，Esc 取消；自动保存后生效。",

  bootTagline: "把口语化草稿变成清晰的 Prompt",
  bootReady: "配置已加载，正在进入…",
  bootLoading: "正在加载模型配置…",
} as const;

export type TranslationKey = keyof typeof zh;

const en: Record<TranslationKey, string> = {
  pagePickerTitle: "Prompt enhancer",
  pagePickerDesc:
    "Generate candidates locally or with an external model, then inject into the terminal or copy",
  pageSettingsTitle: "Settings",
  pageSettingsDesc: "Model, candidate count, global hotkey and startup behavior",
  initFailed: "Initialization failed",
  retry: "Retry",
  openDataDir: "Open config folder",
  statusOllamaConnected: "Ollama connected",
  statusModelMissing: "Model not installed",
  statusOllamaDisconnected: "Ollama not connected",
  statusOllama: "Ollama",
  statusOpenAiCompatible: "OpenAI Compatible",
  retryCheck: "Click to check again",

  modeDev: "Development",
  modeDevHint: "Software / code / architecture",
  modeImage: "Image",
  modeImageHint: "Product shots / scenes / posters",
  modeGeneral: "General",
  modeGeneralHint: "General structured prompts",
  emptyDraft: "Enter a draft first",
  generatingPleaseWait: "Generating, please wait",
  noCandidates: "The model returned no candidates",
  partialCandidates: "The model returned only {returned}/{expected} candidates",
  generatedCandidates: "Generated {count} candidates",
  viewCandidates: "View candidates",
  stopped: "Generation stopped",
  quickBusy: "Generating, try again shortly",
  readFromTerminal: "Draft read from {agent} · {project}",
  readFromClipboard: "Draft read from the clipboard",
  noDraft: "No draft found: type in the terminal or copy something first",
  injected: "Inserted into {agent}; review and press Enter to send",
  injectFailed: "Insert failed; copied to the clipboard: {error}",
  copiedToPaste: "Copied; paste into the input and send",
  hotkeyDisabled: "Disabled",
  connectFailed: "Cannot connect to {endpoint}",
  retryStatus: "Click the status in the top right to retry",
  modelProvider: "Model provider",
  candidateCount: "Candidate count",
  perGeneration: "Per generation",
  currentMode: "Current mode",
  globalHotkey: "Global hotkey",
  hotkeyOff: "Hotkey is off",
  hotkeyOn: "Active",
  hotkeyInactive: "Not active",
  candidateCountValue: "{count}",
  ollamaConnectedLabel: "Ollama · Connected",
  ollamaModelMissingLabel: "Ollama · Model not installed",
  ollamaDisconnectedLabel: "Ollama · Not connected",
  ollamaLabel: "Ollama",
  externalProviderLabel: "{provider} · External",
  generateCandidates: "Generate",
  generatingButton: "Generating…",
  draftTitle: "Draft",
  draftDescTerminal:
    "Connected to {agent} · {project}; the hotkey reads the draft from the terminal.",
  draftDesc:
    "The hotkey reads aw terminal sessions first, then falls back to the clipboard.",
  terminalBadge: "Terminal · {agent}",
  modelBadge: "Model",
  draftPlaceholder:
    "Type a rough draft, e.g. add a login endpoint with error handling and tests",
  pressHotkeyBefore: "Press",
  pressHotkeyAfter: "to read the terminal input; falls back to the clipboard",
  charCount: "{count} characters",
  generatingWith: "Generating {count} candidates with {model}…",
  generationHint:
    "Generation usually takes 20–30 seconds; you can keep using the app while it runs.",
  stop: "Stop",
  stopNowTitle: "Stop the current generation now",
  runInBackground: "Run in background",
  backgroundHint:
    "Hide the window and send a system notification when generation finishes",
  candidatesTitle: "Candidates",
  candidatesCount: "{count}",
  candidateKeys: "1-9 use · ↑↓ select · Enter use · Esc clear",
  generatingCandidates: "Generating candidates…",
  emptyHint:
    "Type a draft in the terminal and press the hotkey, or enter one above.",
  waitHint: "Model generation takes a moment, please wait.",
  selectTerminalHint:
    "The selection is inserted into the terminal, never sent automatically.",
  selectClipboardHint:
    "The selection is written to the clipboard, never sent automatically.",
  use: "Use",
  useTerminalTitle: "Insert this candidate into the terminal",
  useClipboardTitle: "Copy this candidate and return to the input",

  modelsFetched: "Fetched {count} models",
  fetchModelsFailed: "Failed to fetch the model list",
  autosaveFailed: "Autosave failed: {error}",
  connected: "Connected",
  disconnected: "Not connected",
  untested: "Not tested",
  connectionFailed: "Connection failed",
  externalProvider: "External provider",
  modelConfigTitle: "Model configuration",
  modelConfigHelpTitle: "Model configuration help",
  modelConfigDesc: "Works with Ollama and OpenAI-compatible APIs.",
  fetchModelsOllamaTitle: "Read /api/tags to list local models",
  fetchModelsOpenaiTitle: "Read /models to list external provider models",
  fetchModels: "Fetch model list",
  modelBadgeLabel: "Model {model}",
  notSet: "Not set",
  provider: "Provider",
  providerOllama: "Ollama (local / self-hosted)",
  providerOpenai: "OpenAI Compatible (external provider)",
  model: "Model",
  modelPlaceholderOllama: "e.g. qwen3.5:9b",
  modelPlaceholderOpenai: "e.g. gpt-4o-mini / deepseek-chat",
  showApiKey: "Show API key",
  hideApiKey: "Hide API key",
  enhancementSettings: "Enhancement settings",
  enhancementSettingsDesc:
    "Candidate count, hotkey, context and startup behavior.",
  candidateCountLabel: "Candidate count (1-9)",
  defaultMode: "Default mode",
  interfaceLanguage: "Language",
  languageZh: "中文",
  languageEn: "English",
  enabled: "Enabled",
  enableHotkey: "Enable global hotkey",
  readAgentContext: "Read agent context",
  readAgentContextDesc:
    "Include recent conversation and repository state; disable it for external providers when needed.",
  autoStart: "Launch at login",
  autoStartDesc:
    "Start hidden after login so the hotkey is always available.",
  autoEnterTitle: "Enhance on Enter",
  autoEnterDesc:
    "Hold Enter when the terminal draft is reliable and show candidates first; cancel or failure sends the original.",
  autoIdleTitle: "Enhance when idle",
  autoIdleDesc:
    "Generate candidates about 2.5 seconds after typing stops; Enter is not intercepted.",
  autoDraftChanged: "The terminal draft changed; candidates were discarded",
  autoEnterBanner:
    "Enter is held while candidates are generated; press Esc to cancel and send the original",
  saving: "Saving automatically…",
  saved: "Saved automatically",
  invalidConfig: "Configuration incomplete; it will save once valid",
  autosaveFailedShort: "Autosave failed; edit to retry",
  currentProvider: "Current provider: {provider}",
  close: "Close",
  ollamaNoKey: "Local Ollama does not require an API key.",
  ollamaPullBefore: "If the model is missing, run:",
  ollamaPullModel: "model-name",
  ollamaFetchHint:
    "Use “Fetch model list” to load local models and pick one.",
  openaiBaseUrl: "The base URL usually ends with /v1.",
  openaiKeyHint:
    "The API key is stored only in the local config.toml (0600 on Unix) and is never logged.",
  openaiNoModels:
    "If the provider has no /models endpoint, type the model name manually.",
  gotIt: "Got it",
  expandModelList: "Expand model list",
  collapseModelList: "Collapse model list",

  hotkeyTitle: "Global hotkey",
  hotkeyPressNew: "Press a new combination; Esc to cancel",
  hotkeyKeepPressing: "Keep pressing a regular key…",
  hotkeyUnsupported: "That key is not supported; try another combination",
  hotkeyNeedModifier: "Hold ⌘/Ctrl or Alt, optionally with Shift",
  hotkeyRecorded: "Recorded; it takes effect after saving",
  hotkeyCancelled: "Recording cancelled",
  hotkeyRecordAria: "Record global hotkey",
  hotkeyRecording: "Press a combination…",
  hotkeyHint:
    "Click, then press a combination; Esc cancels. It takes effect after saving.",

  bootTagline: "Turn rough drafts into clear prompts",
  bootReady: "Configuration loaded, entering…",
  bootLoading: "Loading model configuration…",
};

const DICTIONARIES: Record<Language, Record<TranslationKey, string>> = {
  zh,
  en,
};

export type Translate = (
  key: TranslationKey,
  params?: Record<string, string | number>,
) => string;

export function translate(
  language: Language,
  key: TranslationKey,
  params?: Record<string, string | number>,
): string {
  let text =
    (DICTIONARIES[language] ?? DICTIONARIES.zh)[key] ?? DICTIONARIES.zh[key] ?? key;
  if (params) {
    for (const [name, value] of Object.entries(params)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
  }
  return text;
}

const I18nContext = createContext<{ language: Language; t: Translate }>({
  language: "zh",
  t: (key, params) => translate("zh", key, params),
});

export function I18nProvider({
  language,
  children,
}: {
  language: Language;
  children: ReactNode;
}) {
  const value = useMemo(
    () => ({
      language,
      t: (key: TranslationKey, params?: Record<string, string | number>) =>
        translate(language, key, params),
    }),
    [language],
  );
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  return useContext(I18nContext);
}
