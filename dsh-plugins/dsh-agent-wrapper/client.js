// Client half of the agent-wrapper DSH bundle.
//
// - conversation.input.right: a compact sparkle button that enhances the
//   current composer draft.
// - conversation.input.dock: a review panel above the composer. Candidates
//   are shown side by side; choosing one replaces the draft and never sends.
// - Inline settings edit the plugin Config through owner-only Host routes.
//
// The module is self-contained: React comes from the browser module table and
// no Harness Client package is imported as a module.

window.__ModuleLoader__.load({
  id: '@local/dsh-agent-wrapper',
  factory(require) {
    const React = require('react');
    const h = React.createElement;
    const { useState, useEffect, useRef, useCallback } = React;
    const NS = 'dshAgentWrapper';
    const ROUTE_PREFIX = '/dsh-agent-wrapper';

    const zh = {
      trigger: '增强提示词',
      triggerHint: '把当前草稿改写为多个提示词候选（不会发送）',
      triggerEmptyHint: '当前没有草稿；点击打开提示词增强设置',
      title: '提示词增强',
      draftEmpty: '请先输入草稿。',
      generating: '正在生成候选…',
      cancel: '取消',
      cancelled: '已取消。',
      retry: '重试',
      regenerate: '重新生成',
      close: '关闭',
      use: '使用',
      copy: '复制',
      copied: '已复制',
      copyFailed: '复制失败',
      settings: '设置',
      back: '返回',
      mode: '模式',
      modeDev: '开发',
      modeImage: '出图',
      modeGeneral: '通用',
      count: '候选数',
      includeContext: '携带会话上下文',
      includeContextHint: '近期对话 + Git 状态（含工作目录与变更）',
      contextSent: '发送给模型的上下文',
      contextNone: '未发送上下文。',
      candidates: '候选',
      candidateHint: '点击「使用」会把草稿替换为该候选；是否发送仍由你决定。',
      draftChanged: '草稿已在生成后更改；使用候选会覆盖当前输入。',
      confirmUse: '确认覆盖',
      referencesLost: '原草稿包含引用标记；使用候选会将其替换为纯文本。',
      emptyCandidates: '模型未返回候选。',
      chars: '{count} 字符',
      elapsed: '{seconds} 秒',
      provider: '提供方',
      providerOllama: 'Ollama',
      providerOpenAi: 'OpenAI 兼容',
      endpoint: '服务地址',
      model: '模型',
      apiKey: 'API 密钥',
      apiKeyStored: '已保存，留空保持不变',
      apiKeyPlaceholder: 'OpenAI 兼容端点可选',
      clearKey: '清除已保存的密钥',
      keyCleared: '已清除已保存的密钥',
      timeoutSecs: '超时（秒）',
      temperature: '温度',
      defaultCount: '默认候选数',
      defaultMode: '默认模式',
      autoIdle: '输入停顿后自动增强',
      autoIdleHint: '默认关闭。停止输入后为当前草稿自动生成候选。',
      autoOnHint: '自动增强已开启：停止输入 1.5 秒后自动生成候选',
      save: '保存',
      saving: '保存中…',
      saved: '已保存',
      saveFailed: '保存失败',
      fetchModels: '获取模型列表',
      fetching: '获取中…',
      modelsFound: '找到 {count} 个模型',
      modelsFailed: '获取模型列表失败',
      loadFailed: '无法加载设置',
      settingsNote: '更改会保存到当前 profile 的插件配置；已保存的 API 密钥不会再显示。',
      settingsTitle: '增强设置',
      autoTag: '自动',
      contextChars: '{count} 字符',
      errTimeout: '模型请求超时，请检查模型或调大超时时间。',
      errUnreachable: '无法连接模型端点，请检查服务地址与提供方。',
      errAuth: '模型端点鉴权失败，请检查 API 密钥。',
      errModel: '模型似乎不存在或不可用，请检查模型名称。',
      errGeneric: '增强失败。',
      technicalDetails: '技术详情',
    };

    const en = {
      trigger: 'Enhance prompt',
      triggerHint: 'Refine the current draft into candidate prompts (does not send)',
      triggerEmptyHint: 'No draft yet; click to open prompt enhancer settings',
      title: 'Prompt enhancer',
      draftEmpty: 'Type a draft first.',
      generating: 'Generating candidates…',
      cancel: 'Cancel',
      cancelled: 'Cancelled.',
      retry: 'Retry',
      regenerate: 'Regenerate',
      close: 'Close',
      use: 'Use',
      copy: 'Copy',
      copied: 'Copied',
      copyFailed: 'Copy failed',
      settings: 'Settings',
      back: 'Back',
      mode: 'Mode',
      modeDev: 'Dev',
      modeImage: 'Image',
      modeGeneral: 'General',
      count: 'Candidates',
      includeContext: 'Include session context',
      includeContextHint: 'Recent conversation + git state (cwd and changes included)',
      contextSent: 'Context sent to the model',
      contextNone: 'No context was sent.',
      candidates: 'Candidates',
      candidateHint: 'Use replaces the draft with that candidate. Sending stays up to you.',
      draftChanged: 'The draft changed after generation; using a candidate will replace your current input.',
      confirmUse: 'Overwrite',
      referencesLost: 'The draft contains inline references; using a candidate replaces them with plain text.',
      emptyCandidates: 'The model did not return candidates.',
      chars: '{count} chars',
      elapsed: '{seconds}s',
      provider: 'Provider',
      providerOllama: 'Ollama',
      providerOpenAi: 'OpenAI compatible',
      endpoint: 'Endpoint',
      model: 'Model',
      apiKey: 'API key',
      apiKeyStored: 'Saved — leave blank to keep',
      apiKeyPlaceholder: 'Optional for OpenAI-compatible endpoints',
      clearKey: 'Clear saved key',
      keyCleared: 'Saved key cleared',
      timeoutSecs: 'Timeout (s)',
      temperature: 'Temperature',
      defaultCount: 'Default candidate count',
      defaultMode: 'Default mode',
      autoIdle: 'Auto-enhance after a typing pause',
      autoIdleHint: 'Off by default. Generates candidates for the current draft after you stop typing.',
      autoOnHint: 'Auto-enhance is on: generates candidates 1.5 s after you stop typing',
      save: 'Save',
      saving: 'Saving…',
      saved: 'Saved',
      saveFailed: 'Could not save',
      fetchModels: 'Fetch models',
      fetching: 'Fetching…',
      modelsFound: '{count} models found',
      modelsFailed: 'Could not list models',
      loadFailed: 'Could not load settings',
      settingsNote: 'Changes are saved to this profile’s plugin configuration. A saved API key is never shown again.',
      settingsTitle: 'Enhancer settings',
      autoTag: 'Auto',
      contextChars: '{count} chars',
      errTimeout: 'The model request timed out. Check the model or raise the timeout.',
      errUnreachable: 'Could not reach the model endpoint. Check the provider and endpoint.',
      errAuth: 'Model endpoint authentication failed. Check the API key.',
      errModel: 'The model is missing or unavailable. Check the model name.',
      errGeneric: 'Enhancement failed.',
      technicalDetails: 'Technical details',
    };

    const STYLE = `
      .dsh-aw-trigger { position:relative; display:inline-flex; align-items:center; justify-content:center; width:32px; height:32px; padding:0; border:0; border-radius:6px; background:transparent; color:var(--dsw-alias-label-secondary); cursor:pointer; transition:background .12s, color .12s; }
      .dsh-aw-trigger:hover { background:var(--dsw-alias-bg-layer-2); color:var(--dsw-alias-label-primary); }
      .dsh-aw-trigger:focus-visible { outline:2px solid var(--dsw-alias-brand-primary); outline-offset:1px; }
      .dsh-aw-trigger:disabled { opacity:.45; cursor:default; }
      .dsh-aw-trigger[data-busy="true"] { color:var(--dsw-alias-brand-primary); }
      .dsh-aw-auto-dot { position:absolute; right:4px; bottom:4px; width:6px; height:6px; border-radius:50%; background:var(--dsw-alias-brand-primary); }
      .dsh-aw-panel { box-sizing:border-box; flex:none; display:flex; flex-direction:column; margin:0 auto 8px; width:100%; max-width:100%; width:calc(100% - var(--dsh-composer-side-clearance) - var(--dsh-composer-side-clearance) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset)); max-width:calc(var(--dsh-composer-card-max-width) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset) - var(--dsh-composer-dock-inset)); max-height:min(60vh, 520px); border:1px solid var(--dsw-alias-border-l1); border-radius:10px; background:var(--dsw-alias-bg-layer-1); color:var(--dsw-alias-label-primary); font-size:13px; line-height:1.45; overflow:hidden; }
      .dsh-aw-header { flex:none; display:flex; align-items:center; gap:8px; padding:8px 10px; border-bottom:1px solid var(--dsw-alias-border-l1); flex-wrap:wrap; }
      .dsh-aw-title { font-weight:600; font-size:13px; display:inline-flex; gap:6px; align-items:center; }
      .dsh-aw-spacer { flex:1 1 auto; }
      .dsh-aw-btn { border:1px solid var(--dsw-alias-border-l1); background:transparent; color:var(--dsw-alias-label-primary); border-radius:6px; padding:3px 8px; font-size:12px; line-height:1.4; cursor:pointer; font-family:inherit; }
      .dsh-aw-btn:hover { background:var(--dsw-alias-bg-layer-2); }
      .dsh-aw-btn:focus-visible { outline:2px solid var(--dsw-alias-brand-primary); outline-offset:1px; }
      .dsh-aw-btn:disabled { opacity:.5; cursor:default; }
      .dsh-aw-btn-primary { background:var(--dsw-alias-brand-primary); border-color:var(--dsw-alias-brand-primary); color:var(--dsw-alias-bg-base); }
      .dsh-aw-btn-primary:hover { background:var(--dsw-alias-brand-primary); filter:brightness(1.05); }
      .dsh-aw-btn-ghost { border-color:transparent; }
      .dsh-aw-seg { display:inline-flex; border:1px solid var(--dsw-alias-border-l1); border-radius:6px; overflow:hidden; }
      .dsh-aw-seg button { border:0; background:transparent; color:var(--dsw-alias-label-secondary); padding:3px 8px; font-size:12px; cursor:pointer; font-family:inherit; }
      .dsh-aw-seg button[aria-pressed="true"] { background:var(--dsw-alias-bg-layer-2); color:var(--dsw-alias-label-primary); font-weight:600; }
      .dsh-aw-seg button:disabled { opacity:.5; cursor:default; }
      .dsh-aw-body { flex:1 1 auto; min-height:0; overflow-y:auto; padding:10px; }
      .dsh-aw-cards { display:grid; gap:8px; }
      .dsh-aw-card { border:1px solid var(--dsw-alias-border-l1); border-radius:8px; background:var(--dsw-alias-bg-base); overflow:hidden; }
      .dsh-aw-card-head { display:flex; align-items:center; gap:8px; padding:6px 8px; border-bottom:1px solid var(--dsw-alias-border-l1); flex-wrap:wrap; }
      .dsh-aw-card-label { font-weight:600; font-size:12px; }
      .dsh-aw-card-meta { color:var(--dsw-alias-label-secondary); font-size:11px; }
      .dsh-aw-card-content { margin:0; padding:8px 10px; max-height:180px; overflow:auto; white-space:pre-wrap; word-break:break-word; font-family:inherit; font-size:12.5px; line-height:1.5; }
      .dsh-aw-status { display:flex; align-items:center; gap:8px; color:var(--dsw-alias-label-secondary); flex-wrap:wrap; }
      .dsh-aw-error { color:var(--dsw-alias-state-error-primary); }
      .dsh-aw-warn { color:var(--dsw-alias-state-warn-primary); font-size:12px; margin-bottom:6px; }
      .dsh-aw-hint { color:var(--dsw-alias-label-secondary); font-size:12px; }
      .dsh-aw-context { margin-top:8px; }
      .dsh-aw-context summary { cursor:pointer; color:var(--dsw-alias-label-secondary); font-size:12px; }
      .dsh-aw-context pre { margin:6px 0 0; padding:8px; max-height:160px; overflow:auto; background:var(--dsw-alias-bg-base); border:1px solid var(--dsw-alias-border-l1); border-radius:6px; white-space:pre-wrap; word-break:break-word; font-size:11.5px; font-family:inherit; }
      .dsh-aw-form { display:grid; gap:8px; }
      .dsh-aw-row { display:grid; grid-template-columns:140px minmax(0,1fr); gap:8px; align-items:center; }
      @media (max-width:560px) { .dsh-aw-row { grid-template-columns:1fr; } }
      .dsh-aw-row > label { color:var(--dsw-alias-label-secondary); font-size:12px; }
      .dsh-aw-input, .dsh-aw-select { width:100%; box-sizing:border-box; border:1px solid var(--dsw-alias-border-l1); background:var(--dsw-alias-bg-base); color:var(--dsw-alias-label-primary); border-radius:6px; padding:5px 7px; font-size:12.5px; font-family:inherit; }
      .dsh-aw-input:focus, .dsh-aw-select:focus { outline:2px solid var(--dsw-alias-brand-primary); outline-offset:-1px; }
      .dsh-aw-inline { display:inline-flex; align-items:center; gap:6px; flex-wrap:wrap; }
      .dsh-aw-models { display:flex; flex-wrap:wrap; gap:4px; margin-top:4px; }
      .dsh-aw-chip { border:1px solid var(--dsw-alias-border-l1); background:var(--dsw-alias-bg-base); color:var(--dsw-alias-label-primary); border-radius:999px; padding:2px 8px; font-size:11px; cursor:pointer; font-family:inherit; }
      .dsh-aw-chip:hover { background:var(--dsw-alias-bg-layer-2); }
      .dsh-aw-footer { flex:none; display:flex; align-items:center; gap:8px; padding:8px 10px; border-top:1px solid var(--dsw-alias-border-l1); flex-wrap:wrap; }
      .dsh-aw-spinner { width:12px; height:12px; border-radius:50%; border:2px solid var(--dsw-alias-border-l2); border-top-color:var(--dsw-alias-brand-primary); animation:dsh-aw-spin .8s linear infinite; display:inline-block; }
      @keyframes dsh-aw-spin { to { transform:rotate(360deg); } }
      .dsh-aw-icon { display:inline-flex; width:16px; height:16px; flex:none; }
      .dsh-aw-stepper { display:inline-flex; align-items:center; gap:4px; }
      .dsh-aw-stepper button { width:26px; height:26px; padding:0; display:inline-flex; align-items:center; justify-content:center; }
      .dsh-aw-sr { position:absolute; width:1px; height:1px; padding:0; margin:-1px; overflow:hidden; clip:rect(0 0 0 0); white-space:nowrap; border:0; }
    `;

    function SparkleIcon(props) {
      return h('span', { className: 'dsh-aw-icon', 'aria-hidden': true },
        h('svg', { viewBox: '0 0 24 24', width: props?.size ?? 16, height: props?.size ?? 16, fill: 'none', stroke: 'currentColor', strokeWidth: 1.7, strokeLinecap: 'round', strokeLinejoin: 'round' },
          h('path', { d: 'M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9L12 3z' }),
          h('path', { d: 'M19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8L19 15z' }),
        ),
      );
    }

    function defaultConfigValues() {
      return {
        provider: 'ollama', endpoint: 'http://localhost:11434', model: 'qwen3.5:9b', hasApiKey: false,
        timeoutSecs: 120, temperature: 0.7, candidateCount: 3, mode: 'dev',
        includeAgentContext: true, autoIdle: false,
      };
    }

    function defaultSession() {
      return {
        status: 'idle',
        draft: '',
        mode: '',
        candidateCount: 0,
        includeContext: null,
        candidates: [],
        context: '',
        error: '',
        errorKey: '',
        cancelled: false,
        elapsedMs: 0,
        startedAt: 0,
        provider: '',
        model: '',
        panelOpen: false,
        settingsOpen: false,
        lastTriggeredDraft: '',
        suppressedDraft: '',
        requestSeq: 0,
        autoRun: false,
      };
    }

    function createController() {
      const sessions = new Map();
      const sessionListeners = new Map();
      const configListeners = new Set();
      const inflight = new Map();
      let disposed = false;
      let config = {
        loaded: false,
        loading: false,
        saving: false,
        error: '',
        values: defaultConfigValues(),
      };

      function getConfig() {
        return { ...config, values: config.values };
      }
      function emitConfig() {
        for (const listener of [...configListeners]) listener();
      }
      function subscribeConfig(listener) {
        configListeners.add(listener);
        return () => { configListeners.delete(listener); };
      }

      function getSession(sessionId) {
        let state = sessions.get(sessionId);
        if (!state) {
          state = defaultSession();
          sessions.set(sessionId, state);
        }
        return state;
      }
      function updateSession(sessionId, patch) {
        const next = { ...getSession(sessionId), ...patch };
        sessions.set(sessionId, next);
        const listeners = sessionListeners.get(sessionId);
        if (listeners) for (const listener of [...listeners]) listener();
        return next;
      }
      function subscribeSession(sessionId, listener) {
        let set = sessionListeners.get(sessionId);
        if (!set) {
          set = new Set();
          sessionListeners.set(sessionId, set);
        }
        set.add(listener);
        return () => {
          set.delete(listener);
          if (set.size === 0) sessionListeners.delete(sessionId);
        };
      }

      async function loadConfig() {
        if (disposed || config.loading) return;
        config = { ...config, loading: true, error: '' };
        emitConfig();
        try {
          const response = await fetch(`${ROUTE_PREFIX}/config`, { cache: 'no-store' });
          const data = await response.json().catch(() => ({}));
          if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
          config = { ...config, loaded: true, loading: false, error: '', values: data.config };
        } catch (error) {
          config = { ...config, loading: false, error: error instanceof Error ? error.message : String(error) };
        }
        emitConfig();
      }

      async function saveConfig(patch) {
        config = { ...config, saving: true, error: '' };
        emitConfig();
        try {
          const response = await fetch(`${ROUTE_PREFIX}/config`, {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify(patch),
          });
          const data = await response.json().catch(() => ({}));
          if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
          config = { ...config, saving: false, loaded: true, error: '', values: data.config };
          emitConfig();
          return { ok: true };
        } catch (error) {
          config = { ...config, saving: false };
          emitConfig();
          return { ok: false, error: error instanceof Error ? error.message : String(error) };
        }
      }

      async function fetchModels(payload) {
        const response = await fetch(`${ROUTE_PREFIX}/models`, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify(payload),
        });
        const data = await response.json().catch(() => ({}));
        if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
        return Array.isArray(data.models) ? data.models : [];
      }

      function enhance(sessionId, options = {}) {
        const draft = String(options.draft ?? '');
        if (!draft.trim()) {
          updateSession(sessionId, {
            panelOpen: true, settingsOpen: false, status: 'idle', error: '', errorKey: 'draftEmpty', cancelled: false,
          });
          return;
        }
        const previous = inflight.get(sessionId);
        if (previous) previous.abort();
        const abort = new AbortController();
        inflight.set(sessionId, abort);
        const seq = getSession(sessionId).requestSeq + 1;
        const body = { draft, sessionId };
        if (options.mode) body.mode = options.mode;
        if (options.candidateCount) body.candidateCount = Number(options.candidateCount);
        if (options.includeContext !== undefined && options.includeContext !== null) {
          body.includeContext = Boolean(options.includeContext);
        }
        updateSession(sessionId, {
          requestSeq: seq,
          status: 'loading',
          draft,
          error: '',
          errorKey: '',
          cancelled: false,
          candidates: [],
          context: '',
          elapsedMs: 0,
          startedAt: Date.now(),
          panelOpen: true,
          settingsOpen: false,
          lastTriggeredDraft: draft,
          suppressedDraft: '',
          mode: options.mode ?? '',
          candidateCount: options.candidateCount ?? 0,
          includeContext: options.includeContext ?? null,
          autoRun: Boolean(options.auto),
        });
        const startedAt = Date.now();
        fetch(`${ROUTE_PREFIX}/enhance`, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify(body),
          signal: abort.signal,
        })
          .then(async response => {
            const data = await response.json().catch(() => ({}));
            if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
            return data;
          })
          .then(data => {
            if (disposed || getSession(sessionId).requestSeq !== seq) return;
            const candidates = Array.isArray(data.candidates) ? data.candidates : [];
            updateSession(sessionId, {
              status: candidates.length ? 'done' : 'error',
              candidates,
              context: typeof data.context === 'string' ? data.context : '',
              elapsedMs: Number(data.elapsedMs) || Date.now() - startedAt,
              provider: data.provider || '',
              model: data.model || '',
              mode: data.mode || options.mode || '',
              candidateCount: data.candidateCount || options.candidateCount || 0,
              error: '',
              errorKey: candidates.length ? '' : 'emptyCandidates',
              autoRun: false,
            });
            if (inflight.get(sessionId) === abort) inflight.delete(sessionId);
          })
          .catch(error => {
            if (disposed || error?.name === 'AbortError') return;
            if (getSession(sessionId).requestSeq !== seq) return;
            updateSession(sessionId, {
              status: 'error',
              error: error instanceof Error ? error.message : String(error),
              errorKey: '',
              elapsedMs: Date.now() - startedAt,
              autoRun: false,
            });
            if (inflight.get(sessionId) === abort) inflight.delete(sessionId);
          });
      }

      function enhanceWithDefaults(sessionId, draft) {
        const state = getSession(sessionId);
        const values = config.values;
        enhance(sessionId, {
          draft,
          mode: state.mode || values.mode,
          candidateCount: state.candidateCount || values.candidateCount,
          includeContext: state.includeContext === null ? values.includeAgentContext : state.includeContext,
          auto: false,
        });
      }

      function cancel(sessionId) {
        const abort = inflight.get(sessionId);
        if (abort) {
          inflight.delete(sessionId);
          abort.abort();
        }
        const state = getSession(sessionId);
        if (state.status === 'loading') {
          updateSession(sessionId, {
            status: 'idle',
            cancelled: true,
            error: '',
            errorKey: '',
            requestSeq: state.requestSeq + 1,
            autoRun: false,
          });
        }
      }

      function setSessionOption(sessionId, patch) {
        updateSession(sessionId, patch);
      }
      function openPanel(sessionId) {
        updateSession(sessionId, { panelOpen: true });
      }
      function closePanel(sessionId) {
        if (getSession(sessionId).status === 'loading') cancel(sessionId);
        updateSession(sessionId, { panelOpen: false, settingsOpen: false });
      }
      function openSettings(sessionId) {
        updateSession(sessionId, { panelOpen: true, settingsOpen: true });
        if (!config.loaded && !config.loading) void loadConfig();
      }
      function closeSettings(sessionId) {
        updateSession(sessionId, { settingsOpen: false });
      }
      function applyCandidate(sessionId, content) {
        updateSession(sessionId, {
          status: 'idle',
          candidates: [],
          context: '',
          panelOpen: false,
          settingsOpen: false,
          suppressedDraft: content,
          lastTriggeredDraft: content,
          error: '',
          errorKey: '',
          cancelled: false,
          autoRun: false,
        });
      }

      function dispose() {
        disposed = true;
        for (const abort of inflight.values()) {
          try { abort.abort(); } catch { /* already aborted */ }
        }
        inflight.clear();
        configListeners.clear();
        sessionListeners.clear();
      }

      return {
        getConfig,
        subscribeConfig,
        getSession,
        subscribeSession,
        loadConfig,
        saveConfig,
        fetchModels,
        enhance,
        enhanceWithDefaults,
        cancel,
        setSessionOption,
        openPanel,
        closePanel,
        openSettings,
        closeSettings,
        applyCandidate,
        dispose,
      };
    }

    function useSessionState(controller, sessionId) {
      const [state, setState] = useState(() => controller.getSession(sessionId));
      useEffect(() => {
        setState(controller.getSession(sessionId));
        return controller.subscribeSession(sessionId, () => setState(controller.getSession(sessionId)));
      }, [controller, sessionId]);
      return state;
    }

    function useConfigState(controller) {
      const [state, setState] = useState(() => controller.getConfig());
      useEffect(() => {
        setState(controller.getConfig());
        return controller.subscribeConfig(() => setState(controller.getConfig()));
      }, [controller]);
      return state;
    }

    function errorText(state, t) {
      if (state.errorKey) return t(state.errorKey);
      const raw = String(state.error || '');
      if (!raw) return '';
      const lower = raw.toLowerCase();
      if (lower.includes('timed out') || lower.includes('timeout')) return t('errTimeout');
      if (lower.includes('http 401') || lower.includes('http 403') || lower.includes('unauthorized') || lower.includes('authentication')) {
        return t('errAuth');
      }
      if (lower.includes('fetch failed') || lower.includes('econnrefused') || lower.includes('enotfound') || lower.includes('network')) {
        return t('errUnreachable');
      }
      if ((lower.includes('http 404') || lower.includes('not found')) && lower.includes('model')) return t('errModel');
      return t('errGeneric');
    }

    function EnhanceTrigger(props) {
      const { sessionId, useInput, controller, t } = props;
      const input = useInput(state => state) ?? { draft: '', phase: 'plain' };
      const session = useSessionState(controller, sessionId);
      const cfg = useConfigState(controller);
      const busy = session.status === 'loading';
      const autoOn = Boolean(cfg.values.autoIdle);
      const blocked = input.phase !== 'plain' && !busy;
      const empty = !String(input.draft ?? '').trim();
      const onClick = useCallback(() => {
        if (busy) {
          controller.openPanel(sessionId);
          return;
        }
        if (!String(input.draft ?? '').trim()) {
          controller.openSettings(sessionId);
          return;
        }
        controller.enhanceWithDefaults(sessionId, input.draft ?? '');
      }, [busy, controller, input.draft, sessionId]);
      const title = empty && !busy
        ? `${t('trigger')} — ${t('triggerEmptyHint')}`
        : autoOn
          ? `${t('triggerHint')} · ${t('autoOnHint')}`
          : t('triggerHint');
      return h(React.Fragment, null,
        h('style', null, STYLE),
        h('button', {
          type: 'button',
          className: 'dsh-aw-trigger',
          'data-dsh-agent-wrapper': 'trigger',
          'data-busy': busy ? 'true' : 'false',
          'aria-label': t('trigger'),
          title,
          disabled: blocked,
          onClick,
        },
          busy ? h('span', { className: 'dsh-aw-spinner', 'aria-hidden': true }) : h(SparkleIcon, { size: 18 }),
          autoOn && !busy ? h('span', { className: 'dsh-aw-auto-dot', 'aria-hidden': true }) : null,
        ),
      );
    }

    function ModeSelector(props) {
      const { value, onChange, disabled, t } = props;
      const modes = [
        ['dev', t('modeDev')],
        ['image', t('modeImage')],
        ['general', t('modeGeneral')],
      ];
      return h('div', { className: 'dsh-aw-seg', role: 'group', 'aria-label': t('mode') },
        modes.map(([key, label]) => h('button', {
          key,
          type: 'button',
          'aria-pressed': value === key ? 'true' : 'false',
          disabled,
          onClick: () => onChange(key),
        }, label)));
    }

    function CandidateCard(props) {
      const { candidate, index, t, onUse, onCopy, copyState, disabled, pendingConfirm } = props;
      const content = String(candidate.content ?? '');
      const label = String(candidate.label ?? '');
      const copied = copyState && copyState.index === index ? copyState : null;
      return h('article', { className: 'dsh-aw-card', 'data-dsh-agent-wrapper': 'candidate' },
        h('div', { className: 'dsh-aw-card-head' },
          h('span', { className: 'dsh-aw-card-label' }, `${index + 1}. `, label),
          h('span', { className: 'dsh-aw-card-meta' }, t('chars', { count: content.length })),
          h('span', { className: 'dsh-aw-spacer' }),
          h('button', {
            type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost',
            'aria-label': `${t('copy')} ${index + 1}. ${label}`,
            onClick: () => onCopy(content),
          }, copied ? t(copied.ok ? 'copied' : 'copyFailed') : t('copy')),
          h('button', {
            type: 'button', className: 'dsh-aw-btn dsh-aw-btn-primary',
            'aria-label': `${pendingConfirm ? t('confirmUse') : t('use')} ${index + 1}. ${label}`,
            disabled: Boolean(disabled),
            onClick: () => onUse(content),
          }, pendingConfirm ? t('confirmUse') : t('use')),
        ),
        h('pre', { className: 'dsh-aw-card-content' }, content),
        copied ? h('span', { className: 'dsh-aw-sr', role: 'status' }, t(copied.ok ? 'copied' : 'copyFailed')) : null,
      );
    }

    function SettingsForm(props) {
      const { controller, cfg, t, onDone } = props;
      const [form, setForm] = useState(null);
      const [models, setModels] = useState([]);
      const [modelsStatus, setModelsStatus] = useState('idle');
      const [modelsError, setModelsError] = useState('');
      const [saveStatus, setSaveStatus] = useState('idle');
      const [saveError, setSaveError] = useState('');
      const [notice, setNotice] = useState('');

      useEffect(() => {
        if (!cfg.loaded) return;
        setForm({
          provider: cfg.values.provider,
          endpoint: cfg.values.endpoint,
          model: cfg.values.model,
          apiKey: '',
          timeoutSecs: String(cfg.values.timeoutSecs),
          temperature: String(cfg.values.temperature),
          candidateCount: String(cfg.values.candidateCount),
          mode: cfg.values.mode,
          includeAgentContext: cfg.values.includeAgentContext,
          autoIdle: cfg.values.autoIdle,
        });
      }, [cfg.loaded]);

      useEffect(() => {
        if (!notice) return undefined;
        const timer = setTimeout(() => setNotice(''), 2200);
        return () => clearTimeout(timer);
      }, [notice]);

      if (cfg.loading || (!cfg.loaded && cfg.error)) {
        if (cfg.loading) {
          return h('div', { className: 'dsh-aw-form' },
            h('div', { className: 'dsh-aw-status', role: 'status' }, h('span', { className: 'dsh-aw-spinner' }), t('fetching')),
            h('div', { className: 'dsh-aw-inline' },
              h('button', { type: 'button', className: 'dsh-aw-btn', disabled: true }, t('retry')),
              h('button', { type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost', onClick: onDone }, t('back')),
            ),
          );
        }
        return h('div', { className: 'dsh-aw-form' },
          h('div', { className: 'dsh-aw-status dsh-aw-error', role: 'alert' }, t('loadFailed'), ': ', cfg.error),
          h('div', { className: 'dsh-aw-inline' },
            h('button', { type: 'button', className: 'dsh-aw-btn', onClick: () => { void controller.loadConfig(); } }, t('retry')),
            h('button', { type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost', onClick: onDone }, t('back')),
          ),
        );
      }
      if (!cfg.loaded) {
        return h('div', { className: 'dsh-aw-status', role: 'status' }, h('span', { className: 'dsh-aw-spinner' }), t('fetching'));
      }
      if (!form) {
        return h('div', { className: 'dsh-aw-status', role: 'status' }, h('span', { className: 'dsh-aw-spinner' }), t('fetching'));
      }

      const update = (field, value) => {
        setForm(previous => ({ ...previous, [field]: value }));
        setNotice('');
        setSaveError('');
        setSaveStatus('idle');
      };
      const inputRow = (field, label, type, extra) => h('div', { className: 'dsh-aw-row' },
        h('label', { htmlFor: `dsh-aw-${field}` }, label),
        h('input', {
          id: `dsh-aw-${field}`, className: 'dsh-aw-input', type: type || 'text',
          value: form[field], onChange: event => update(field, event.target.value), ...extra,
        }),
      );

      const listModels = async () => {
        setModelsStatus('loading');
        setModelsError('');
        try {
          const payload = { provider: form.provider, endpoint: form.endpoint.trim() };
          if (form.apiKey.trim()) payload.apiKey = form.apiKey.trim();
          const found = await controller.fetchModels(payload);
          setModels(found);
          setModelsStatus('done');
        } catch (error) {
          setModelsStatus('error');
          setModelsError(error instanceof Error ? error.message : String(error));
        }
      };

      const save = async () => {
        setSaveStatus('saving');
        setSaveError('');
        const patch = {
          provider: form.provider,
          endpoint: form.endpoint.trim(),
          model: form.model.trim(),
          timeoutSecs: Number(form.timeoutSecs),
          temperature: Number(form.temperature),
          candidateCount: Number(form.candidateCount),
          mode: form.mode,
          includeAgentContext: Boolean(form.includeAgentContext),
          autoIdle: Boolean(form.autoIdle),
        };
        if (form.apiKey.trim()) patch.apiKey = form.apiKey.trim();
        const result = await controller.saveConfig(patch);
        if (result.ok) {
          setSaveStatus('done');
          setNotice(t('saved'));
          setForm(previous => ({ ...previous, apiKey: '' }));
        } else {
          setSaveStatus('error');
          setSaveError(result.error);
        }
      };

      const clearKey = async () => {
        setSaveStatus('saving');
        setSaveError('');
        const result = await controller.saveConfig({ apiKey: '' });
        if (result.ok) {
          setSaveStatus('done');
          setNotice(t('keyCleared'));
          setForm(previous => ({ ...previous, apiKey: '' }));
        } else {
          setSaveStatus('error');
          setSaveError(result.error);
        }
      };

      const apiKeyPlaceholder = cfg.values.hasApiKey ? t('apiKeyStored') : t('apiKeyPlaceholder');

      return h('div', { className: 'dsh-aw-form' },
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-provider' }, t('provider')),
          h('select', {
            id: 'dsh-aw-provider', className: 'dsh-aw-select', value: form.provider,
            onChange: event => update('provider', event.target.value),
          },
            h('option', { value: 'ollama' }, t('providerOllama')),
            h('option', { value: 'openai' }, t('providerOpenAi')),
          ),
        ),
        inputRow('endpoint', t('endpoint'), 'text', { placeholder: 'http://localhost:11434', spellCheck: false }),
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-model' }, t('model')),
          h('div', null,
            h('div', { className: 'dsh-aw-inline', style: { alignItems: 'stretch' } },
              h('input', {
                id: 'dsh-aw-model', className: 'dsh-aw-input', type: 'text', value: form.model,
                onChange: event => update('model', event.target.value), spellCheck: false,
                style: { flex: '1 1 160px' },
              }),
              h('button', {
                type: 'button', className: 'dsh-aw-btn',
                disabled: modelsStatus === 'loading',
                onClick: () => { void listModels(); },
              }, modelsStatus === 'loading' ? t('fetching') : t('fetchModels')),
            ),
            modelsStatus === 'done' ? h('div', { className: 'dsh-aw-hint', style: { marginTop: '4px' } }, t('modelsFound', { count: models.length })) : null,
            modelsStatus === 'error' ? h('div', { className: 'dsh-aw-hint dsh-aw-error', style: { marginTop: '4px' }, role: 'alert' }, t('modelsFailed'), ': ', modelsError) : null,
            models.length > 0 ? h('div', { className: 'dsh-aw-models' },
              models.slice(0, 40).map(name => h('button', {
                key: name, type: 'button', className: 'dsh-aw-chip',
                'aria-pressed': form.model === name ? 'true' : 'false',
                onClick: () => update('model', name),
              }, name)),
            ) : null,
          ),
        ),
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-apiKey' }, t('apiKey')),
          h('div', { className: 'dsh-aw-inline', style: { alignItems: 'stretch' } },
            h('input', {
              id: 'dsh-aw-apiKey', className: 'dsh-aw-input', type: 'password',
              value: form.apiKey, placeholder: apiKeyPlaceholder, autoComplete: 'off',
              onChange: event => update('apiKey', event.target.value),
              style: { flex: '1 1 160px' },
            }),
            cfg.values.hasApiKey
              ? h('button', {
                type: 'button', className: 'dsh-aw-btn',
                disabled: cfg.saving || saveStatus === 'saving',
                onClick: () => { void clearKey(); },
              }, t('clearKey'))
              : null,
          ),
        ),
        inputRow('timeoutSecs', t('timeoutSecs'), 'number', { min: 1, max: 3600 }),
        inputRow('temperature', t('temperature'), 'number', { min: 0, max: 2, step: 0.1 }),
        inputRow('candidateCount', t('defaultCount'), 'number', { min: 1, max: 9 }),
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-default-mode' }, t('defaultMode')),
          h(ModeSelector, {
            value: form.mode, disabled: false, t,
            onChange: value => update('mode', value),
          }),
        ),
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-include-context' }, t('includeContext')),
          h('div', { className: 'dsh-aw-inline' },
            h('input', {
              id: 'dsh-aw-include-context', type: 'checkbox',
              'aria-describedby': 'dsh-aw-include-context-hint',
              checked: Boolean(form.includeAgentContext),
              onChange: event => update('includeAgentContext', event.target.checked),
            }),
            h('span', { id: 'dsh-aw-include-context-hint', className: 'dsh-aw-hint' }, t('includeContextHint')),
          ),
        ),
        h('div', { className: 'dsh-aw-row' },
          h('label', { htmlFor: 'dsh-aw-auto-idle' }, t('autoIdle')),
          h('div', null,
            h('div', { className: 'dsh-aw-inline' },
              h('input', {
                id: 'dsh-aw-auto-idle', type: 'checkbox',
                'aria-describedby': 'dsh-aw-auto-idle-hint',
                checked: Boolean(form.autoIdle),
                onChange: event => update('autoIdle', event.target.checked),
              }),
              h('span', { id: 'dsh-aw-auto-idle-hint', className: 'dsh-aw-hint' }, t('autoIdleHint')),
            ),
          ),
        ),
        h('div', { className: 'dsh-aw-hint' }, t('settingsNote')),
        h('div', { className: 'dsh-aw-inline' },
          h('button', {
            type: 'button', className: 'dsh-aw-btn dsh-aw-btn-primary',
            disabled: cfg.saving || saveStatus === 'saving',
            onClick: () => { void save(); },
          }, cfg.saving || saveStatus === 'saving' ? t('saving') : t('save')),
          h('button', { type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost', onClick: onDone }, t('back')),
          notice ? h('span', { className: 'dsh-aw-hint', role: 'status' }, notice) : null,
          saveStatus === 'error' ? h('span', { className: 'dsh-aw-hint dsh-aw-error', role: 'alert' }, t('saveFailed'), ': ', saveError) : null,
        ),
      );
    }

    function EnhancerDock(props) {
      const { sessionId, useInput, inputActions, controller, t } = props;
      const input = useInput(state => state) ?? { draft: '', phase: 'plain' };
      const session = useSessionState(controller, sessionId);
      const cfg = useConfigState(controller);
      const [copyState, setCopyState] = useState(null);
      const [confirmUse, setConfirmUse] = useState(-1);
      const [now, setNow] = useState(() => Date.now());
      const copyTimer = useRef(null);
      const confirmTimer = useRef(null);
      const locked = input.phase !== 'plain';
      const draftChanged = session.status === 'done' && session.draft !== String(input.draft ?? '');
      const hasReferences = Array.isArray(input.occurrences) && input.occurrences.length > 0;

      useEffect(() => {
        return () => {
          if (copyTimer.current) clearTimeout(copyTimer.current);
          if (confirmTimer.current) clearTimeout(confirmTimer.current);
        };
      }, []);

      useEffect(() => {
        setConfirmUse(-1);
      }, [input.draft]);

      useEffect(() => {
        if (!cfg.loaded && !cfg.loading) void controller.loadConfig();
      }, [controller, cfg.loaded, cfg.loading]);

      useEffect(() => {
        if (session.status !== 'loading') return undefined;
        setNow(Date.now());
        const timer = setInterval(() => setNow(Date.now()), 300);
        return () => clearInterval(timer);
      }, [session.status]);

      // Optional idle enhancement: after the draft stops changing for 1.5 s.
      useEffect(() => {
        if (!cfg.values.autoIdle) return undefined;
        if (session.settingsOpen || input.phase !== 'plain') return undefined;
        const draft = input.draft ?? '';
        if (!draft.trim()) return undefined;
        if (session.status === 'loading') return undefined;
        if (draft === session.lastTriggeredDraft || draft === session.suppressedDraft) return undefined;
        const timer = setTimeout(() => {
          const current = controller.getSession(sessionId);
          if (current.status === 'loading') return;
          const values = controller.getConfig().values;
          if (!values.autoIdle || !String(input.draft ?? '').trim()) return;
          controller.enhance(sessionId, {
            draft: input.draft,
            mode: current.mode || values.mode,
            candidateCount: current.candidateCount || values.candidateCount,
            includeContext: current.includeContext === null ? values.includeAgentContext : current.includeContext,
            auto: true,
          });
        }, 1500);
        return () => clearTimeout(timer);
      }, [controller, sessionId, input.draft, input.phase, session.status, session.settingsOpen, session.lastTriggeredDraft, session.suppressedDraft, cfg.values.autoIdle]);

      const values = cfg.values;
      const effectiveMode = session.mode || values.mode;
      const effectiveCount = session.candidateCount || values.candidateCount;
      const effectiveContext = session.includeContext === null ? values.includeAgentContext : session.includeContext;
      const visible = session.panelOpen || session.settingsOpen;

      const onCopy = useCallback((index, text) => {
        const clipboard = typeof navigator !== 'undefined' ? navigator.clipboard : undefined;
        if (!clipboard || typeof clipboard.writeText !== 'function') {
          setCopyState({ index, ok: false });
        } else {
          clipboard.writeText(text).then(
            () => setCopyState({ index, ok: true }),
            () => setCopyState({ index, ok: false }),
          );
        }
        if (copyTimer.current) clearTimeout(copyTimer.current);
        copyTimer.current = setTimeout(() => setCopyState(null), 1800);
      }, []);

      const onUse = useCallback((index, content) => {
        if (locked) return;
        if (draftChanged && confirmUse !== index) {
          setConfirmUse(index);
          if (confirmTimer.current) clearTimeout(confirmTimer.current);
          confirmTimer.current = setTimeout(() => setConfirmUse(-1), 3000);
          return;
        }
        inputActions.setDraft(content);
        if (typeof inputActions.focus === 'function') inputActions.focus();
        controller.applyCandidate(sessionId, content);
        setConfirmUse(-1);
      }, [locked, draftChanged, confirmUse, controller, inputActions, sessionId]);

      if (!visible) return null;

      const elapsedSeconds = session.status === 'loading'
        ? Math.max(0, Math.floor((now - (session.startedAt || now)) / 1000))
        : Math.max(0, Math.round((session.elapsedMs || 0) / 1000));
      const busy = session.status === 'loading';

      let body;
      if (session.settingsOpen) {
        body = h('div', { className: 'dsh-aw-body' },
          h(SettingsForm, { controller, cfg, t, onDone: () => controller.closeSettings(sessionId) }),
        );
      } else {
        const message = errorText(session, t);
        body = h('div', { className: 'dsh-aw-body' },
          busy ? h('div', { className: 'dsh-aw-status' },
            h('span', { className: 'dsh-aw-spinner', 'aria-hidden': true }),
            h('span', { role: 'status', 'aria-live': 'polite' }, t('generating')),
            h('span', { className: 'dsh-aw-hint', 'aria-hidden': 'true' }, t('elapsed', { seconds: elapsedSeconds })),
            session.autoRun ? h('span', { className: 'dsh-aw-card-meta' }, t('autoTag')) : null,
            h('span', { className: 'dsh-aw-spacer' }),
            h('button', { type: 'button', className: 'dsh-aw-btn', onClick: () => controller.cancel(sessionId) }, t('cancel')),
          ) : null,
          message ? h('div', { role: 'alert' },
            h('div', { className: 'dsh-aw-status dsh-aw-error' }, message),
            session.error && !session.errorKey
              ? h('details', { className: 'dsh-aw-context' },
                h('summary', null, t('technicalDetails')),
                h('pre', null, session.error),
              )
              : null,
          ) : null,
          !busy && session.cancelled ? h('div', { className: 'dsh-aw-status', role: 'status' }, t('cancelled')) : null,
          !busy && session.status === 'done' ? h('div', null,
            draftChanged ? h('div', { className: 'dsh-aw-warn', role: 'status' }, t('draftChanged')) : null,
            hasReferences ? h('div', { className: 'dsh-aw-warn' }, t('referencesLost')) : null,
            h('div', { className: 'dsh-aw-hint', style: { marginBottom: '6px' } }, t('candidateHint')),
            h('div', { className: 'dsh-aw-cards' },
              session.candidates.map((candidate, index) => h(CandidateCard, {
                key: index, index, candidate, t,
                disabled: locked,
                pendingConfirm: draftChanged && confirmUse === index,
                onUse: content => onUse(index, content),
                onCopy: text => onCopy(index, text),
                copyState,
              })),
            ),
            h('details', { className: 'dsh-aw-context' },
              h('summary', null, t('contextSent'), session.context ? ` · ${t('contextChars', { count: session.context.length })}` : ` — ${t('contextNone')}`),
              session.context ? h('pre', null, session.context) : null,
            ),
          ) : null,
        );
      }

      const footer = session.settingsOpen ? null : h('div', { className: 'dsh-aw-footer' },
        h('span', { className: 'dsh-aw-hint' },
          session.status === 'done' && session.model ? `${session.provider} · ${session.model}` : ''),
        h('span', { className: 'dsh-aw-spacer' }),
        !busy && (session.status === 'done' || session.status === 'error' || session.cancelled)
          ? h('button', {
            type: 'button', className: 'dsh-aw-btn',
            disabled: locked,
            onClick: () => { if (!locked) controller.enhanceWithDefaults(sessionId, input.draft ?? ''); },
          }, session.status === 'error' ? t('retry') : t('regenerate'))
          : null,
        h('button', { type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost', onClick: () => controller.closePanel(sessionId) }, t('close')),
      );

      return h('div', { className: 'dsh-aw-panel', 'data-dsh-agent-wrapper': 'panel' },
        h('style', null, STYLE),
        h('div', { className: 'dsh-aw-header' },
          h('span', { className: 'dsh-aw-title' }, h(SparkleIcon, { size: 15 }), session.settingsOpen ? t('settingsTitle') : t('title')),
          session.settingsOpen
            ? null
            : h(React.Fragment, null,
              h(ModeSelector, {
                value: effectiveMode, disabled: busy, t,
                onChange: value => controller.setSessionOption(sessionId, { mode: value }),
              }),
              h('span', { className: 'dsh-aw-stepper' },
                h('span', { className: 'dsh-aw-hint' }, t('count')),
                h('button', {
                  type: 'button', className: 'dsh-aw-btn', 'aria-label': `${t('count')} -1`, disabled: busy || effectiveCount <= 1,
                  onClick: () => controller.setSessionOption(sessionId, { candidateCount: Math.max(1, effectiveCount - 1) }),
                }, '−'),
                h('span', { className: 'dsh-aw-card-meta', 'aria-live': 'polite' }, effectiveCount),
                h('button', {
                  type: 'button', className: 'dsh-aw-btn', 'aria-label': `${t('count')} +1`, disabled: busy || effectiveCount >= 9,
                  onClick: () => controller.setSessionOption(sessionId, { candidateCount: Math.min(9, effectiveCount + 1) }),
                }, '+'),
              ),
              h('label', { className: 'dsh-aw-inline', title: t('includeContext') },
                h('input', {
                  type: 'checkbox', checked: Boolean(effectiveContext), disabled: busy,
                  onChange: event => controller.setSessionOption(sessionId, { includeContext: event.target.checked }),
                }),
                h('span', { className: 'dsh-aw-hint' }, t('includeContext')),
              ),
              h('button', {
                type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost',
                onClick: () => controller.openSettings(sessionId),
              }, t('settings')),
            ),
          h('span', { className: 'dsh-aw-spacer' }),
          h('button', {
            type: 'button', className: 'dsh-aw-btn dsh-aw-btn-ghost',
            onClick: () => (session.settingsOpen ? controller.closeSettings(sessionId) : controller.closePanel(sessionId)),
          }, session.settingsOpen ? t('back') : t('close')),
        ),
        body,
        footer,
      );
    }

    return {
      inject: ['slots', 'locale'],
      apply(ctx) {
        const controller = createController();
        ctx.effect(() => () => controller.dispose());
        ctx.effect(() => ctx.locale.register(NS, { zh, en }));
        const injected = { controller };
        ctx.slots.inject('conversation.input.right', () => ctx.slots.register({
          name: 'conversation.input.right',
          id: 'dsh-agent-wrapper-enhance',
          order: 40,
          locale: NS,
          inject: () => injected,
        }, EnhanceTrigger));
        ctx.slots.inject('conversation.input.dock', () => ctx.slots.register({
          name: 'conversation.input.dock',
          id: 'dsh-agent-wrapper-panel',
          order: 30,
          locale: NS,
          inject: () => injected,
        }, EnhancerDock));
      },
    };
  },
});
