(() => {
  const boot = window.__dscBoot;
  if (!boot) return;

  const ACTION_BASE = boot.actionBase;
  const ACTIONS = boot.actions || {};
  const LOGO_PATH = boot.logoPath || '';
  const LABELS = Object.assign({}, boot.labels || {});
  const SVG_NS = 'http://www.w3.org/2000/svg';
  const IS_MAC = boot.platform === 'macos';

  // Window control glyphs authored to match the DSH 16px, 1px-stroke product set.
  const CUSTOM_ICONS = {
    minimize: {
      attrs: { viewBox: '0 0 16 16' },
      nodes: [
        ['path', { 'vector-effect': 'non-scaling-stroke', d: 'M2.5 8.5H13.5', stroke: 'currentColor' }],
      ],
    },
    maximize: {
      attrs: { viewBox: '0 0 16 16' },
      nodes: [
        [
          'path',
          {
            'vector-effect': 'non-scaling-stroke',
            d: 'M3.5 2.5H12.5C13.0523 2.5 13.5 2.94772 13.5 3.5V12.5C13.5 13.0523 13.0523 13.5 12.5 13.5H3.5C2.94772 13.5 2.5 13.0523 2.5 12.5V3.5C2.5 2.94772 2.94772 2.5 3.5 2.5Z',
            stroke: 'currentColor',
          },
        ],
      ],
    },
    restore: {
      attrs: { viewBox: '0 0 16 16' },
      nodes: [
        [
          'path',
          {
            'vector-effect': 'non-scaling-stroke',
            d: 'M5.5 5.5V3.5C5.5 2.94772 5.94772 2.5 6.5 2.5H12.5C13.0523 2.5 13.5 2.94772 13.5 3.5V9.5C13.5 10.0523 13.0523 10.5 12.5 10.5H10.5',
            stroke: 'currentColor',
          },
        ],
        [
          'path',
          {
            'vector-effect': 'non-scaling-stroke',
            d: 'M3.5 5.5H10.5C11.0523 5.5 11.5 5.94772 11.5 6.5V12.5C11.5 13.0523 11.0523 13.5 10.5 13.5H3.5C2.94772 13.5 2.5 13.0523 2.5 12.5V6.5C2.5 5.94772 2.94772 5.5 3.5 5.5Z',
            stroke: 'currentColor',
          },
        ],
      ],
    },
  };

  const ICONS = Object.assign({}, window.__dscIcons || {}, CUSTOM_ICONS);

  const state = Object.assign(
    { pinned: false, maximized: false, dark: null, tokens: {} },
    boot.state || {},
  );
  if (!state.tokens || typeof state.tokens !== 'object') state.tokens = {};
  let lang = typeof boot.lang === 'string' ? boot.lang : '';
  let downloadDir = typeof boot.downloadDir === 'string' ? boot.downloadDir : '';
  let downloadAria = typeof boot.downloadAria === 'string' ? boot.downloadAria : '';

  let prefersDark = false;
  let bar = null;
  let controls = null;
  let appliedTokenVars = new Set();

  try {
    prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
  } catch (_) {}

  function buildSvg(attrs, nodes) {
    const svg = document.createElementNS(SVG_NS, 'svg');
    for (const [key, value] of Object.entries(attrs)) svg.setAttribute(key, value);
    for (const [tag, nodeAttrs] of nodes) {
      const node = document.createElementNS(SVG_NS, tag);
      for (const [key, value] of Object.entries(nodeAttrs)) node.setAttribute(key, value);
      svg.appendChild(node);
    }
    return svg;
  }

  function svgIcon(name) {
    const icon = ICONS[name] || { attrs: {}, nodes: [] };
    return buildSvg(
      Object.assign(
        {
          width: '16',
          height: '16',
          viewBox: '0 0 16 16',
          fill: 'none',
          'stroke-width': '1',
          'aria-hidden': 'true',
        },
        icon.attrs,
      ),
      icon.nodes,
    );
  }

  function brandIcon() {
    return buildSvg(
      { width: '21', height: '16', viewBox: '0 0 95 70', 'aria-hidden': 'true' },
      [['path', { d: LOGO_PATH, fill: 'currentColor' }]],
    );
  }

  function run(actionKey) {
    const name = ACTIONS[actionKey];
    if (name) window.location.href = window.location.origin + ACTION_BASE + name;
  }

  function makeButton(className, iconName, actionKey) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = className;
    button.appendChild(svgIcon(iconName));
    button.addEventListener('mousedown', (event) => {
      event.stopPropagation();
      if (actionKey === 'openSettings' && event.button === 0) {
        event.preventDefault();
        run(actionKey);
      }
    });
    button.addEventListener('click', (event) => {
      event.preventDefault();
      event.stopPropagation();
      if (actionKey === 'openSettings' && event.detail !== 0) return;
      run(actionKey);
    });
    return button;
  }

  function setLabel(button, text) {
    if (!button) return;
    button.title = text || '';
    if (text) button.setAttribute('aria-label', text);
    else button.removeAttribute('aria-label');
  }

  function applyTokens() {
    const tokens = state.tokens || {};
    const previous = appliedTokenVars;
    appliedTokenVars = new Set();
    for (const [key, raw] of Object.entries(tokens)) {
      const cssVar = `--dsc-${key}`;
      const value = typeof raw === 'string' ? raw.trim() : '';
      const isColor =
        typeof CSS !== 'undefined' &&
        typeof CSS.supports === 'function' &&
        CSS.supports('color', value);
      if (value && isColor) {
        bar.style.setProperty(cssVar, value);
        appliedTokenVars.add(cssVar);
      } else {
        bar.style.removeProperty(cssVar);
      }
    }
    for (const cssVar of previous) {
      if (!appliedTokenVars.has(cssVar)) bar.style.removeProperty(cssVar);
    }
  }

  function applyState() {
    if (lang) document.documentElement.lang = lang;
    if (!bar) return;
    const dark = typeof state.dark === 'boolean' ? state.dark : prefersDark;
    bar.classList.toggle('dsc-dark', dark);
    applyTokens();

    controls.pin.classList.toggle('dsc-active', Boolean(state.pinned));
    controls.pin.replaceChildren(svgIcon(state.pinned ? 'pinFill' : 'pin'));
    setLabel(controls.pin, state.pinned ? LABELS.pinOn : LABELS.pinOff);
    if (controls.downloads) {
      const label = LABELS.downloadDir || '';
      const tip = downloadAria || downloadDir || label;
      controls.downloads.title = tip;
      if (tip) controls.downloads.setAttribute('aria-label', tip);
      else controls.downloads.removeAttribute('aria-label');
    }
    setLabel(controls.settings, LABELS.settings);
    setLabel(controls.minimize, LABELS.minimize);
    setLabel(controls.close, LABELS.close);

    setLabel(controls.maximize, state.maximized ? LABELS.restoreDown : LABELS.maximize);
    controls.maximize.replaceChildren(svgIcon(state.maximized ? 'restore' : 'maximize'));
  }

  function onBarMouseDown(event) {
    if (event.button !== 0) return;
    if (event.target instanceof Element && event.target.closest('button')) return;
    event.preventDefault();
    if (event.detail === 2) {
      run('maximize');
      return;
    }
    if (IS_MAC) {
      try {
        const invoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
        if (invoke) void invoke('start_window_drag').catch(() => {});
      } catch (_) {}
      return;
    }
    run('drag');
  }

  function mount() {
    bar = document.getElementById('__dsc_bar');
    if (!bar) return;

    const brand = document.createElement('div');
    brand.id = '__dsc_brand';
    brand.appendChild(brandIcon());
    const title = document.createElement('span');
    title.id = '__dsc_title';
    title.textContent = boot.title || '';
    brand.appendChild(title);

    controls = {
      downloads: makeButton('dsc-downloads', 'folder', 'openDownloadFolder'),
      pin: makeButton('dsc-pin', 'pin', 'togglePin'),
      settings: makeButton('dsc-settings', 'settings', 'openSettings'),
      minimize: makeButton('dsc-minimize', 'minimize', 'minimize'),
      maximize: makeButton('dsc-maximize', 'maximize', 'maximize'),
      close: makeButton('dsc-close', 'close', 'close'),
    };
    const actions = document.createElement('div');
    actions.id = '__dsc_actions';
    if (IS_MAC) {
      const traffic = document.createElement('div');
      traffic.id = '__dsc_traffic';
      traffic.append(controls.close, controls.minimize, controls.maximize);
      actions.append(controls.downloads, controls.pin, controls.settings);
      bar.classList.add('dsc-mac');
      bar.replaceChildren(traffic, brand, actions);
    } else {
      const separator = document.createElement('span');
      separator.id = '__dsc_sep';
      actions.append(
        controls.downloads,
        controls.pin,
        controls.settings,
        separator,
        controls.minimize,
        controls.maximize,
        controls.close,
      );
      bar.replaceChildren(brand, actions);
    }
    bar.addEventListener('mousedown', onBarMouseDown);
    applyState();
    run('ready');
  }

  window.__dscShell = {
    update(next) {
      if (!next) return;
      if (next.labels) Object.assign(LABELS, next.labels);
      if (typeof next.lang === 'string' && next.lang) lang = next.lang;
      if (typeof next.downloadDir === 'string') downloadDir = next.downloadDir;
      if (typeof next.downloadAria === 'string') downloadAria = next.downloadAria;
      for (const key of ['pinned', 'maximized', 'dark']) {
        if (key in next) state[key] = next[key];
      }
      if ('tokens' in next) {
        state.tokens = next.tokens && typeof next.tokens === 'object' ? next.tokens : {};
      }
      applyState();
    },
  };

  try {
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (event) => {
      prefersDark = event.matches;
      if (state.dark == null) applyState();
    });
  } catch (_) {}

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mount, { once: true });
  } else {
    mount();
  }
})();
