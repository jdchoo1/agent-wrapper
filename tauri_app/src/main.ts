import { invoke } from "@tauri-apps/api/core";
import "./style.css";

interface OllamaConfig {
  endpoint: string;
  model: string;
  judge_model: string | null;
  timeout_secs: number;
  temperature: number;
}

interface GeneralConfig {
  default_variant_count: number;
  context_max_tokens: number;
  history_limit: number;
  auto_save_history: boolean;
}

interface TemplatesConfig {
  active_template: string;
}

interface HarnessConfig {
  claude_code_session_path: string | null;
  codex_session_path: string | null;
  deepseek_session_path: string | null;
  hermes_session_path: string | null;
  pi_session_path: string | null;
  cursor_session_path: string | null;
}

interface HotkeyConfig {
  enabled: boolean;
  enhance: string;
  clipboard_paste: boolean;
}

interface Config {
  ollama: OllamaConfig;
  general: GeneralConfig;
  templates: TemplatesConfig;
  harness: HarnessConfig;
  hotkey: HotkeyConfig;
}

interface Candidate {
  index: number;
  label: string;
  content: string;
}

interface GenerateOutcome {
  candidates: Candidate[];
  context_summary: string;
  template_id: string;
  model: string;
}

interface Template {
  id: string;
  name: string;
  description: string;
  content: string;
  builtin: boolean;
  tags: string[];
  created_at: number;
  updated_at: number;
  metadata: Record<string, string>;
}

interface HistoryEntry {
  id: string;
  timestamp: string;
  source: string;
  harness: string | null;
  raw_prompt: string;
  context_summary: string;
  template_id: string;
  candidates: Candidate[];
  selected: Candidate | null;
  model: string;
}

interface SavedPrompt {
  id: string;
  title: string;
  content: string;
  tags: string[];
  source: string;
  origin?: string | null;
  created_at: number;
  updated_at: number;
  use_count: number;
}

interface OllamaStatus {
  reachable: boolean;
  endpoint: string;
  api_style: string;
  models: string[];
  configured_model_present: boolean;
}

const state = {
  config: null as Config | null,
  templates: [] as Template[],
  activeTemplateId: null as string | null,
  history: [] as HistoryEntry[],
  library: [] as SavedPrompt[],
  candidates: [] as Candidate[],
  lastOutcome: null as GenerateOutcome | null,
  selectedLibraryId: null as string | null,
};

