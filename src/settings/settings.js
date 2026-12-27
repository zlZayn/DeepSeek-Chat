(() => {
  'use strict';

  const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

  let state = {
    url: '',
    defaultUrl: '',
    hotkey: null,
    autostart: false,
    language: 'zh',
    labels: {},
    dark: false,
    version: '',
    downloadDir: null,
    defaultDownloadDir: '',
  };
  let recording = false;
  let toastTimer = 0;
  let toastKey = '';
  let hotkeyErrorKey = '';
  let urlErrorKey = '';
  let downloadErrorKey = '';

  const $ = (id) => document.getElementById(id);

  const el = {
    header: document.querySelector('.header'),
    content: document.querySelector('.content'),
    footer: document.querySelector('.footer'),
    langGroup: document.querySelector('.segmented'),
    closeBtn: $('closeBtn'),
    langBtns: Array.from(document.querySelectorAll('.segment[data-lang]')),
    hotkeyBtn: $('hotkeyBtn'),
    hotkeyClear: $('hotkeyClear'),
    hotkeyError: $('hotkeyError'),
    autostartSwitch: $('autostartSwitch'),
    urlInput: $('urlInput'),
    urlReset: $('urlReset'),
    urlError: $('urlError'),
    downloadInput: $('downloadInput'),
    downloadReset: $('downloadReset'),
    downloadError: $('downloadError'),
    restoreBtn: $('restoreBtn'),
    version: $('version'),
    toast: $('toast'),
  };

  function dict() {
    return state.labels;
  }

  function labelText(key) {
    const labels = dict();
    const value = labels && typeof labels === 'object' ? labels[key] : '';
    return typeof value === 'string' ? value : '';
  }

  function normalize(dto) {
    const defaultUrl = dto.defaultUrl || '';
    const defaultDownloadDir = dto.defaultDownloadDir || '';
    return {
      url: dto.url || defaultUrl,
      defaultUrl,
      hotkey: dto.hotkey || null,
      autostart: Boolean(dto.autostart),
      language: dto.language === 'en' ? 'en' : 'zh',
      labels: dto.labels || {},
      dark: Boolean(dto.dark),
      version: dto.version || '',
      downloadDir: dto.downloadDir || null,
      defaultDownloadDir,
    };
  }

  function applyDto(dto) {
    if (!dto) return;
    state = normalize(dto);
  }

  function hide() {
    invoke('hide_settings').catch(() => {});
  }

  function showToast(key) {
    const message = labelText(key);
    if (!message) return;
    toastKey = key;
    el.toast.textContent = message;
    el.toast.classList.add('show');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      el.toast.classList.remove('show');
      toastKey = '';
    }, 2200);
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
      Promise.resolve(invoke('fit_settings_window', { height })).catch(() => {});
    } catch (_) {}
  }

  function updateError(node, message) {
    node.hidden = !message;
    node.textContent = message || '';
  }

  function setError(node, message) {
    updateError(node, message);
    fitWindow();
  }

  function errorText(key) {
    return key ? labelText(key) : '';
  }

  function renderErrors() {
    updateError(el.hotkeyError, errorText(hotkeyErrorKey));
    updateError(el.urlError, errorText(urlErrorKey));
    updateError(el.downloadError, errorText(downloadErrorKey));
  }

  function setHotkeyError(key) {
    hotkeyErrorKey = key || '';
    setError(el.hotkeyError, errorText(hotkeyErrorKey));
  }

  function setUrlError(key) {
    urlErrorKey = key || '';
    setError(el.urlError, errorText(urlErrorKey));
  }

  function setDownloadError(key) {
    downloadErrorKey = key || '';
    setError(el.downloadError, errorText(downloadErrorKey));
  }

  function markUrlInvalid(invalid) {
    el.urlInput.classList.toggle('invalid', invalid);
    el.urlInput.setAttribute('aria-invalid', invalid ? 'true' : 'false');
  }

  function markDownloadInvalid(invalid) {
    el.downloadInput.classList.toggle('invalid', invalid);
    el.downloadInput.setAttribute('aria-invalid', invalid ? 'true' : 'false');
  }

  function clearErrors() {
    markUrlInvalid(false);
    setUrlError('');
    markDownloadInvalid(false);
    setDownloadError('');
    setHotkeyError('');
  }

  function applyLanguage() {
    document.documentElement.lang = state.language === 'zh' ? 'zh-CN' : 'en';
    const title = labelText('appTitle');
    if (title) document.title = title;

    document.querySelectorAll('[data-i18n]').forEach((node) => {
      const key = node.getAttribute('data-i18n');
      const text = labelText(key);
      if (text) node.textContent = text;
    });
    document.querySelectorAll('[data-i18n-title]').forEach((node) => {
      const key = node.getAttribute('data-i18n-title');
      const text = labelText(key);
      if (text) {
        node.title = text;
        node.setAttribute('aria-label', text);
      }
    });

    el.langBtns.forEach((btn) => {
      const active = btn.dataset.lang === state.language;
      btn.classList.toggle('active', active);
      btn.setAttribute('aria-pressed', String(active));
    });
    const languageLabel = labelText('language');
    if (languageLabel) el.langGroup.setAttribute('aria-label', languageLabel);

    renderErrors();
    if (toastKey) {
      const toast = labelText(toastKey);
      if (toast) el.toast.textContent = toast;
    }
    el.urlInput.placeholder = state.defaultUrl;
  }

  function renderHotkey() {
    el.hotkeyBtn.classList.toggle('recording', recording);
    el.hotkeyBtn.classList.toggle('unset', !recording && !state.hotkey);
    let text;
    if (recording) {
      text = labelText('shortcutRecording') || 'Press shortcut…';
    } else if (state.hotkey) {
      text = state.hotkey;
    } else {
      text = labelText('shortcutUnset') || 'Not set';
    }
    el.hotkeyBtn.textContent = text;
    const shortcutLabel = labelText('shortcut');
    el.hotkeyBtn.setAttribute('aria-label', shortcutLabel ? `${shortcutLabel}: ${text}` : text);
    el.hotkeyClear.hidden = recording || !state.hotkey;
  }

  function renderAutostart() {
    el.autostartSwitch.setAttribute('aria-checked', String(state.autostart));
  }

  function renderUrl() {
    if (urlErrorKey) return;
    el.urlInput.value = state.url;
  }

  function renderDownload() {
    if (downloadErrorKey) return;
    el.downloadInput.value = state.downloadDir || '';
    el.downloadInput.placeholder = state.defaultDownloadDir || '';
  }

  function applyTheme() {
    document.documentElement.dataset.theme = state.dark ? 'dark' : 'light';
  }

  function renderAll() {
    applyTheme();
    applyLanguage();
    renderHotkey();
    renderAutostart();
    renderUrl();
    renderDownload();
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
    window[method]('blur', stopRecording);
  }

  function startRecording() {
    if (recording) return;
    recording = true;
    setHotkeyError('');
    renderHotkey();
    recordingListeners(true);
  }

  function stopRecording() {
    if (!recording) return;
    recording = false;
    recordingListeners(false);
    renderHotkey();
  }

  function errorCode(err) {
    if (typeof err === 'string') return err;
    if (err && typeof err.message === 'string') return err.message;
    return '';
  }

  function hotkeyErrorKeyFor(err) {
    const code = errorCode(err);
    if (code === 'unavailable') return 'shortcutTaken';
    if (code === 'invalid') return 'shortcutInvalid';
    return 'saveFailed';
  }

  function submitHotkey(accelerator) {
    recordingListeners(false);
    recording = false;
    invoke('set_hotkey', { accelerator })
      .then((dto) => {
        applyDto(dto);
        setHotkeyError('');
        renderHotkey();
      })
      .catch((err) => {
        renderHotkey();
        setHotkeyError(hotkeyErrorKeyFor(err));
      });
  }

  function onRecordKeyDown(event) {
    if (!recording) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      stopRecording();
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat || isModifierCode(event.code)) return;

    const key = codeToKey(event.code);
    if (!key) {
      setHotkeyError('shortcutUnsupported');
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
        setHotkeyError('shortcutInvalid');
      }
      return;
    }
    submitHotkey([...mods, key].join('+'));
  }

  function commitUrl() {
    const raw = el.urlInput.value.trim();
    if (raw === state.url) {
      markUrlInvalid(false);
      setUrlError('');
      return;
    }
    invoke('set_url', { url: raw })
      .then((dto) => {
        applyDto(dto);
        el.urlInput.value = state.url;
        markUrlInvalid(false);
        setUrlError('');
      })
      .catch((err) => {
        const invalid = errorCode(err) === 'invalid_url';
        markUrlInvalid(invalid);
        setUrlError(invalid ? 'urlInvalid' : 'saveFailed');
      });
  }

  function commitDownload() {
    const raw = el.downloadInput.value.trim();
    const next = raw || null;
    if (next === (state.downloadDir || null)) {
      markDownloadInvalid(false);
      setDownloadError('');
      return;
    }
    invoke('set_download_dir', { path: next })
      .then((dto) => {
        applyDto(dto);
        renderDownload();
        markDownloadInvalid(false);
        setDownloadError('');
      })
      .catch((err) => {
        const invalid = errorCode(err) === 'download_dir_invalid';
        markDownloadInvalid(invalid);
        setDownloadError(invalid ? 'downloadDirInvalid' : 'saveFailed');
      });
  }

  function bindEvents() {
    el.closeBtn.addEventListener('click', hide);

    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && !recording) hide();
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
          .catch(() => showToast('saveFailed'));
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
          setHotkeyError('');
          renderHotkey();
        })
        .catch(() => showToast('saveFailed'));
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
          showToast('saveFailed');
        });
    });

    el.urlInput.addEventListener('blur', commitUrl);
    el.urlInput.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        el.urlInput.blur();
      } else if (event.key === 'Escape') {
        el.urlInput.value = state.url;
        markUrlInvalid(false);
        setUrlError('');
        el.urlInput.blur();
        event.stopPropagation();
      }
    });

    el.urlReset.addEventListener('click', () => {
      el.urlInput.value = state.defaultUrl;
      commitUrl();
    });

    el.downloadInput.addEventListener('blur', commitDownload);
    el.downloadInput.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        el.downloadInput.blur();
      } else if (event.key === 'Escape') {
        el.downloadInput.value = state.downloadDir || '';
        markDownloadInvalid(false);
        setDownloadError('');
        el.downloadInput.blur();
        event.stopPropagation();
      }
    });

    el.downloadReset.addEventListener('click', () => {
      el.downloadInput.value = '';
      commitDownload();
    });

    el.restoreBtn.addEventListener('click', () => {
      stopRecording();
      invoke('reset_settings')
        .then((dto) => {
          applyDto(dto);
          clearErrors();
          renderAll();
          showToast('restored');
        })
        .catch(() => showToast('saveFailed'));
    });
  }

  async function loadSettings() {
    try {
      const dto = await invoke('get_settings');
      if (!dto) return false;
      applyDto(dto);
      return true;
    } catch (_) {
      return false;
    }
  }

  async function init() {
    bindEvents();
    if (!(await loadSettings())) {
      // One retry for a transient IPC failure; reopening the popover refreshes again.
      await new Promise((resolve) => window.setTimeout(resolve, 200));
      await loadSettings();
    }
    renderAll();
  }

  window.__dscSetTheme = (dark) => {
    state.dark = Boolean(dark);
    applyTheme();
  };

  window.__dscRefresh = () => {
    invoke('get_settings')
      .then((dto) => {
        applyDto(dto);
        clearErrors();
        renderAll();
      })
      .catch(() => {});
  };

  init();
})();
