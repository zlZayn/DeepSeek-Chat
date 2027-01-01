(() => {
  'use strict';

  const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

  let state = {
    url: '',
    defaultUrl: '',
    hotkey: null,
    autostart: false,
    language: 'zh',
    languages: [],
    htmlLang: 'zh-CN',
    platform: '',
    labels: {},
    dark: Boolean(window.__dscSettingsBoot && window.__dscSettingsBoot.dark),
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
  let languageMenuOpen = false;
  let languageSaving = false;
  let languageRequest = 0;
  let pickingDownloadDir = false;
  let autostartPending = false;
  let autostartNext = null;

  const $ = (id) => document.getElementById(id);

  const el = {
    header: document.querySelector('.header'),
    content: document.querySelector('.content'),
    contentWrap: $('contentWrap'),
    contentGutter: $('contentGutter'),
    contentThumb: $('contentThumb'),
    footer: document.querySelector('.footer'),
    closeBtn: $('closeBtn'),
    languageButton: $('languageButton'),
    languageValue: $('languageValue'),
    languageOptionTemplate: $('languageOptionTemplate'),
    languageMenu: $('languageMenu'),
    languageScroll: $('languageScroll'),
    languageGutter: $('languageGutter'),
    languageThumb: $('languageThumb'),
    hotkeyBtn: $('hotkeyBtn'),
    hotkeyClear: $('hotkeyClear'),
    hotkeyError: $('hotkeyError'),
    autostartSwitch: $('autostartSwitch'),
    urlInput: $('urlInput'),
    urlReset: $('urlReset'),
    urlError: $('urlError'),
    downloadInput: $('downloadInput'),
    downloadBrowse: $('downloadBrowse'),
    downloadReset: $('downloadReset'),
    downloadError: $('downloadError'),
    restoreBtn: $('restoreBtn'),
    version: $('version'),
    toast: $('toast'),
  };
  const languageOptions = () => Array.from(el.languageMenu.querySelectorAll('.lang-option'));
  const languageOption = (code) =>
    languageOptions().find((option) => option.dataset.lang === code) || null;
  document.body.appendChild(el.languageMenu);

  function dict() {
    return state.labels;
  }

  function labelText(key) {
    const labels = dict();
    const value = labels && typeof labels === 'object' ? labels[key] : '';
    return typeof value === 'string' ? value : '';
  }

  function normalizeLanguages(raw) {
    if (!Array.isArray(raw)) return [];
    return raw
      .filter((item) => item && typeof item.code === 'string' && item.code)
      .map((item) => ({
        code: item.code,
        htmlLang: typeof item.htmlLang === 'string' && item.htmlLang ? item.htmlLang : item.code,
        name: typeof item.name === 'string' && item.name ? item.name : item.code,
      }));
  }

  function normalize(dto) {
    const defaultUrl = dto.defaultUrl || '';
    const defaultDownloadDir = dto.defaultDownloadDir || '';
    const languages = normalizeLanguages(dto.languages);
    const languageValid = languages.some((item) => item.code === dto.language);
    const requested = typeof dto.language === 'string' && dto.language ? dto.language : 'zh';
    const language = languageValid ? dto.language : (languages[0] && languages[0].code) || requested;
    const active = languages.find((item) => item.code === language);
    const htmlLangHint = typeof dto.htmlLang === 'string' && dto.htmlLang ? dto.htmlLang : '';
    const htmlLang = (languageValid || languages.length === 0) && htmlLangHint
      ? htmlLangHint
      : (active && active.htmlLang) || htmlLangHint || 'en';
    return {
      url: dto.url || defaultUrl,
      defaultUrl,
      hotkey: dto.hotkey || null,
      autostart: Boolean(dto.autostart),
      language,
      htmlLang,
      languages,
      platform: typeof dto.platform === 'string' ? dto.platform : '',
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
    stopRecording();
    invoke('hide_settings').catch(() => {});
  }

  function isMac() {
    if (state.platform) return state.platform === 'macos';
    return /Mac/i.test((navigator && navigator.platform) || '');
  }

  function displayHotkey(value) {
    if (!isMac()) return value;
    const glyphs = { Command: '⌘', Ctrl: '⌃', Option: '⌥', Shift: '⇧' };
    return value
      .split('+')
      .map((part) => glyphs[part] || part)
      .join('');
  }

  function setShortcutRecording(active) {
    return invoke('set_shortcut_recording', { active });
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
      contentScrollbar.queue();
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

  function renderLanguageOptions() {
    const template = el.languageOptionTemplate;
    const sample = template && template.content && template.content.firstElementChild;
    if (!sample) return;
    el.languageScroll.textContent = '';
    for (const item of state.languages) {
      const option = sample.cloneNode(true);
      option.dataset.lang = item.code;
      option.setAttribute('lang', item.htmlLang);
      option.setAttribute('aria-checked', String(item.code === state.language));
      const name = option.querySelector('.lang-name');
      if (name) name.textContent = item.name;
      el.languageScroll.appendChild(option);
    }
  }

  function applyLanguage() {
    renderLanguageOptions();
    document.documentElement.lang = state.htmlLang || 'zh-CN';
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

    const active = languageOption(state.language);
    const name = active && active.querySelector('.lang-name');
    const optionName = name && name.textContent;
    if (optionName) {
      el.languageValue.textContent = optionName;
    } else if (state.languages.length || state.language !== 'zh') {
      el.languageValue.textContent = state.language;
    }
    const unavailable = state.languages.length === 0;
    el.languageButton.disabled = unavailable;
    el.languageButton.setAttribute('aria-disabled', String(unavailable || languageSaving));
    for (const option of languageOptions()) {
      option.setAttribute('aria-checked', String(option.dataset.lang === state.language));
    }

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
      text = displayHotkey(state.hotkey);
    } else {
      text = labelText('shortcutUnset') || 'Not set';
    }
    el.hotkeyBtn.textContent = text;
    const shortcutLabel = labelText('shortcut');
    el.hotkeyBtn.setAttribute('aria-label', shortcutLabel ? `${shortcutLabel}: ${text}` : text);
    el.hotkeyClear.hidden = recording || !state.hotkey;
  }

  function renderAutostart() {
    if (autostartPending && autostartNext !== null) {
      el.autostartSwitch.setAttribute('aria-checked', String(autostartNext));
      el.autostartSwitch.setAttribute('aria-disabled', 'true');
    } else {
      el.autostartSwitch.setAttribute('aria-checked', String(state.autostart));
      el.autostartSwitch.setAttribute('aria-disabled', 'false');
    }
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
    closeLanguageMenu(false);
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
    setShortcutRecording(true).catch(() => {
      if (!recording) return;
      stopRecording();
      showToast('saveFailed');
    });
  }

  function stopRecording() {
    if (!recording) return;
    recording = false;
    setShortcutRecording(false).catch(() => {});
    recordingListeners(false);
    setHotkeyError('');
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
    setShortcutRecording(false).catch(() => {});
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
    const mac = isMac();
    const mods = [
      mac && event.metaKey && 'Command',
      event.ctrlKey && 'Ctrl',
      event.altKey && (mac ? 'Option' : 'Alt'),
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

  function chooseDownloadDir() {
    if (pickingDownloadDir) return;
    pickingDownloadDir = true;
    invoke('pick_download_dir')
      .then((path) => {
        if (!path || typeof path !== 'string') return;
        el.downloadInput.value = path;
        commitDownload();
      })
      .catch((err) => {
        if (errorCode(err) !== 'dialog_busy') showToast('saveFailed');
      })
      .finally(() => {
        pickingDownloadDir = false;
      });
  }

  function positionLanguageMenu() {
    el.languageMenu.style.visibility = 'hidden';
    el.languageMenu.style.maxHeight = 'none';
    const trigger = el.languageButton.getBoundingClientRect();
    const menu = el.languageMenu.getBoundingClientRect();
    const margin = 8;
    const gap = 4;
    const below = window.innerHeight - trigger.bottom - margin - gap;
    const above = trigger.top - margin - gap;
    const openBelow = below >= menu.height || below >= above;
    const maxHeight = Math.max(1, Math.floor(openBelow ? below : above));
    const height = Math.min(menu.height, maxHeight);
    const width = Math.min(menu.width, window.innerWidth - margin * 2);
    const left = Math.max(
      margin,
      Math.min(trigger.right - width, window.innerWidth - margin - width),
    );
    const top = openBelow
      ? trigger.bottom + gap
      : Math.max(margin, trigger.top - gap - height);
    el.languageMenu.style.maxHeight = `${maxHeight}px`;
    el.languageMenu.style.left = `${left}px`;
    el.languageMenu.style.top = `${top}px`;
    el.languageMenu.style.visibility = 'visible';
  }

  function createOverlayScrollbar({ host, viewport, gutter, thumb, isActive }) {
    let drag = null;
    let timer = 0;
    let frame = 0;

    const active = () => !isActive || isActive();

    function update() {
      if (!active()) return;
      const clientHeight = viewport.clientHeight;
      const scrollHeight = viewport.scrollHeight;
      if (clientHeight <= 0 || scrollHeight <= clientHeight + 1) {
        host.classList.remove('is-scrollable', 'is-scrolling');
        return;
      }
      host.classList.add('is-scrollable');
      const trackHeight = gutter.clientHeight;
      if (trackHeight <= 0) return;
      const thumbHeight = Math.max(
        24,
        Math.min(trackHeight, Math.round((clientHeight / scrollHeight) * trackHeight)),
      );
      const maxTop = Math.max(0, trackHeight - thumbHeight);
      const maxScroll = Math.max(1, scrollHeight - clientHeight);
      const scrollTop = Math.max(0, Math.min(maxScroll, viewport.scrollTop));
      const top = maxTop > 0 ? Math.round((scrollTop / maxScroll) * maxTop) : 0;
      thumb.style.height = `${thumbHeight}px`;
      thumb.style.transform = `translateY(${top}px)`;
    }

    function queue() {
      if (frame) return;
      frame = window.requestAnimationFrame(() => {
        frame = 0;
        update();
      });
    }

    function onScroll() {
      if (!active()) return;
      host.classList.add('is-scrolling');
      window.clearTimeout(timer);
      timer = window.setTimeout(() => host.classList.remove('is-scrolling'), 80);
      update();
    }

    function onPointerMove(event) {
      if (!drag || event.pointerId !== drag.pointerId) return;
      event.preventDefault();
      const top = Math.max(
        0,
        Math.min(
          drag.trackHeight - drag.thumbHeight,
          event.clientY - drag.gutterTop - drag.grabOffset,
        ),
      );
      const maxTop = Math.max(1, drag.trackHeight - drag.thumbHeight);
      viewport.scrollTop = (drag.maxScroll * top) / maxTop;
      update();
    }

    function stopDrag(event) {
      if (!drag) return;
      if (event && event.pointerId !== undefined && event.pointerId !== drag.pointerId) return;
      drag = null;
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', stopDrag);
      window.removeEventListener('pointercancel', stopDrag);
      window.removeEventListener('blur', stopDrag);
      host.classList.remove('is-dragging');
      update();
    }

    function onPointerDown(event) {
      if (!active() || (event.pointerType === 'mouse' && event.button !== 0)) return;
      if (!host.classList.contains('is-scrollable')) return;
      const trackHeight = gutter.clientHeight;
      const thumbRect = thumb.getBoundingClientRect();
      const maxTop = trackHeight - thumbRect.height;
      if (maxTop <= 0) return;
      event.preventDefault();
      drag = {
        pointerId: event.pointerId,
        gutterTop: gutter.getBoundingClientRect().top,
        grabOffset: event.clientY - thumbRect.top,
        thumbHeight: thumbRect.height,
        trackHeight,
        maxScroll: Math.max(1, viewport.scrollHeight - viewport.clientHeight),
      };
      host.classList.add('is-dragging');
      window.addEventListener('pointermove', onPointerMove);
      window.addEventListener('pointerup', stopDrag);
      window.addEventListener('pointercancel', stopDrag);
      window.addEventListener('blur', stopDrag);
    }

    function reset() {
      stopDrag();
      window.clearTimeout(timer);
      if (frame) {
        window.cancelAnimationFrame(frame);
        frame = 0;
      }
      host.classList.remove('is-scrollable', 'is-scrolling', 'is-dragging');
    }

    viewport.addEventListener('scroll', onScroll, { passive: true });
    host.addEventListener('focusin', queue);
    thumb.addEventListener('pointerdown', onPointerDown);

    return { update, queue, reset };
  }

  const languageScrollbar = createOverlayScrollbar({
    host: el.languageMenu,
    viewport: el.languageScroll,
    gutter: el.languageGutter,
    thumb: el.languageThumb,
    isActive: () => languageMenuOpen,
  });
  const contentScrollbar = createOverlayScrollbar({
    host: el.contentWrap,
    viewport: el.content,
    gutter: el.contentGutter,
    thumb: el.contentThumb,
  });
  if (typeof ResizeObserver === 'function') {
    const contentObserver = new ResizeObserver(() => contentScrollbar.queue());
    contentObserver.observe(el.content);
  }

  function openLanguageMenu() {
    if (languageMenuOpen || languageSaving || languageOptions().length === 0) return;
    if (recording) stopRecording();
    languageMenuOpen = true;
    el.languageButton.setAttribute('aria-expanded', 'true');
    el.languageMenu.hidden = false;
    positionLanguageMenu();
    const selected = languageOption(state.language) || languageOptions()[0];
    if (selected) {
      selected.focus({ preventScroll: true });
      selected.scrollIntoView({ block: 'nearest' });
    }
    languageScrollbar.update();
    languageScrollbar.queue();
  }

  function closeLanguageMenu(restoreFocus) {
    if (!languageMenuOpen) return;
    languageScrollbar.reset();
    languageMenuOpen = false;
    el.languageMenu.hidden = true;
    el.languageButton.setAttribute('aria-expanded', 'false');
    if (restoreFocus) el.languageButton.focus({ preventScroll: true });
  }

  function selectLanguage(language) {
    const previous = state.language;
    closeLanguageMenu(true);
    if (!language || language === previous || languageSaving) return;
    languageSaving = true;
    el.languageButton.setAttribute('aria-disabled', 'true');
    const request = ++languageRequest;
    invoke('set_language', { language })
      .then((dto) => {
        if (request !== languageRequest) return;
        languageSaving = false;
        el.languageButton.setAttribute('aria-disabled', 'false');
        applyDto(dto);
        renderAll();
      })
      .catch(() => {
        if (request !== languageRequest) return;
        languageSaving = false;
        el.languageButton.setAttribute('aria-disabled', 'false');
        showToast('saveFailed');
      });
  }

  function bindEvents() {
    el.closeBtn.addEventListener('click', hide);

    document.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') return;
      if (languageMenuOpen) {
        event.preventDefault();
        event.stopPropagation();
        closeLanguageMenu(true);
        return;
      }
      if (!recording) hide();
    });

    el.languageButton.addEventListener('click', () => {
      if (languageMenuOpen) closeLanguageMenu(true);
      else openLanguageMenu();
    });
    el.languageButton.addEventListener('keydown', (event) => {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        openLanguageMenu();
      }
    });
    el.languageMenu.addEventListener('click', (event) => {
      const option =
        event.target instanceof Element ? event.target.closest('.lang-option') : null;
      if (option) selectLanguage(option.dataset.lang);
    });
    el.languageMenu.addEventListener('keydown', (event) => {
      const options = languageOptions();
      if (!options.length) return;
      const index = options.indexOf(document.activeElement);
      if (event.key === 'ArrowDown') {
        event.preventDefault();
        options[(index + 1) % options.length].focus();
      } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        options[(index - 1 + options.length) % options.length].focus();
      } else if (event.key === 'Home') {
        event.preventDefault();
        options[0].focus();
      } else if (event.key === 'End') {
        event.preventDefault();
        options[options.length - 1].focus();
      } else if (event.key === 'Tab') {
        event.preventDefault();
        closeLanguageMenu(true);
      }
    });
    document.addEventListener(
      'pointerdown',
      (event) => {
        if (
          languageMenuOpen &&
          event.target instanceof Node &&
          !el.languageMenu.contains(event.target) &&
          !el.languageButton.contains(event.target)
        ) {
          closeLanguageMenu(false);
        }
      },
      true,
    );
    el.content.addEventListener('scroll', () => closeLanguageMenu(false), {
      passive: true,
    });
    window.addEventListener('resize', () => {
      closeLanguageMenu(false);
      contentScrollbar.queue();
    });
    window.addEventListener('blur', () => {
      closeLanguageMenu(false);
      // The popover is destroyed once it loses focus; commit a field that is
      // still being edited so typed values are not lost with the page.
      if (document.activeElement === el.urlInput) commitUrl();
      else if (document.activeElement === el.downloadInput) commitDownload();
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
      if (autostartPending) return;
      autostartPending = true;
      const enabled = !state.autostart;
      autostartNext = enabled;
      renderAutostart();
      invoke('set_autostart', { enabled })
        .then((dto) => {
          applyDto(dto);
        })
        .catch(() => {
          showToast('saveFailed');
        })
        .finally(() => {
          autostartPending = false;
          autostartNext = null;
          renderAutostart();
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

    el.downloadBrowse.addEventListener('click', chooseDownloadDir);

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

  init();
})();