const app = document.querySelector<HTMLDivElement>("#app")!;
app.innerHTML = `
  <header class="topbar">
    <div class="brand">
      <h1>prompt-filter</h1>
      <p>refine your prompt locally, before it hits your agent.</p>
    </div>
    <div class="status">
      <div id="ollama-status">Ollama: 未检测</div>
      <div class="row" style="justify-content:flex-end;margin-top:6px">
        <button id="ping-btn">检测 Ollama</button>
      </div>
    </div>
  </header>

  <nav class="tabs">
    <button class="tab active" data-tab="config">配置</button>
    <button class="tab" data-tab="templates">模板</button>
    <button class="tab" data-tab="test">测试 / 增强</button>
    <button class="tab" data-tab="history">历史</button>
    <button class="tab" data-tab="library">模板库</button>
  </nav>

  <section class="panel active" data-panel="config">
    <div class="card">
      <h2>Ollama 与增强设置</h2>
      <div class="grid" style="grid-template-columns:1fr 1fr;gap:16px">
        <div class="field">
          <label for="cfg-endpoint">Endpoint</label>
          <input id="cfg-endpoint" placeholder="http://localhost:11434" />
        </div>
        <div class="field">
          <label for="cfg-model">增强模型</label>
          <input id="cfg-model" placeholder="qwen3.5:9b" />
        </div>
        <div class="field">
          <label for="cfg-judge">评估模型（留空复用增强模型）</label>
          <input id="cfg-judge" placeholder="qwen3.5:9b" />
        </div>
        <div class="field">
          <label for="cfg-count">默认候选数量 (1-5)</label>
          <input id="cfg-count" type="number" min="1" max="5" />
        </div>
        <div class="field">
          <label for="cfg-context-tokens">上下文摘要上限（tokens）</label>
          <input id="cfg-context-tokens" type="number" min="128" />
        </div>
        <div class="field">
          <label for="cfg-template">默认增强模板</label>
          <select id="cfg-template"></select>
        </div>
        <div class="field">
          <label for="cfg-hotkey">全局热键（GUI 兜底）</label>
          <input id="cfg-hotkey" placeholder="CmdOrCtrl+Shift+P" />
        </div>
        <div class="field">
          <label>热键与剪贴板回填</label>
          <div class="row">
            <label><input id="cfg-hotkey-enabled" type="checkbox" style="width:auto" /> 启用热键</label>
            <label><input id="cfg-clipboard" type="checkbox" style="width:auto" /> 回填剪贴板</label>
          </div>
        </div>
      </div>
      <div class="row" style="margin-top:12px">
        <button class="primary" id="save-config-btn">保存配置</button>
        <span class="small muted">配置写入 ~/.prompt-filter/config.toml</span>
      </div>
    </div>
  </section>

  <section class="panel" data-panel="templates">
    <div class="grid">
      <div class="card">
        <div class="row" style="justify-content:space-between;margin-bottom:10px">
          <h2 style="margin:0">模板</h2>
          <button id="new-template-btn">新建</button>
        </div>
        <div class="list" id="template-list"></div>
      </div>
      <div class="card">
        <div class="row" style="justify-content:space-between;margin-bottom:10px">
          <h2 style="margin:0">模板编辑</h2>
          <span class="small muted" id="tpl-builtin"></span>
        </div>
        <div class="grid" style="grid-template-columns:1fr 1fr;gap:12px">
          <div class="field">
            <label for="tpl-id">ID</label>
            <input id="tpl-id" />
          </div>
          <div class="field">
            <label for="tpl-name">名称</label>
            <input id="tpl-name" />
          </div>
        </div>
        <div class="field">
          <label for="tpl-desc">描述</label>
          <input id="tpl-desc" />
        </div>
        <div class="field">
          <label for="tpl-content">模板内容</label>
          <textarea id="tpl-content" style="min-height:320px"></textarea>
        </div>
        <div class="row">
          <button class="primary" id="save-template-btn">保存模板</button>
          <button class="danger" id="delete-template-btn">删除</button>
        </div>
      </div>
    </div>
  </section>

  <section class="panel" data-panel="test">
    <div class="card">
      <h2>测试 / 增强</h2>
      <div class="grid" style="grid-template-columns:1fr 1fr;gap:16px">
        <div class="field">
          <label for="test-raw">原始草稿</label>
          <textarea id="test-raw" placeholder="输入粗略提示词，例如：帮我加登录"></textarea>
        </div>
        <div class="field">
          <label for="test-context">上下文（可选）</label>
          <textarea id="test-context" placeholder="会话摘要或当前项目背景"></textarea>
        </div>
      </div>
      <div class="row" style="margin-bottom:12px">
        <label class="small">候选数量 <input id="test-count" type="number" min="1" max="5" style="width:80px" /></label>
        <label class="small">模板 <select id="test-template" style="width:220px"></select></label>
        <button class="primary" id="generate-btn">生成候选</button>
        <span class="small muted" id="test-status"></span>
      </div>
      <div class="candidates" id="candidate-list"></div>
    </div>
  </section>

  <section class="panel" data-panel="history">
    <div class="card">
      <div class="row" style="justify-content:space-between;margin-bottom:10px">
        <h2 style="margin:0">增强历史</h2>
        <div class="row">
          <button id="refresh-history-btn">刷新</button>
          <button class="danger" id="clear-history-btn">清空</button>
        </div>
      </div>
      <div class="grid">
        <div class="list" id="history-list"></div>
        <pre id="history-detail" class="small">选择一条历史记录查看详情。</pre>
      </div>
    </div>
  </section>

  <section class="panel" data-panel="library">
    <div class="card">
      <div class="row" style="justify-content:space-between;margin-bottom:10px">
        <h2 style="margin:0">模板库 / 已沉淀提示词</h2>
        <button id="refresh-library-btn">刷新</button>
      </div>
      <div class="grid">
        <div class="list" id="library-list"></div>
        <div>
          <div class="row" style="margin-bottom:8px">
            <button id="use-library-btn" disabled>复用并复制</button>
            <button class="danger" id="delete-library-btn" disabled>删除</button>
            <span class="small muted" id="library-selected"></span>
          </div>
          <pre id="library-detail" class="small">选择一条保存的提示词查看内容。</pre>
        </div>
      </div>
    </div>
  </section>

  <div class="toast" id="toast"></div>
`;

