(() => {
  'use strict';

  const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
  const currentWindow = () => window.__TAURI__.window.getCurrentWindow();

  const I18N = {
    zh: {
      appTitle: '设置',
      groupGeneral: '通用',
      groupAdvanced: '高级',
      shortcut: '全局快捷键',
      shortcutUnset: '未设置',
      shortcutRecording: '按下快捷键…',
      shortcutInvalid: '需搭配 Ctrl、Alt 或 Shift',
      shortcutTaken: '快捷键已被占用',
      shortcutUnsupported: '不支持该按键',
      clear: '清除',
      autostart: '开机自启',
      language: '界面语言',
      targetUrl: '目标网址',
      urlReset: '恢复默认网址',
      urlInvalid: '请输入有效网址',
      restore: '恢复默认',
      restored: '已恢复默认设置',
      saveFailed: '保存失败',
      close: '关闭',
    },
    en: {
      appTitle: 'Settings',
      groupGeneral: 'General',
      groupAdvanced: 'Advanced',
      shortcut: 'Global shortcut',
      shortcutUnset: 'Not set',
      shortcutRecording: 'Press shortcut…',
      shortcutInvalid: 'Combine with Ctrl, Alt, or Shift',
      shortcutTaken: 'Shortcut already in use',
      shortcutUnsupported: 'Unsupported key',
      clear: 'Clear',
      autostart: 'Launch at login',
      language: 'Language',
      targetUrl: 'Target URL',
      urlReset: 'Reset URL',
      urlInvalid: 'Enter a valid URL',
      restore: 'Restore defaults',
      restored: 'Defaults restored',
      saveFailed: "Couldn't save",
      close: 'Close',
    },
  };

  let state = {
    url: '',
    defaultUrl: '',
    hotkey: null,
    autostart: false,
    language: 'zh',
    version: '',
  };
  let recording = false;
  let toastTimer = 0;

  const $ = (id) => document.getElementById(id);

  const el = {
    header: document.querySelector('.header'),
    content: document.querySelector('.content'),
    footer: document.querySelector('.footer'),
    titlebar: $('titlebar'),
    closeBtn: $('closeBtn'),
    langBtns: Array.from(document.querySelectorAll('.segment[data-lang]')),
    hotkeyBtn: $('hotkeyBtn'),
    hotkeyClear: $('hotkeyClear'),
    hotkeyError: $('hotkeyError'),
    autostartSwitch: $('autostartSwitch'),
    urlInput: $('urlInput'),
    urlReset: $('urlReset'),
    urlError: $('urlError'),
    restoreBtn: $('restoreBtn'),
    version: $('version'),
    toast: $('toast'),
  };

  function dict() {
    return I18N[state.language] || I18N.zh;
  }

  function normalize(dto) {
    const defaultUrl = dto.defaultUrl || '';
    return {
      url: dto.url || defaultUrl,
      defaultUrl,
      hotkey: dto.hotkey || null,
      autostart: Boolean(dto.autostart),
      language: dto.language === 'en' ? 'en' : 'zh',
      version: dto.version || '',
    };
  }

  function applyDto(dto) {
    state = normalize(dto);
    return state;
  }

  function showToast(message) {
    el.toast.textContent = message;
    el.toast.classList.add('show');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => el.toast.classList.remove('show'), 2200);
  }

  function fitWindow() {
    try {
      const style = window.getComputedStyle(el.content);
      const groups = Array.from(el.content.children).filter((node) => !node.hidden);
      const gap = parseFloat(style.rowGap) || 0;
      const padding = (parseFloat(style.paddingTop) || 0) + (parseFloat(style.paddingBottom) || 0);
      const groupsHeight = groups.reduce(
        (sum, group) => sum + group.getBoundingClientRect().height,
        0,
      );
      const chrome = el.header.getBoundingClientRect().height + el.footer.getBoundingClientRect().height;
      const height = Math.ceil(chrome + padding + groupsHeight + gap * Math.max(0, groups.length - 1)) + 2;
      const result = invoke('fit_settings_window', {
        height,
        scale: window.devicePixelRatio || 1,
      });
      if (result && typeof result.catch === 'function') result.catch(() => {});
    } catch (_) {}
  }

  function setError(node, message) {
    node.hidden = !message;
    node.textContent = message || '';
    fitWindow();
  }

  function applyLanguage() {
    const d = dict();
    document.documentElement.lang = state.language === 'zh' ? 'zh-CN' : 'en';
    document.title = d.appTitle;

    document.querySelectorAll('[data-i18n]').forEach((node) => {
      const key = node.getAttribute('data-i18n');
      if (d[key]) node.textContent = d[key];
    });
    document.querySelectorAll('[data-i18n-title]').forEach((node) => {
      const key = node.getAttribute('data-i18n-title');
      if (d[key]) {
        node.title = d[key];
        node.setAttribute('aria-label', d[key]);
      }
    });

    el.langBtns.forEach((btn) => {
      const active = btn.dataset.lang === state.language;
      btn.classList.toggle('active', active);
      btn.setAttribute('aria-pressed', String(active));
    });

    el.hotkeyBtn.setAttribute('aria-label', d.shortcut);
    el.urlInput.placeholder = state.defaultUrl;
  }

  function renderHotkey() {
    const d = dict();
    el.hotkeyBtn.classList.toggle('recording', recording);
    el.hotkeyBtn.classList.toggle('unset', !recording && !state.hotkey);
    if (recording) {
      el.hotkeyBtn.textContent = d.shortcutRecording;
    } else if (state.hotkey) {
      el.hotkeyBtn.textContent = state.hotkey.split('+').join(' + ');
    } else {
      el.hotkeyBtn.textContent = d.shortcutUnset;
    }
    el.hotkeyClear.hidden = recording || !state.hotkey;
  }

  function renderAutostart() {
    el.autostartSwitch.setAttribute('aria-checked', String(state.autostart));
  }

  function renderUrl() {
    el.urlInput.value = state.url;
  }

  function renderAll() {
    applyLanguage();
    renderHotkey();
    renderAutostart();
    renderUrl();
    el.version.textContent = state.version ? `v${state.version}` : '';
    document.body.classList.add('ready');
    fitWindow();
  }

  function swallowKey(event) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
  }

  function codeToKey(code) {
    if (/^Key[A-Z]$/.test(code)) return code.slice(3);
    if (/^Digit[0-9]$/.test(code)) return code.slice(5);
    if (/^F([1-9]|1[0-2])$/.test(code)) return code;
    return { Space: 'Space', Enter: 'Enter', Tab: 'Tab', Backquote: '`', Minus: '-', Equal: '=' }[code] || null;
  }

  function isModifierCode(code) {
    return /^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/.test(code);
  }

  function recordingListeners(active) {
    const method = active ? 'addEventListener' : 'removeEventListener';
    window[method]('keydown', onRecordKeyDown, true);
    window[method]('keyup', swallowKey, true);
    window[method]('blur', cancelRecording);
  }

  function startRecording() {
    if (recording) return;
    recording = true;
    setError(el.hotkeyError, '');
    renderHotkey();
    recordingListeners(true);
  }

  function stopRecording() {
    if (!recording) return;
    recording = false;
    recordingListeners(false);
    renderHotkey();
  }

  function cancelRecording() {
    stopRecording();
  }

  function hotkeyErrorMessage(code) {
    const d = dict();
    const text = String(code || '');
    if (text.includes('unavailable')) return d.shortcutTaken;
    if (text.includes('invalid')) return d.shortcutInvalid;
    return d.saveFailed;
  }

  function submitHotkey(accelerator) {
    recordingListeners(false);
    recording = false;
    invoke('set_hotkey', { accelerator })
      .then((dto) => {
        applyDto(dto);
        setError(el.hotkeyError, '');
        renderHotkey();
      })
      .catch((err) => {
        renderHotkey();
        setError(el.hotkeyError, hotkeyErrorMessage(err));
      });
  }

  function onRecordKeyDown(event) {
    if (!recording) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelRecording();
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat || isModifierCode(event.code)) return;

    const key = codeToKey(event.code);
    if (!key) {
      setError(el.hotkeyError, dict().shortcutUnsupported);
      return;
    }
    const mods = [
      event.ctrlKey && 'Ctrl',
      event.altKey && 'Alt',
      event.shiftKey && 'Shift',
    ].filter(Boolean);
    if (mods.length === 0) {
      if (/^F([1-9]|1[0-2])$/.test(key)) {
        submitHotkey(key);
      } else {
        setError(el.hotkeyError, dict().shortcutInvalid);
      }
      return;
    }
    submitHotkey([...mods, key].join('+'));
  }

  function commitUrl() {
    const raw = el.urlInput.value.trim();
    if (raw === state.url) {
      setError(el.urlError, '');
      el.urlInput.classList.remove('invalid');
      return;
    }
    invoke('set_url', { url: raw })
      .then((dto) => {
        applyDto(dto);
        el.urlInput.value = state.url;
        el.urlInput.classList.remove('invalid');
        setError(el.urlError, '');
      })
      .catch((err) => {
        const invalid = String(err).includes('invalid_url');
        el.urlInput.classList.toggle('invalid', invalid);
        setError(el.urlError, invalid ? dict().urlInvalid : dict().saveFailed);
      });
  }

  function bindEvents() {
    el.closeBtn.addEventListener('click', () => {
      try {
        currentWindow().close();
      } catch (_) {}
    });

    el.titlebar.addEventListener('mousedown', (event) => {
      if (event.button !== 0 || event.target.closest('button')) return;
      try {
        currentWindow().startDragging();
      } catch (_) {}
    });

    el.langBtns.forEach((btn) => {
      btn.addEventListener('click', () => {
        const language = btn.dataset.lang;
        if (language === state.language) return;
        invoke('set_language', { language })
          .then((dto) => {
            applyDto(dto);
            renderAll();
          })
          .catch(() => showToast(dict().saveFailed));
      });
    });

    el.hotkeyBtn.addEventListener('click', () => {
      if (!recording) startRecording();
    });

    el.hotkeyClear.addEventListener('click', () => {
      if (recording || !state.hotkey) return;
      invoke('set_hotkey', { accelerator: null })
        .then((dto) => {
          applyDto(dto);
          setError(el.hotkeyError, '');
          renderHotkey();
        })
        .catch(() => showToast(dict().saveFailed));
    });

    el.autostartSwitch.addEventListener('click', () => {
      const enabled = !state.autostart;
      el.autostartSwitch.setAttribute('aria-checked', String(enabled));
      invoke('set_autostart', { enabled })
        .then((dto) => {
          applyDto(dto);
          renderAutostart();
        })
        .catch(() => {
          renderAutostart();
          showToast(dict().saveFailed);
        });
    });

    el.urlInput.addEventListener('blur', commitUrl);
    el.urlInput.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        el.urlInput.blur();
      } else if (event.key === 'Escape') {
        el.urlInput.value = state.url;
        el.urlInput.classList.remove('invalid');
        setError(el.urlError, '');
        el.urlInput.blur();
      }
    });

    el.urlReset.addEventListener('click', () => {
      el.urlInput.value = state.defaultUrl;
      commitUrl();
    });

    el.restoreBtn.addEventListener('click', () => {
      cancelRecording();
      invoke('reset_settings')
        .then((dto) => {
          applyDto(dto);
          el.urlInput.classList.remove('invalid');
          setError(el.urlError, '');
          setError(el.hotkeyError, '');
          renderAll();
          showToast(dict().restored);
        })
        .catch(() => showToast(dict().saveFailed));
    });
  }

  async function init() {
    bindEvents();
    try {
      applyDto(await invoke('get_settings'));
    } catch (_) {}
    renderAll();
  }

  init();
})();
