(() => {
  if (window.top !== window || !window.__dscBoot) return;

  const boot = window.__dscBoot;
  const BAR_HEIGHT = boot.barHeight;
  const ACTION_BASE = boot.actionBase;
  const ACTIONS = boot.actions;
  const LOGO_PATH = boot.logoPath;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  const STRINGS = {
    zh: {
      pinOn: '取消置顶',
      pinOff: '置顶',
      settings: '设置',
      minimize: '最小化',
      maximize: '最大化',
      restore: '向下还原',
      close: '关闭',
    },
    en: {
      pinOn: 'Unpin',
      pinOff: 'Pin on top',
      settings: 'Settings',
      minimize: 'Minimize',
      maximize: 'Maximize',
      restore: 'Restore down',
      close: 'Close',
    },
  };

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

  const BAR_STYLE = `
html { height: 100% !important; }
body {
  position: fixed !important;
  top: ${BAR_HEIGHT}px !important;
  left: 0 !important;
  right: 0 !important;
  bottom: 0 !important;
  width: auto !important;
  height: auto !important;
  min-height: 0 !important;
  margin: 0 !important;
  overflow: auto !important;
}
#root { height: 100% !important; }
#__dsc_bar {
  --dsc-bg: #ffffff;
  --dsc-fg: rgb(15, 17, 21);
  --dsc-icon: rgb(97, 102, 107);
  --dsc-hover: rgba(38, 49, 72, 0.06);
  --dsc-border: rgba(0, 0, 0, 0.1);
  --dsc-accent: rgb(65, 118, 230);
  --dsc-accent-soft: rgba(65, 118, 230, 0.12);
  --dsc-brand: rgb(57, 100, 254);
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  height: ${BAR_HEIGHT}px;
  z-index: 2147483647;
  display: flex;
  align-items: stretch;
  justify-content: space-between;
  box-sizing: border-box;
  background: var(--dsc-bg);
  color: var(--dsc-fg);
  border-bottom: 1px solid var(--dsc-border);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei", "PingFang SC", sans-serif;
  -webkit-user-select: none;
  user-select: none;
}
#__dsc_bar.dsc-dark {
  --dsc-bg: rgb(44, 44, 46);
  --dsc-fg: rgb(249, 250, 251);
  --dsc-icon: rgb(207, 211, 214);
  --dsc-hover: rgba(255, 255, 255, 0.08);
  --dsc-border: rgba(255, 255, 255, 0.12);
  --dsc-accent: rgb(122, 170, 255);
  --dsc-accent-soft: rgba(122, 170, 255, 0.16);
  --dsc-brand: rgb(122, 170, 255);
}
#__dsc_brand {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  padding-left: 14px;
  overflow: hidden;
}
#__dsc_brand svg { flex: none; color: var(--dsc-brand); }
#__dsc_title {
  font-size: 12.5px;
  line-height: 18px;
  font-weight: 600;
  letter-spacing: 0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
#__dsc_actions { flex: none; display: flex; align-items: stretch; }
#__dsc_bar button {
  appearance: none;
  -webkit-appearance: none;
  flex: none;
  width: 44px;
  height: 100%;
  margin: 0;
  padding: 0;
  border: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  color: var(--dsc-icon);
  cursor: pointer;
  outline: none;
  box-shadow: none;
  transition: background-color 120ms ease, color 120ms ease;
}
#__dsc_bar button:hover { background: var(--dsc-hover); color: var(--dsc-fg); }
#__dsc_bar button:focus-visible { outline: 2px solid var(--dsc-accent); outline-offset: -2px; }
#__dsc_bar button.dsc-pin.dsc-active { background: var(--dsc-accent-soft); color: var(--dsc-accent); }
#__dsc_bar button.dsc-pin.dsc-active:hover {
  background: color-mix(in srgb, var(--dsc-accent) 20%, transparent);
}
#__dsc_bar button.dsc-close:hover { background: rgb(229, 72, 77); color: #ffffff; }
#__dsc_sep {
  flex: none;
  width: 1px;
  height: 16px;
  margin: auto 4px;
  background: var(--dsc-border);
}
#__dsc_bar svg { display: block; pointer-events: none; }`;

  const state = Object.assign({ pinned: false, maximized: false, lang: 'zh' }, boot.state);
  let dark = false;
  let bar = null;
  let controls = null;

  try {
    dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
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

  function injectStyle() {
    if (document.getElementById('__dsc_style') || !document.documentElement) return;
    const style = document.createElement('style');
    style.id = '__dsc_style';
    style.textContent = BAR_STYLE;
    document.documentElement.appendChild(style);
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
    button.addEventListener('mousedown', (event) => event.stopPropagation());
    button.addEventListener('click', (event) => {
      event.preventDefault();
      event.stopPropagation();
      run(actionKey);
    });
    return button;
  }

  function setLabel(button, text) {
    button.title = text;
    button.setAttribute('aria-label', text);
  }

  function applyState() {
    if (!bar) return;
    const text = STRINGS[state.lang] || STRINGS.zh;
    bar.classList.toggle('dsc-dark', dark);

    controls.pin.classList.toggle('dsc-active', Boolean(state.pinned));
    controls.pin.setAttribute('aria-pressed', String(Boolean(state.pinned)));
    controls.pin.replaceChildren(svgIcon(state.pinned ? 'pinFill' : 'pin'));
    setLabel(controls.pin, state.pinned ? text.pinOn : text.pinOff);
    setLabel(controls.settings, text.settings);
    setLabel(controls.minimize, text.minimize);
    setLabel(controls.close, text.close);

    setLabel(controls.maximize, state.maximized ? text.restore : text.maximize);
    controls.maximize.replaceChildren(svgIcon(state.maximized ? 'restore' : 'maximize'));
  }

  function onBarMouseDown(event) {
    if (event.button !== 0) return;
    if (event.target instanceof Element && event.target.closest('button')) return;
    event.preventDefault();
    run(event.detail === 2 ? 'maximize' : 'drag');
  }

  function mount() {
    injectStyle();
    if (bar || !document.documentElement) return;

    bar = document.createElement('div');
    bar.id = '__dsc_bar';

    const brand = document.createElement('div');
    brand.id = '__dsc_brand';
    brand.appendChild(brandIcon());
    const title = document.createElement('span');
    title.id = '__dsc_title';
    title.textContent = boot.title;
    brand.appendChild(title);

    controls = {
      pin: makeButton('dsc-pin', 'pin', 'togglePin'),
      settings: makeButton('dsc-settings', 'settings', 'openSettings'),
      minimize: makeButton('dsc-minimize', 'minimize', 'minimize'),
      maximize: makeButton('dsc-maximize', 'maximize', 'maximize'),
      close: makeButton('dsc-close', 'close', 'close'),
    };
    const separator = document.createElement('span');
    separator.id = '__dsc_sep';

    const actions = document.createElement('div');
    actions.id = '__dsc_actions';
    actions.append(
      controls.pin,
      controls.settings,
      separator,
      controls.minimize,
      controls.maximize,
      controls.close,
    );

    bar.append(brand, actions);
    bar.addEventListener('mousedown', onBarMouseDown);
    document.documentElement.appendChild(bar);
    applyState();
  }

  window.__dscShell = {
    update(next) {
      if (!next) return;
      Object.assign(state, next);
      applyState();
    },
  };

  try {
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (event) => {
      dark = event.matches;
      applyState();
    });
  } catch (_) {}

  mount();
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mount, { once: true });
  }
  setTimeout(mount, 300);
  setTimeout(mount, 1000);
})();