function byId<T extends HTMLElement>(id: string): T {
  return document.querySelector<T>(`#${id}`)!;
}

let toastTimer: number | undefined;
function toast(message: string, kind: "ok" | "error" = "ok") {
  const element = byId<HTMLDivElement>("toast");
  element.textContent = message;
  element.className = `toast show ${kind}`;
  if (toastTimer) window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    element.className = "toast";
  }, 4200);
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    toast(String(error), "error");
    throw error;
  }
}

function switchTab(tab: string) {
  document.querySelectorAll<HTMLButtonElement>(".tab").forEach((button) => {
    button.classList.toggle("active", button.dataset.tab === tab);
  });
  document.querySelectorAll<HTMLElement>(".panel").forEach((panel) => {
    panel.classList.toggle("active", panel.dataset.panel === tab);
  });
}

function templateOptions(selected?: string | null): string {
  return state.templates
    .map(
      (template) =>
        `<option value="${escapeHtml(template.id)}" ${
          template.id === selected ? "selected" : ""
        }>${escapeHtml(template.name)}${template.builtin ? " (内置)" : ""}</option>`,
    )
    .join("");
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

async function loadConfig() {
  const config = await call<Config>("get_config");
  state.config = config;
  byId<HTMLInputElement>("cfg-endpoint").value = config.ollama.endpoint;
  byId<HTMLInputElement>("cfg-model").value = config.ollama.model;
  byId<HTMLInputElement>("cfg-judge").value = config.ollama.judge_model ?? "";
  byId<HTMLInputElement>("cfg-count").value = String(config.general.default_variant_count);
  byId<HTMLInputElement>("cfg-context-tokens").value = String(config.general.context_max_tokens);
  byId<HTMLInputElement>("cfg-hotkey").value = config.hotkey.enhance;
  byId<HTMLInputElement>("cfg-hotkey-enabled").checked = config.hotkey.enabled;
  byId<HTMLInputElement>("cfg-clipboard").checked = config.hotkey.clipboard_paste;
  byId<HTMLSelectElement>("cfg-template").innerHTML = templateOptions(
    config.templates.active_template,
  );
}

async function saveConfig() {
  if (!state.config) return;
  const config: Config = {
    ...state.config,
    ollama: {
      ...state.config.ollama,
      endpoint: byId<HTMLInputElement>("cfg-endpoint").value.trim(),
      model: byId<HTMLInputElement>("cfg-model").value.trim(),
      judge_model: byId<HTMLInputElement>("cfg-judge").value.trim() || null,
    },
    general: {
      ...state.config.general,
      default_variant_count: Number(byId<HTMLInputElement>("cfg-count").value) || 3,
      context_max_tokens: Number(byId<HTMLInputElement>("cfg-context-tokens").value) || 4096,
    },
    templates: {
      active_template: byId<HTMLSelectElement>("cfg-template").value,
    },
    hotkey: {
      enabled: byId<HTMLInputElement>("cfg-hotkey-enabled").checked,
      enhance: byId<HTMLInputElement>("cfg-hotkey").value.trim() || "CmdOrCtrl+Shift+P",
      clipboard_paste: byId<HTMLInputElement>("cfg-clipboard").checked,
    },
  };
  await call<Config>("save_config", { config });
  state.config = config;
  toast("配置已保存");
}

async function pingOllama() {
  const status = await call<OllamaStatus>("ping_ollama");
  const element = byId<HTMLDivElement>("ollama-status");
  element.textContent = status.reachable
    ? `Ollama: ${status.api_style} | 模型 ${status.configured_model_present ? "已发现" : "未发现"} | 共 ${status.models.length} 个`
    : `Ollama: 不可达 (${status.endpoint})`;
  element.style.color = status.reachable && status.configured_model_present ? "var(--ok)" : "var(--danger)";
}

async function loadTemplates() {
  state.templates = await call<Template[]>("list_templates");
  const list = byId<HTMLDivElement>("template-list");
  list.innerHTML = "";
  for (const template of state.templates) {
    const item = document.createElement("button");
    item.className = "list-item";
    item.dataset.id = template.id;
    item.innerHTML = `<div class="title">${escapeHtml(template.name)}</div>
      <div class="meta">${escapeHtml(template.id)} · ${template.builtin ? "内置只读" : "用户模板"}</div>`;
    item.addEventListener("click", () => selectTemplate(template.id));
    list.appendChild(item);
  }
  byId<HTMLSelectElement>("cfg-template").innerHTML = templateOptions(
    state.config?.templates.active_template,
  );
  byId<HTMLSelectElement>("test-template").innerHTML = templateOptions(
    state.config?.templates.active_template,
  );
  if (state.activeTemplateId) {
    selectTemplate(state.activeTemplateId);
  } else if (state.templates[0]) {
    selectTemplate(state.templates[0].id);
  }
}

function selectTemplate(id: string) {
  state.activeTemplateId = id;
  document.querySelectorAll<HTMLElement>("#template-list .list-item").forEach((item) => {
    item.classList.toggle("active", item.dataset.id === id);
  });
  const template = state.templates.find((item) => item.id === id);
  if (!template) return;
  byId<HTMLInputElement>("tpl-id").value = template.id;
  byId<HTMLInputElement>("tpl-name").value = template.name;
  byId<HTMLInputElement>("tpl-desc").value = template.description;
  byId<HTMLTextAreaElement>("tpl-content").value = template.content;
  byId<HTMLSpanElement>("tpl-builtin").textContent = template.builtin
    ? "内置模板：保存会创建用户覆盖"
    : "用户模板";
  byId<HTMLInputElement>("tpl-id").disabled = template.builtin;
  byId<HTMLButtonElement>("save-template-btn").disabled = false;
  byId<HTMLButtonElement>("delete-template-btn").disabled = template.builtin;
}

function newTemplate() {
  state.activeTemplateId = null;
  document.querySelectorAll<HTMLElement>("#template-list .list-item").forEach((item) => {
    item.classList.remove("active");
  });
  byId<HTMLInputElement>("tpl-id").value = `custom-${Date.now()}`;
  byId<HTMLInputElement>("tpl-name").value = "我的增强模板";
  byId<HTMLInputElement>("tpl-desc").value = "";
  byId<HTMLTextAreaElement>("tpl-content").value =
    "你是提示词打磨专家。已有上下文：\n{{context_summary}}\n\n用户原始需求：\n{{raw_prompt}}\n\n请生成 {{variant_count}} 条候选，格式：\n[1]【标签】：内容";
  byId<HTMLSpanElement>("tpl-builtin").textContent = "新用户模板";
  byId<HTMLInputElement>("tpl-id").disabled = false;
  byId<HTMLButtonElement>("save-template-btn").disabled = false;
  byId<HTMLButtonElement>("delete-template-btn").disabled = true;
}

async function saveTemplate() {
  const template: Template = {
    id: byId<HTMLInputElement>("tpl-id").value.trim(),
    name: byId<HTMLInputElement>("tpl-name").value.trim(),
    description: byId<HTMLInputElement>("tpl-desc").value.trim(),
    content: byId<HTMLTextAreaElement>("tpl-content").value,
    builtin: false,
    tags: [],
    created_at: 0,
    updated_at: 0,
    metadata: {},
  };
  await call<Template>("save_template", { template });
  toast("模板已保存");
  await loadTemplates();
}

async function deleteTemplate() {
  const id = byId<HTMLInputElement>("tpl-id").value.trim();
  if (!id) return;
  if (!window.confirm(`删除模板 ${id}？`)) return;
  await call<void>("delete_template", { id });
  toast("模板已删除");
  state.activeTemplateId = null;
  await loadTemplates();
}

async function generate() {
  const rawPrompt = byId<HTMLTextAreaElement>("test-raw").value.trim();
  if (!rawPrompt) {
    toast("请先输入原始草稿", "error");
    return;
  }
  const status = byId<HTMLSpanElement>("test-status");
  status.textContent = "正在调用本地模型…";
  try {
    const outcome = await call<GenerateOutcome>("generate_candidates", {
      raw_prompt: rawPrompt,
      context: byId<HTMLTextAreaElement>("test-context").value,
      variant_count: Number(byId<HTMLInputElement>("test-count").value) || 3,
      template_id: byId<HTMLSelectElement>("test-template").value,
      model: state.config?.ollama.model ?? null,
    });
    state.lastOutcome = outcome;
    state.candidates = outcome.candidates;
    renderCandidates();
    status.textContent = `完成：${outcome.candidates.length} 条候选（模板 ${outcome.template_id}）`;
  } catch {
    status.textContent = "生成失败";
  }
}

function renderCandidates() {
  const list = byId<HTMLDivElement>("candidate-list");
  list.innerHTML = "";
  for (const candidate of state.candidates) {
    const card = document.createElement("div");
    card.className = "candidate";
    const title = document.createElement("h3");
    title.textContent = `[${candidate.index}] 【${candidate.label}】`;
    const content = document.createElement("pre");
    content.textContent = candidate.content;
    const actions = document.createElement("div");
    actions.className = "row";
    const copy = document.createElement("button");
    copy.textContent = "复制";
    copy.addEventListener("click", async () => {
      await navigator.clipboard.writeText(candidate.content);
      toast("已复制候选");
    });
    const save = document.createElement("button");
    save.className = "primary";
    save.textContent = "保存到模板库";
    save.addEventListener("click", async () => {
      const title = candidate.content.split("\n")[0].slice(0, 50) || "Saved prompt";
      await call<SavedPrompt>("save_prompt", {
        title,
        content: candidate.content,
        tags: ["candidate"],
      });
      toast("已保存到模板库");
      await loadLibrary();
    });
    actions.append(copy, save);
    card.append(title, content, actions);
    list.appendChild(card);
  }
}

async function loadHistory() {
  state.history = await call<HistoryEntry[]>("list_history", { limit: 30 });
  const list = byId<HTMLDivElement>("history-list");
  list.innerHTML = "";
  for (const entry of state.history) {
    const item = document.createElement("button");
    item.className = "list-item";
    const selected = entry.selected
      ? `[${entry.selected.index}] ${entry.selected.label}`
      : "raw/none";
    item.innerHTML = `<div class="title">${escapeHtml(entry.raw_prompt.slice(0, 80))}</div>
      <div class="meta">${escapeHtml(entry.timestamp)} · ${escapeHtml(entry.source)} · selected=${escapeHtml(selected)}</div>`;
    item.addEventListener("click", () => {
      byId<HTMLPreElement>("history-detail").textContent = JSON.stringify(entry, null, 2);
      document.querySelectorAll<HTMLElement>("#history-list .list-item").forEach((node) => {
        node.classList.remove("active");
      });
      item.classList.add("active");
    });
    list.appendChild(item);
  }
  if (state.history.length === 0) {
    list.textContent = "暂无历史记录。";
  }
}

async function clearHistory() {
  if (!window.confirm("清空全部增强历史？")) return;
  await call<void>("clear_history");
  toast("历史已清空");
  await loadHistory();
  byId<HTMLPreElement>("history-detail").textContent = "选择一条历史记录查看详情。";
}

async function loadLibrary() {
  state.library = await call<SavedPrompt[]>("list_library");
  const list = byId<HTMLDivElement>("library-list");
  list.innerHTML = "";
  for (const item of state.library) {
    const button = document.createElement("button");
    button.className = "list-item";
    button.innerHTML = `<div class="title">${escapeHtml(item.title)}</div>
      <div class="meta">${escapeHtml(item.id)} · uses=${item.use_count} · tags=${escapeHtml(item.tags.join(","))}</div>`;
    button.addEventListener("click", () => {
      state.selectedLibraryId = item.id;
      byId<HTMLPreElement>("library-detail").textContent = item.content;
      byId<HTMLSpanElement>("library-selected").textContent = item.title;
      byId<HTMLButtonElement>("use-library-btn").disabled = false;
      byId<HTMLButtonElement>("delete-library-btn").disabled = false;
      document.querySelectorAll<HTMLElement>("#library-list .list-item").forEach((node) => {
        node.classList.remove("active");
      });
      button.classList.add("active");
    });
    list.appendChild(button);
  }
  if (state.library.length === 0) {
    list.textContent = "暂无保存的提示词。";
  }
}

async function useLibrary() {
  const id = state.selectedLibraryId;
  if (!id) return;
  const item = await call<SavedPrompt>("reuse_prompt", { id });
  await navigator.clipboard.writeText(item.content);
  byId<HTMLPreElement>("library-detail").textContent = item.content;
  toast("已复制到剪贴板");
  await loadLibrary();
}

async function deleteLibrary() {
  const id = state.selectedLibraryId;
  if (!id) return;
  if (!window.confirm("删除这条保存的提示词？")) return;
  await call<void>("delete_prompt", { id });
  state.selectedLibraryId = null;
  byId<HTMLButtonElement>("use-library-btn").disabled = true;
  byId<HTMLButtonElement>("delete-library-btn").disabled = true;
  byId<HTMLPreElement>("library-detail").textContent = "选择一条保存的提示词查看内容。";
  toast("已删除");
  await loadLibrary();
}

async function init() {
  document.querySelectorAll<HTMLButtonElement>(".tab").forEach((button) => {
    button.addEventListener("click", () => switchTab(button.dataset.tab ?? "config"));
  });
  byId<HTMLButtonElement>("save-config-btn").addEventListener("click", () => void saveConfig());
  byId<HTMLButtonElement>("ping-btn").addEventListener("click", () => void pingOllama());
  byId<HTMLButtonElement>("new-template-btn").addEventListener("click", newTemplate);
  byId<HTMLButtonElement>("save-template-btn").addEventListener("click", () => void saveTemplate());
  byId<HTMLButtonElement>("delete-template-btn").addEventListener("click", () => void deleteTemplate());
  byId<HTMLButtonElement>("generate-btn").addEventListener("click", () => void generate());
  byId<HTMLButtonElement>("refresh-history-btn").addEventListener("click", () => void loadHistory());
  byId<HTMLButtonElement>("clear-history-btn").addEventListener("click", () => void clearHistory());
  byId<HTMLButtonElement>("refresh-library-btn").addEventListener("click", () => void loadLibrary());
  byId<HTMLButtonElement>("use-library-btn").addEventListener("click", () => void useLibrary());
  byId<HTMLButtonElement>("delete-library-btn").addEventListener("click", () => void deleteLibrary());

  try {
    await loadConfig();
    await loadTemplates();
    await loadHistory();
    await loadLibrary();
    byId<HTMLInputElement>("test-count").value = String(
      state.config?.general.default_variant_count ?? 3,
    );
    await pingOllama();
  } catch {
    // Errors are surfaced by call(); keep the shell usable.
  }
}

void init();
