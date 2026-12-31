(() => {
  try {
    if (window.top !== window) return;
  } catch (_) {
    return;
  }

  // Init scripts run before page scripts. Capture every platform primitive we use at runtime so
  // later prototype/global overrides on the page cannot observe or forge notice internals.
  const apply = Reflect.apply;
  const create = Object.create;
  const defineProperty = Object.defineProperty;
  const getOwnPropertyDescriptor = Object.getOwnPropertyDescriptor;
  const freeze = Object.freeze;
  const hasOwn = Object.prototype.hasOwnProperty;
  const objectCtor = Object;
  const stringCtor = String;
  const stringFromCharCode = String.fromCharCode;
  const charCodeAt = String.prototype.charCodeAt;
  const slice = String.prototype.slice;
  const toLowerCase = String.prototype.toLowerCase;
  const toUpperCase = String.prototype.toUpperCase;
  const startsWith = String.prototype.startsWith;
  const split = String.prototype.split;
  const join = Array.prototype.join;
  const encode = encodeURIComponent;
  const doc = document;
  const win = window;

  const createElement = Document.prototype.createElement;
  const createElementNS = Document.prototype.createElementNS;
  const textContentSetter = getOwnPropertyDescriptor(Node.prototype, 'textContent').set;
  const appendChild = Node.prototype.appendChild;
  const insertBefore = Node.prototype.insertBefore;
  const removeChild = Node.prototype.removeChild;
  const isConnectedGetter = getOwnPropertyDescriptor(Node.prototype, 'isConnected').get;
  const parentNodeGetter = getOwnPropertyDescriptor(Node.prototype, 'parentNode').get;
  const setAttribute = Element.prototype.setAttribute;
  const removeAttribute = Element.prototype.removeAttribute;
  const getAttribute = Element.prototype.getAttribute;
  const attachShadow = Element.prototype.attachShadow;
  const addEventListener = EventTarget.prototype.addEventListener;
  const preventDefaultProto = Event.prototype.preventDefault;
  const stopPropagationProto = Event.prototype.stopPropagation;
  const bodyGetter = getOwnPropertyDescriptor(Document.prototype, 'body').get;
  const documentElementGetter = getOwnPropertyDescriptor(Document.prototype, 'documentElement').get;

  let innerHeightGetter = null;
  try {
    const heightDesc = getOwnPropertyDescriptor(win, 'innerHeight') ||
      (typeof Window !== 'undefined' ? getOwnPropertyDescriptor(Window.prototype, 'innerHeight') : null);
    if (heightDesc && typeof heightDesc.get === 'function') innerHeightGetter = heightDesc.get;
  } catch (_) {}

  const setTimeoutFn = win.setTimeout;
  const clearTimeoutFn = win.clearTimeout;
  const rafFn = win.requestAnimationFrame;
  const matchMediaFn = win.matchMedia;
  const performanceObj = win.performance;
  const nowFn = performanceObj.now;
  const MutationObserverCtor = win.MutationObserver;
  const moObserve = MutationObserverCtor && MutationObserverCtor.prototype.observe;
  const moDisconnect = MutationObserverCtor && MutationObserverCtor.prototype.disconnect;

  let mqlMatchesGetter = null;
  let mqlAddListener = null;
  if (typeof MediaQueryList !== 'undefined') {
    const matchesDesc = getOwnPropertyDescriptor(MediaQueryList.prototype, 'matches');
    if (matchesDesc && typeof matchesDesc.get === 'function') mqlMatchesGetter = matchesDesc.get;
    mqlAddListener = MediaQueryList.prototype.addListener;
  }

  function call0(fn, self) {
    return apply(fn, self, []);
  }

  function call1(fn, self, a) {
    return apply(fn, self, [a]);
  }

  function call2(fn, self, a, b) {
    return apply(fn, self, [a, b]);
  }

  function call3(fn, self, a, b, c) {
    return apply(fn, self, [a, b, c]);
  }

  function newRecord() {
    return call1(create, objectCtor, null);
  }

  function own(obj, key) {
    if (!obj || (typeof obj !== 'object' && typeof obj !== 'function')) return undefined;
    let desc;
    try {
      desc = call2(getOwnPropertyDescriptor, objectCtor, obj, key);
    } catch (_) {
      return undefined;
    }
    if (!desc) return undefined;
    if (call1(hasOwn, desc, 'value')) return desc.value;
    return undefined;
  }

  /* ---------- frozen action configuration captured at init ---------- */

  let locationRef = null;
  let locationAssign = null;
  let pageOrigin = '';
  try {
    locationRef = win.location;
    if (locationRef) {
      const ownAssign = getOwnPropertyDescriptor(locationRef, 'assign');
      if (ownAssign && typeof ownAssign.value === 'function') locationAssign = ownAssign.value;
      if (!locationAssign && typeof Location !== 'undefined') {
        const protoAssign = getOwnPropertyDescriptor(Location.prototype, 'assign');
        if (protoAssign && typeof protoAssign.value === 'function') locationAssign = protoAssign.value;
      }
      if (!locationAssign && typeof locationRef.assign === 'function') locationAssign = locationRef.assign;
      const ownOrigin = getOwnPropertyDescriptor(locationRef, 'origin');
      if (ownOrigin) {
        if (typeof ownOrigin.value === 'string') pageOrigin = ownOrigin.value;
        else if (typeof ownOrigin.get === 'function') {
          try {
            const value = call0(ownOrigin.get, locationRef);
            if (typeof value === 'string') pageOrigin = value;
          } catch (_) {}
        }
      }
      if (!pageOrigin && typeof locationRef.origin === 'string') pageOrigin = locationRef.origin;
    }
  } catch (_) {}

  let bootActionBase = '';
  let bootOpenAction = '';
  try {
    let boot = own(win, '__dscBoot');
    if (!boot) boot = win.__dscBoot;
    const base = own(boot, 'actionBase');
    if (typeof base === 'string') bootActionBase = base;
    const actions = own(boot, 'actions');
    const open = own(actions, 'openDownload');
    if (typeof open === 'string') bootOpenAction = open;
  } catch (_) {}

  const config = newRecord();
  config.origin = pageOrigin;
  config.actionBase = bootActionBase;
  config.openAction = bootOpenAction;
  config.assign = locationAssign;
  config.location = locationRef;
  call1(freeze, objectCtor, config);

  let darkQuery = null;
  let reduceQuery = null;
  try {
    if (typeof matchMediaFn === 'function') {
      darkQuery = call1(matchMediaFn, win, '(prefers-color-scheme: dark)');
      reduceQuery = call1(matchMediaFn, win, '(prefers-reduced-motion: reduce)');
    }
  } catch (_) {}

  const shadowInit = newRecord();
  shadowInit.mode = 'closed';
  call1(freeze, objectCtor, shadowInit);
  const themeOptions = newRecord();
  themeOptions.attributes = true;
  call1(freeze, objectCtor, themeOptions);

  const HOST_ID = '__dsc_download_stack';
  const HOST_STYLE = 'position:fixed;top:26px;right:26px;left:auto;bottom:auto;width:360px;height:auto;z-index:2147483647;margin:0;padding:0;display:block;box-sizing:border-box;pointer-events:none;';
  const DUR_EXIT = 170;
  const DUR_OVERFLOW_EXIT = 250;
  const DUR_REDUCE = 120;
  const T_DONE = 5000;
  const T_FAILED = 8000;
  const T_LEGACY = 5200;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  let host = null;
  let shadow = null;
  let list = null;
  let live = null;

  let head = null;
  let tail = null;
  let itemCount = 0;
  let exitingHead = null;
  let exitingTail = null;
  let retiredKeys = newRecord();
  let retiredSeq = 0;
  let retiredCount = 0;

  let autoKey = 0;
  let actionSeq = 0;
  let copy = null;
  let mainViewportHeight = 0;
  let paused = false;
  let themeObserver = null;
  let observedBody = null;
  let layoutScheduled = false;
  let layoutId = 0;
  let resizeScheduled = false;

  /* ---------- captured string helpers ---------- */

  function toStr(value) {
    if (typeof value === 'string') return value;
    if (value === null || value === undefined) return '';
    try {
      return call1(stringCtor, null, value);
    } catch (_) {
      return '';
    }
  }

  function numToStr(value) {
    return call1(stringCtor, null, value);
  }

  function isSpaceCode(code) {
    return code === 32 || code === 9 || code === 10 || code === 12 || code === 13;
  }

  function hasClassToken(cls, token) {
    const len = cls.length;
    let i = 0;
    while (i < len) {
      while (i < len && isSpaceCode(call1(charCodeAt, cls, i))) i++;
      const start = i;
      while (i < len && !isSpaceCode(call1(charCodeAt, cls, i))) i++;
      if (i > start) {
        const part = call2(slice, cls, start, i);
        if (part === token) return true;
      }
    }
    return false;
  }

  function isHex32(value) {
    if (typeof value !== 'string' || value.length !== 32) return false;
    for (let i = 0; i < 32; i++) {
      const code = call1(charCodeAt, value, i);
      const digit = code >= 48 && code <= 57;
      const lower = code >= 97 && code <= 102;
      const upper = code >= 65 && code <= 70;
      if (!digit && !lower && !upper) return false;
    }
    return true;
  }

  function sanitizeExt(ext) {
    const text = toStr(ext);
    let out = '';
    let count = 0;
    const len = text.length;
    for (let i = 0; i < len && count < 4; i++) {
      const code = call1(charCodeAt, text, i);
      const digit = code >= 48 && code <= 57;
      const upper = code >= 65 && code <= 90;
      const lower = code >= 97 && code <= 122;
      if (digit || upper || lower) {
        out += call1(stringFromCharCode, null, code);
        count += 1;
      }
    }
    return call1(toUpperCase, out, null);
  }

  function validIcon(icon) {
    if (typeof icon !== 'string') return false;
    try {
      const lower = call0(toLowerCase, icon);
      return Boolean(call1(startsWith, lower, 'data:image/'));
    } catch (_) {
      return false;
    }
  }

  function readString(obj, key) {
    const value = own(obj, key);
    return typeof value === 'string' ? value : '';
  }

  function readCopy(raw) {
    if (!raw || typeof raw !== 'object') return null;
    const next = newRecord();
    next.lang = readString(raw, 'lang');
    next.downloading = readString(raw, 'downloading');
    next.done = readString(raw, 'done');
    next.failed = readString(raw, 'failed');
    next.region = readString(raw, 'region');
    next.openTitle = readString(raw, 'openTitle');
    next.fileFallback = readString(raw, 'fileFallback');
    return next;
  }

  function stateLabel(state) {
    if (!copy || (state !== 'downloading' && state !== 'done' && state !== 'failed')) return '';
    return state === 'downloading' ? copy.downloading : state === 'done' ? copy.done : copy.failed;
  }

  function openLabel(name) {
    const label = name || (copy ? copy.fileFallback : '');
    if (!copy || !copy.openTitle) return label;
    return call1(join, call2(split, copy.openTitle, '{name}'), label);
  }

  function readToken(actions) {
    if (!actions || typeof actions !== 'object') return '';
    const token = own(actions, 'open');
    return isHex32(token) ? token : '';
  }

  /* ---------- timing / viewport helpers ---------- */

  function later(fn, ms) {
    return call2(setTimeoutFn, win, fn, ms);
  }

  function cancelLater(id) {
    if (id) call1(clearTimeoutFn, win, id);
  }

  function nowMs() {
    try {
      return call0(nowFn, performanceObj);
    } catch (_) {
      return 0;
    }
  }

  function requestFrame(fn) {
    if (typeof rafFn === 'function') return call1(rafFn, win, fn);
    return later(fn, 16);
  }

  function queryMatches(query) {
    if (!query || !mqlMatchesGetter) return false;
    try {
      return Boolean(call0(mqlMatchesGetter, query));
    } catch (_) {
      return false;
    }
  }

  function reduceMotion() {
    return queryMatches(reduceQuery);
  }

  function viewportHeight() {
    if (mainViewportHeight > 0) return mainViewportHeight;
    if (!innerHeightGetter) return 0;
    try {
      const value = call0(innerHeightGetter, win);
      return typeof value === 'number' ? value : 0;
    } catch (_) {
      return 0;
    }
  }

  function maxVisible() {
    const height = viewportHeight();
    return height < 560 ? 1 : 2;
  }

  const setMainViewport = function (height) {
    if (typeof height !== 'number' || !(height > 0)) return;
    if (height === mainViewportHeight) return;
    mainViewportHeight = height;
    onResize();
  };

  /* ---------- DOM helpers (captured natives only) ---------- */

  function docBody() {
    try {
      return call0(bodyGetter, doc);
    } catch (_) {
      return null;
    }
  }

  function docElement() {
    try {
      return call0(documentElementGetter, doc);
    } catch (_) {
      return null;
    }
  }

  function nodeConnected(node) {
    if (!node) return false;
    try {
      return Boolean(call0(isConnectedGetter, node));
    } catch (_) {
      return false;
    }
  }

  function nodeParent(node) {
    if (!node) return null;
    try {
      return call0(parentNodeGetter, node);
    } catch (_) {
      return null;
    }
  }

  function setText(node, value) {
    call1(textContentSetter, node, value === null || value === undefined ? '' : value);
  }

  function makeEl(tag, cls) {
    const node = call1(createElement, doc, tag);
    if (cls) call2(setAttribute, node, 'class', cls);
    return node;
  }

  function setOptionalAttr(node, name, value) {
    if (value) call2(setAttribute, node, name, value);
    else call1(removeAttribute, node, name);
  }

  /* ---------- static SVG glyphs ---------- */

  function svgRoot(width, height, viewBox, strokeWidth) {
    const svg = call2(createElementNS, doc, SVG_NS, 'svg');
    call2(setAttribute, svg, 'width', width);
    call2(setAttribute, svg, 'height', height);
    call2(setAttribute, svg, 'viewBox', viewBox);
    call2(setAttribute, svg, 'fill', 'none');
    call2(setAttribute, svg, 'aria-hidden', 'true');
    if (strokeWidth) {
      call2(setAttribute, svg, 'stroke', 'currentColor');
      call2(setAttribute, svg, 'stroke-width', strokeWidth);
      call2(setAttribute, svg, 'stroke-linecap', 'round');
      call2(setAttribute, svg, 'stroke-linejoin', 'round');
    }
    return svg;
  }

  function addPath(svg, d) {
    const path = call2(createElementNS, doc, SVG_NS, 'path');
    call2(setAttribute, path, 'd', d);
    call1(appendChild, svg, path);
  }

  function svgDoc() {
    const svg = svgRoot('18', '18', '0 0 16 16', '1.25');
    addPath(svg, 'M4 2.2h5l3 3v8.6H4V2.2Z');
    addPath(svg, 'M9 2.2v3h3');
    return svg;
  }

  function svgBang() {
    const svg = svgRoot('10', '10', '0 0 10 10', null);
    const path = call2(createElementNS, doc, SVG_NS, 'path');
    call2(setAttribute, path, 'd', 'M5 2.1v3.5');
    call2(setAttribute, path, 'stroke', 'currentColor');
    call2(setAttribute, path, 'stroke-width', '1.4');
    call2(setAttribute, path, 'stroke-linecap', 'round');
    call1(appendChild, svg, path);
    const dot = call2(createElementNS, doc, SVG_NS, 'circle');
    call2(setAttribute, dot, 'cx', '5');
    call2(setAttribute, dot, 'cy', '7.7');
    call2(setAttribute, dot, 'r', '.75');
    call2(setAttribute, dot, 'fill', 'currentColor');
    call1(appendChild, svg, dot);
    return svg;
  }

  function svgCheck() {
    const svg = svgRoot('10', '10', '0 0 10 10', null);
    const path = call2(createElementNS, doc, SVG_NS, 'path');
    call2(setAttribute, path, 'd', 'M2.2 5.3 4.2 7.2 7.8 3.1');
    call2(setAttribute, path, 'stroke', 'currentColor');
    call2(setAttribute, path, 'stroke-width', '1.5');
    call2(setAttribute, path, 'stroke-linecap', 'round');
    call2(setAttribute, path, 'stroke-linejoin', 'round');
    call1(appendChild, svg, path);
    return svg;
  }

  /* ---------- shadow stylesheet (motion is CSS only) ---------- */

  const CSS_TEXT = `
:host {
  --dsc-dl-bg: #ffffff;
  --dsc-dl-fg: #0f1115;
  --dsc-dl-fg2: #61666b;
  --dsc-dl-hover: rgba(38, 49, 72, 0.06);
  --dsc-dl-active: rgba(38, 49, 72, 0.1);
  --dsc-dl-accent: #3964fe;
  --dsc-dl-error: #ec1313;
  --dsc-dl-border: rgba(0, 0, 0, 0.1);
  --dsc-dl-shadow: 0 0 0 0.5px rgba(0, 0, 0, 0.07), 0 2px 6px rgba(0, 0, 0, 0.05), 0 6px 14px rgba(0, 0, 0, 0.08);
  --dsc-dl-halo: #ffffff;
  position: fixed;
  top: 26px;
  right: 26px;
  z-index: 2147483647;
  width: 360px;
  display: block;
  margin: 0;
  padding: 0;
  pointer-events: none;
  direction: ltr;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei UI", "Microsoft YaHei", sans-serif;
  font-size: 13px;
  line-height: 18px;
  font-weight: 400;
  color: var(--dsc-dl-fg);
  text-align: left;
  -webkit-font-smoothing: antialiased;
  -webkit-user-select: none;
  user-select: none;
}
:host([data-theme="dark"]) {
  --dsc-dl-bg: #2c2c2e;
  --dsc-dl-fg: #f9fafb;
  --dsc-dl-fg2: #cfd3d6;
  --dsc-dl-hover: rgba(255, 255, 255, 0.08);
  --dsc-dl-active: rgba(255, 255, 255, 0.14);
  --dsc-dl-accent: #5686fe;
  --dsc-dl-error: #f25a5a;
  --dsc-dl-border: rgba(255, 255, 255, 0.12);
  --dsc-dl-shadow: 0 0 0 0.5px rgba(255, 255, 255, 0.14), 0 2px 6px rgba(0, 0, 0, 0.22), 0 6px 14px rgba(0, 0, 0, 0.2);
  --dsc-dl-halo: #2c2c2e;
}
:host, :host * { box-sizing: border-box; }
:host *::before, :host *::after { box-sizing: border-box; }
[hidden] { display: none !important; }
button {
  appearance: none;
  -webkit-appearance: none;
  margin: 0;
  padding: 0;
  border: 0;
  background: transparent;
  font: inherit;
  color: inherit;
  cursor: pointer;
}
button:focus { outline: none; }
button:focus-visible { outline: 2px solid var(--dsc-dl-accent); outline-offset: -2px; }
.dsc-dl-list {
  position: relative;
  width: 100%;
  margin: 0;
  padding: 0;
  list-style: none;
  pointer-events: none;
}
.dsc-dl-list[data-count="1"] { height: 56px; }
.dsc-dl-list[data-count="2"] { height: 120px; }
.dsc-dl-slot {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 64px;
  padding-bottom: 8px;
  z-index: 1;
  pointer-events: none;
  transition: transform 250ms cubic-bezier(0.22, 1, 0.36, 1);
  will-change: transform;
}
.dsc-dl-slot[data-index="0"] { transform: translateY(0px); }
.dsc-dl-slot[data-index="1"] { transform: translateY(64px); }
.dsc-dl-slot[data-index="2"] { transform: translateY(128px); }
.dsc-dl-slot[data-index="3"] { transform: translateY(192px); }
.dsc-dl-slot[data-index="4"] { transform: translateY(256px); }
.dsc-dl-slot[data-fresh] { transition: none !important; }
.dsc-dl-slot[data-exiting] {
  z-index: 0;
  transition: none;
  pointer-events: none;
}
.dsc-dl-slot[data-exiting] .dsc-dl-card { pointer-events: none; }
.dsc-dl-slot[data-exiting="overflow"] {
  transition: transform 250ms cubic-bezier(0.22, 1, 0.36, 1);
  z-index: 0;
  pointer-events: none;
}
.dsc-dl-card {
  position: relative;
  width: 100%;
  height: 56px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 16px;
  background: var(--dsc-dl-bg);
  background: color-mix(in srgb, var(--dsc-dl-bg) 88%, transparent);
  -webkit-backdrop-filter: blur(24px) saturate(1.5);
  backdrop-filter: blur(24px) saturate(1.5);
  box-shadow: var(--dsc-dl-shadow);
  color: var(--dsc-dl-fg);
  pointer-events: auto;
}
@supports not ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))) {
  .dsc-dl-card { background: var(--dsc-dl-bg); }
}
.dsc-dl-main {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 14px;
  border-radius: 16px;
  background: transparent;
  color: inherit;
  text-align: left;
  font: inherit;
  transition: background-color 120ms ease;
}
button.dsc-dl-main { cursor: pointer; }
button.dsc-dl-main:hover { background: var(--dsc-dl-hover); }
button.dsc-dl-main:active { background: var(--dsc-dl-active); }
button.dsc-dl-main:focus-visible {
  outline: 2px solid var(--dsc-dl-accent);
  outline-offset: -2px;
  border-radius: 16px;
}
.dsc-dl-icon {
  position: relative;
  flex: none;
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
}
.dsc-dl-img {
  display: block;
  width: 36px;
  height: 36px;
  object-fit: contain;
  pointer-events: none;
  -webkit-user-drag: none;
}
.dsc-dl-tile {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: 9px;
  background: var(--dsc-dl-hover);
  box-shadow: inset 0 0 0 0.5px var(--dsc-dl-border);
  color: var(--dsc-dl-fg2);
  font-size: 10px;
  line-height: 12px;
  font-weight: 600;
  letter-spacing: 0.02em;
}
.dsc-dl-tile svg { display: block; color: var(--dsc-dl-fg2); }
.dsc-dl-badge {
  position: absolute;
  right: -2px;
  bottom: -2px;
  width: 16px;
  height: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  pointer-events: none;
  box-shadow: 0 0 0 2px var(--dsc-dl-halo);
  color: #ffffff;
}
.dsc-dl-badge--spin::before {
  content: "";
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid rgba(57, 100, 254, 0.24);
  border: 2px solid color-mix(in srgb, var(--dsc-dl-accent) 24%, transparent);
  border-top-color: var(--dsc-dl-accent);
  animation: dsc-dl-spin 0.9s linear infinite;
}
.dsc-dl-badge--done { background: var(--dsc-dl-accent); }
.dsc-dl-badge--error { background: var(--dsc-dl-error); }
.dsc-dl-badge svg { display: block; }
@keyframes dsc-dl-spin { to { transform: rotate(360deg); } }
@keyframes dsc-dl-badge-pop {
  from { opacity: 0; transform: scale(0.7); }
  to { opacity: 1; transform: scale(1); }
}
.dsc-dl-badge--pop { animation: dsc-dl-badge-pop 170ms cubic-bezier(0.22, 1, 0.36, 1); }
.dsc-dl-text {
  flex: 1 1 auto;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.dsc-dl-name {
  display: block;
  font-size: 13px;
  line-height: 18px;
  font-weight: 500;
  letter-spacing: 0.005em;
  color: var(--dsc-dl-fg);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.dsc-dl-sr {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
.dsc-dl-sub {
  display: flex;
  align-items: center;
  min-width: 0;
  height: 16px;
  font-size: 12px;
  line-height: 16px;
  font-weight: 400;
  color: var(--dsc-dl-fg2);
}
@keyframes dsc-dl-sub-fade { from { opacity: 0.35; } to { opacity: 1; } }
.dsc-dl-sub--fade { animation: dsc-dl-sub-fade 160ms cubic-bezier(0.4, 0, 0.2, 1); }
.dsc-dl-folder {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  direction: rtl;
  text-align: left;
}
.dsc-dl-slot[data-state="legacy"] .dsc-dl-card {
  display: flex;
  align-items: center;
  padding: 0 14px;
}
.dsc-dl-legacy {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  line-height: 18px;
  font-weight: 500;
  letter-spacing: 0.005em;
  color: var(--dsc-dl-fg);
}
.dsc-dl-live {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
  border: 0;
}
@keyframes dsc-dl-enter {
  from { opacity: 0; transform: translateY(-12px) scale(0.985); }
  to { opacity: 1; transform: translateY(0px) scale(1); }
}
@keyframes dsc-dl-exit {
  from { opacity: 1; transform: translateY(0px) scale(1); }
  to { opacity: 0; transform: translateY(4px) scale(0.985); }
}
@keyframes dsc-dl-exit-overflow {
  from { opacity: 1; transform: translateY(0px) scale(1); }
  to { opacity: 0; transform: translateY(4px) scale(0.985); }
}
.dsc-dl-slot[data-enter="run"] .dsc-dl-card { animation: dsc-dl-enter 250ms cubic-bezier(0.22, 1, 0.36, 1) both; }
.dsc-dl-slot[data-exiting] .dsc-dl-card { animation: dsc-dl-exit 170ms cubic-bezier(0.4, 0, 1, 1) both; }
.dsc-dl-slot[data-exiting="overflow"] .dsc-dl-card { animation: dsc-dl-exit-overflow 240ms cubic-bezier(0.4, 0, 1, 1) both; }
@keyframes dsc-dl-enter-reduce { from { opacity: 0; } to { opacity: 1; } }
@keyframes dsc-dl-exit-reduce { from { opacity: 1; } to { opacity: 0; } }
@keyframes dsc-dl-pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.45; } }
@media (prefers-reduced-motion: reduce) {
  .dsc-dl-slot { transition: none !important; }
  .dsc-dl-slot[data-enter="run"] .dsc-dl-card { animation: dsc-dl-enter-reduce 120ms linear both !important; }
  .dsc-dl-slot[data-exiting] .dsc-dl-card { animation: dsc-dl-exit-reduce 120ms linear both !important; }
  .dsc-dl-badge--spin::before { animation: dsc-dl-pulse 1.6s ease-in-out infinite !important; }
  .dsc-dl-badge--pop, .dsc-dl-sub--fade { animation: none !important; }
  button.dsc-dl-main { transition: none !important; }
}
`;

  /* ---------- shell / theme ---------- */

  function buildShell() {
    host = makeEl('section');
    call2(setAttribute, host, 'id', HOST_ID);
    call2(setAttribute, host, 'role', 'region');
    call2(setAttribute, host, 'style', HOST_STYLE);

    shadow = call1(attachShadow, host, shadowInit);

    const styleEl = makeEl('style');
    setText(styleEl, CSS_TEXT);
    call1(appendChild, shadow, styleEl);

    list = makeEl('div', 'dsc-dl-list');
    call2(setAttribute, list, 'role', 'list');
    call2(setAttribute, list, 'data-count', '0');
    call1(appendChild, shadow, list);

    live = makeEl('div', 'dsc-dl-live');
    call2(setAttribute, live, 'role', 'status');
    call2(setAttribute, live, 'aria-live', 'polite');
    call2(setAttribute, live, 'aria-atomic', 'true');
    call1(appendChild, shadow, live);

    paused = false;
    syncTheme();
  }

  function resetRuntime() {
    let cur = head;
    while (cur) {
      const next = cur.next;
      clearItemTimers(cur);
      cur = next;
    }
    let exiting = exitingHead;
    while (exiting) {
      const nextExiting = exiting.exitNext;
      clearItemTimers(exiting);
      exiting.exitNext = null;
      exiting.exitPrev = null;
      exiting = nextExiting;
    }
    head = null;
    tail = null;
    itemCount = 0;
    exitingHead = null;
    exitingTail = null;
    retiredKeys = newRecord();
    retiredSeq = 0;
    retiredCount = 0;
    layoutScheduled = false;
    layoutId += 1;
    paused = false;
    host = null;
    shadow = null;
    list = null;
    live = null;
    if (themeObserver) {
      try {
        call0(moDisconnect, themeObserver);
      } catch (_) {}
      themeObserver = null;
      observedBody = null;
    }
  }

  function ensureShell() {
    const body = docBody();
    if (host && nodeConnected(host)) {
      if (body && nodeParent(host) !== body) call1(appendChild, body, host);
      observeTheme();
      return;
    }
    resetRuntime();
    buildShell();
    const parent = body || docElement();
    if (parent) call1(appendChild, parent, host);
    observeTheme();
  }

  function detectDark() {
    const body = docBody();
    if (body) {
      if (call1(getAttribute, body, 'data-ds-dark-theme') !== null) return true;
      const cls = call1(getAttribute, body, 'class');
      if (typeof cls === 'string') {
        if (hasClassToken(cls, 'dark')) return true;
        if (hasClassToken(cls, 'light')) return false;
      }
    }
    return queryMatches(darkQuery);
  }

  function syncHostCopy() {
    if (!host) return;
    const root = docElement();
    const lang = (copy && copy.lang) || (root ? call1(getAttribute, root, 'lang') : null);
    if (typeof lang === 'string' && lang) call2(setAttribute, host, 'lang', lang);
    else call1(removeAttribute, host, 'lang');
    if (copy && copy.region) call2(setAttribute, host, 'aria-label', copy.region);
    else call1(removeAttribute, host, 'aria-label');
  }

  function syncTheme() {
    if (!host) return;
    const dark = detectDark();
    call2(setAttribute, host, 'data-theme', dark ? 'dark' : 'light');
    syncHostCopy();
  }

  function observeTheme() {
    if (!host) return;
    const body = docBody();
    if (!body) {
      syncTheme();
      return;
    }
    if (!themeObserver && MutationObserverCtor) {
      themeObserver = new MutationObserverCtor(function () {
        if (!host) return;
        if (observedBody !== docBody()) observeTheme();
        else syncTheme();
      });
    }
    if (themeObserver && observedBody !== body) {
      try {
        if (moDisconnect) call0(moDisconnect, themeObserver);
      } catch (_) {}
      try {
        if (moObserve) call2(moObserve, themeObserver, body, themeOptions);
      } catch (_) {}
      observedBody = body;
    }
    syncTheme();
  }

  /* ---------- linked item list ---------- */

  function appendExiting(it) {
    it.exitPrev = exitingTail;
    it.exitNext = null;
    if (exitingTail) exitingTail.exitNext = it;
    else exitingHead = it;
    exitingTail = it;
  }

  function unlinkExiting(it) {
    if (it.exitPrev) it.exitPrev.exitNext = it.exitNext;
    else exitingHead = it.exitNext;
    if (it.exitNext) it.exitNext.exitPrev = it.exitPrev;
    else exitingTail = it.exitPrev;
    it.exitPrev = null;
    it.exitNext = null;
  }

  function findItemByKey(key) {
    let cur = head;
    while (cur) {
      if (!cur.exiting && cur.key === key) return cur;
      cur = cur.next;
    }
    return null;
  }

  function findExitingByKey(key) {
    let cur = exitingHead;
    while (cur) {
      if (cur.key === key) return cur;
      cur = cur.exitNext;
    }
    return null;
  }

  function rememberRetired(key) {
    if (!key || !startsWith.call(key, 'id:')) return;
    const slot = numToStr(retiredSeq % 48);
    retiredKeys[slot] = key;
    retiredSeq += 1;
    if (retiredCount < 48) retiredCount += 1;
  }

  function isRetired(key) {
    if (!key) return false;
    for (let i = 0; i < retiredCount; i += 1) {
      if (retiredKeys[numToStr(i)] === key) return true;
    }
    return false;
  }

  function syncLayout() {
    if (!list) return;
    let cur = head;
    let index = 0;
    let hasFresh = false;
    while (cur) {
      cur.index = index;
      call2(setAttribute, cur.slot, 'data-index', numToStr(index));
      if (cur.freshSlot) hasFresh = true;
      index += 1;
      cur = cur.next;
    }
    call2(setAttribute, list, 'data-count', numToStr(itemCount));
    updateOverlayHeight();
    if (hasFresh) requestFrame(releaseFreshSlots);
  }

  function updateOverlayHeight() {
    if (!host) return;
    let needed = itemCount > 0 ? itemCount * 64 - 8 : 0;
    let cur = exitingHead;
    while (cur) {
      const index = cur.exitIndex >= 0 ? cur.exitIndex : 0;
      const bottom = index * 64 + 56;
      if (bottom > needed) needed = bottom;
      cur = cur.exitNext;
    }
    call2(setAttribute, host, 'data-overlay-height', numToStr(needed));
  }

  function releaseFreshSlots() {
    let cur = head;
    while (cur) {
      if (cur.freshSlot) {
        cur.freshSlot = false;
        call1(removeAttribute, cur.slot, 'data-fresh');
      }
      cur = cur.next;
    }
  }

  function scheduleLayout() {
    if (layoutScheduled) return;
    layoutScheduled = true;
    const id = (layoutId += 1);
    requestFrame(function () {
      if (!layoutScheduled || id !== layoutId) return;
      layoutScheduled = false;
      syncLayout();
    });
  }

  /* ---------- timers / pause ---------- */

  function clearItemTimers(it) {
    if (it.timer) {
      cancelLater(it.timer);
      it.timer = 0;
    }
    if (it.badgeTimer) {
      cancelLater(it.badgeTimer);
      it.badgeTimer = 0;
    }
    if (it.subTimer) {
      cancelLater(it.subTimer);
      it.subTimer = 0;
    }
    if (it.enterTimer) {
      cancelLater(it.enterTimer);
      it.enterTimer = 0;
    }
    if (it.exitTimer) {
      cancelLater(it.exitTimer);
      it.exitTimer = 0;
    }
  }

  function startItemTimer(it) {
    if (it.timer || it.exiting || it.removed || it.state === 'downloading' || !(it.remaining > 0)) return;
    it.startedAt = nowMs();
    it.timer = later(function () {
      it.timer = 0;
      it.remaining = 0;
      removeItem(it);
    }, it.remaining);
  }

  function pauseItem(it) {
    if (!it.timer) return;
    cancelLater(it.timer);
    it.timer = 0;
    const elapsed = nowMs() - it.startedAt;
    it.remaining = Math.max(0, it.remaining - elapsed);
    if (it.remaining <= 0) {
      later(function () {
        if (!it.exiting && !it.removed) removeItem(it);
      }, 0);
    }
  }

  function resumeItem(it) {
    if (it.exiting || it.removed) return;
    if (it.remaining > 0) startItemTimer(it);
    else if (it.state !== 'downloading') {
      later(function () {
        if (!it.exiting && !it.removed) removeItem(it);
      }, 0);
    }
  }

  function schedule(it) {
    if (it.timer) {
      cancelLater(it.timer);
      it.timer = 0;
    }
    if (it.state === 'downloading') {
      it.remaining = 0;
      return;
    }
    it.remaining = it.state === 'failed' ? T_FAILED : it.state === 'done' ? T_DONE : T_LEGACY;
    if (!paused) startItemTimer(it);
  }

  function anyItemActive() {
    let cur = head;
    while (cur) {
      if (cur.hovered || cur.focused) return true;
      cur = cur.next;
    }
    return false;
  }

  function updatePaused() {
    const next = anyItemActive();
    if (paused === next) return;
    paused = next;
    let cur = head;
    while (cur) {
      const nextItem = cur.next;
      if (next) pauseItem(cur);
      else resumeItem(cur);
      cur = nextItem;
    }
  }

  function setItemHover(it, on) {
    it.hovered = on;
    updatePaused();
  }

  function setItemFocus(it, on) {
    it.focused = on;
    updatePaused();
  }

  /* ---------- removal / eviction ---------- */

  function finishExit(it) {
    if (it.removed) return;
    it.removed = true;
    clearItemTimers(it);
    if (it.exitPrev || it.exitNext || exitingHead === it) unlinkExiting(it);
    if (list) {
      try {
        call1(removeChild, list, it.slot);
      } catch (_) {}
    }
    rememberRetired(it.key);
    updateOverlayHeight();
  }

  function detach(it, overflow) {
    if (it.exiting || it.removed) return;
    it.exiting = true;
    it.hovered = false;
    it.focused = false;
    clearItemTimers(it);

    if (it.prev) it.prev.next = it.next;
    else head = it.next;
    if (it.next) it.next.prev = it.prev;
    else tail = it.prev;
    it.prev = null;
    it.next = null;
    itemCount -= 1;
    if (list) call2(setAttribute, list, 'data-count', numToStr(itemCount));
    updatePaused();

    if (it.index < 0) {
      finishExit(it);
      scheduleLayout();
      return;
    }
    call2(setAttribute, it.slot, 'data-exiting', overflow ? 'overflow' : '');
    it.exitIndex = overflow ? maxVisible() : it.index;
    if (overflow) call2(setAttribute, it.slot, 'data-index', numToStr(it.exitIndex));
    call2(setAttribute, it.slot, 'aria-hidden', 'true');
    call2(setAttribute, it.slot, 'inert', '');
    appendExiting(it);
    updateOverlayHeight();
    const delay = reduceMotion() ? DUR_REDUCE + 40 : overflow ? DUR_OVERFLOW_EXIT + 40 : DUR_EXIT + 40;
    it.exitTimer = later(function () {
      it.exitTimer = 0;
      finishExit(it);
    }, delay);
    scheduleLayout();
  }

  function removeItem(it) {
    if (it.exiting || it.removed) return;
    detach(it, false);
  }

  function evictOverflow() {
    const limit = maxVisible();
    while (itemCount > limit) {
      let victim = null;
      let cur = tail;
      while (cur && cur !== head) {
        if (cur.state !== 'downloading') {
          victim = cur;
          break;
        }
        cur = cur.prev;
      }
      if (!victim) victim = tail;
      if (!victim) break;
      detach(victim, true);
    }
  }

  function onResize() {
    if (resizeScheduled) return;
    resizeScheduled = true;
    requestFrame(function () {
      resizeScheduled = false;
      if (!host || !nodeConnected(host)) return;
      if (itemCount <= maxVisible()) return;
      evictOverflow();
    });
  }

  /* ---------- DOM builders ---------- */

  function createVisual(it) {
    if (it.icon && validIcon(it.icon)) {
      const img = makeEl('img', 'dsc-dl-img');
      call2(setAttribute, img, 'src', it.icon);
      call2(setAttribute, img, 'alt', '');
      call2(setAttribute, img, 'draggable', 'false');
      call2(addEventListener, img, 'error', function () {
        if (!it.removed && it.visual === img) {
          it.icon = '';
          renderVisual(it);
        }
      });
      return img;
    }
    const tile = makeEl('span', 'dsc-dl-tile');
    const ext = sanitizeExt(it.ext);
    if (ext) setText(tile, ext);
    else call1(appendChild, tile, svgDoc());
    return tile;
  }

  function renderVisual(it) {
    if (!it.iconBox) return;
    const next = createVisual(it);
    const prev = it.visual;
    call2(insertBefore, it.iconBox, next, prev);
    call1(removeChild, it.iconBox, prev);
    it.visual = next;
  }

  function setBadge(it, state, animate) {
    const badge = it.badge;
    if (!badge) return;
    if (it.badgeTimer) {
      cancelLater(it.badgeTimer);
      it.badgeTimer = 0;
    }
    let baseClass = 'dsc-dl-badge';
    let icon = null;
    if (state === 'downloading') {
      baseClass += ' dsc-dl-badge--spin';
    } else if (state === 'failed') {
      baseClass += ' dsc-dl-badge--error';
      icon = svgBang();
    } else {
      baseClass += ' dsc-dl-badge--done';
      icon = svgCheck();
    }
    setText(badge, '');
    if (icon) call1(appendChild, badge, icon);
    let cls = baseClass;
    if (animate && icon && !reduceMotion()) {
      cls += ' dsc-dl-badge--pop';
      it.badgeTimer = later(function () {
        it.badgeTimer = 0;
        if (!it.removed) call2(setAttribute, badge, 'class', baseClass);
      }, 200);
    }
    call2(setAttribute, badge, 'class', cls);
  }

  function refreshText(it) {
    setText(it.nameEl, it.name);
    setOptionalAttr(it.nameEl, 'title', it.name);
    setText(it.folderBdi, it.folder);
    setOptionalAttr(it.folderEl, 'title', it.folder);
    refreshStatus(it);
    if (it.folder) {
      call1(removeAttribute, it.subEl, 'hidden');
      call1(removeAttribute, it.folderEl, 'hidden');
    } else {
      call2(setAttribute, it.subEl, 'hidden', '');
      call2(setAttribute, it.folderEl, 'hidden', '');
    }
  }

  function refreshStatus(it) {
    if (!it.srEl) return;
    setText(it.srEl, it.state === 'done' || it.state === 'legacy' ? '' : stateLabel(it.state));
  }

  function attachCardPause(card, it) {
    call2(addEventListener, card, 'pointerenter', function () {
      setItemHover(it, true);
    });
    call2(addEventListener, card, 'pointerleave', function () {
      setItemHover(it, false);
    });
    call2(addEventListener, card, 'focusin', function () {
      setItemFocus(it, true);
    });
    call2(addEventListener, card, 'focusout', function () {
      setItemFocus(it, false);
    });
  }

  function sendAction(it) {
    const token = it.tokenOpen;
    if (!isHex32(token)) return;
    const cfg = config;
    if (!cfg.openAction || !cfg.actionBase || !cfg.origin) return;
    if (typeof cfg.assign !== 'function' || !cfg.location) return;
    actionSeq += 1;
    const url =
      cfg.origin +
      cfg.actionBase +
      cfg.openAction +
      '?token=' +
      call1(encode, win, token) +
      '&t=' +
      numToStr(actionSeq);
    try {
      call1(cfg.assign, cfg.location, url);
    } catch (_) {}
  }

  function setMainLabel(el, it) {
    const label = openLabel(it.name);
    setOptionalAttr(el, 'title', label);
    setOptionalAttr(el, 'aria-label', label);
  }

  function buildMain(it) {
    const isButton = it.state === 'done';
    const main = makeEl(isButton ? 'button' : 'div', 'dsc-dl-main');
    if (isButton) {
      call2(setAttribute, main, 'type', 'button');
      setMainLabel(main, it);
      call2(addEventListener, main, 'click', function (event) {
        call0(preventDefaultProto, event);
        call0(stopPropagationProto, event);
        sendAction(it);
      });
    }
    call1(appendChild, main, it.iconBox);
    call1(appendChild, main, it.textEl);
    return main;
  }

  function ensureMain(it) {
    const wantButton = it.state === 'done';
    if (wantButton === it.isMainButton) {
      if (wantButton) setMainLabel(it.mainEl, it);
      return;
    }
    const next = buildMain(it);
    call2(insertBefore, it.card, next, it.mainEl);
    call1(removeChild, it.card, it.mainEl);
    it.mainEl = next;
    it.isMainButton = wantButton;
  }

  function buildStructuredItem(it) {
    const slot = makeEl('div', 'dsc-dl-slot');
    call2(setAttribute, slot, 'role', 'listitem');
    call2(setAttribute, slot, 'data-state', it.state);
    call2(setAttribute, slot, 'data-enter', 'run');
    call2(setAttribute, slot, 'data-fresh', '');
    const card = makeEl('div', 'dsc-dl-card');
    it.slot = slot;
    it.card = card;

    const iconBox = makeEl('span', 'dsc-dl-icon');
    it.iconBox = iconBox;
    it.visual = createVisual(it);
    call1(appendChild, iconBox, it.visual);
    it.badge = makeEl('span', 'dsc-dl-badge');
    call2(setAttribute, it.badge, 'aria-hidden', 'true');
    call1(appendChild, iconBox, it.badge);
    setBadge(it, it.state, false);

    const textEl = makeEl('span', 'dsc-dl-text');
    it.textEl = textEl;
    const nameEl = makeEl('span', 'dsc-dl-name');
    it.nameEl = nameEl;
    const subEl = makeEl('span', 'dsc-dl-sub');
    it.subEl = subEl;
    const srEl = makeEl('span', 'dsc-dl-sr');
    it.srEl = srEl;
    const folderEl = makeEl('span', 'dsc-dl-folder');
    it.folderEl = folderEl;
    const bdi = makeEl('bdi');
    call2(setAttribute, bdi, 'dir', 'ltr');
    it.folderBdi = bdi;
    call1(appendChild, folderEl, bdi);
    call1(appendChild, subEl, folderEl);
    call1(appendChild, textEl, nameEl);
    call1(appendChild, textEl, subEl);
    call1(appendChild, textEl, srEl);
    refreshText(it);

    it.mainEl = null;
    it.isMainButton = false;
    const main = buildMain(it);
    it.mainEl = main;
    it.isMainButton = it.state === 'done';
    call1(appendChild, card, main);
    call1(appendChild, slot, card);
    attachCardPause(card, it);
  }

  function buildLegacyDom(it, text) {
    const slot = makeEl('div', 'dsc-dl-slot');
    call2(setAttribute, slot, 'role', 'listitem');
    call2(setAttribute, slot, 'data-state', 'legacy');
    call2(setAttribute, slot, 'data-enter', 'run');
    call2(setAttribute, slot, 'data-fresh', '');
    const card = makeEl('div', 'dsc-dl-card');
    const msg = makeEl('span', 'dsc-dl-legacy');
    setText(msg, text);
    setOptionalAttr(msg, 'title', text);
    call1(appendChild, card, msg);
    call1(appendChild, slot, card);
    it.slot = slot;
    it.card = card;
    attachCardPause(card, it);
  }

  /* ---------- item lifecycle ---------- */

  function createStructuredItem(payload, state, key) {
    const it = newRecord();
    it.key = key;
    it.state = state;
    it.name = readString(payload, 'name');
    it.folder = readString(payload, 'folder');
    it.ext = readString(payload, 'ext');
    const icon = own(payload, 'icon');
    it.icon = validIcon(icon) ? icon : '';
    it.tokenOpen = readToken(own(payload, 'actions'));
    it.timer = 0;
    it.remaining = 0;
    it.startedAt = 0;
    it.badgeTimer = 0;
    it.subTimer = 0;
    it.enterTimer = 0;
    it.exitTimer = 0;
    it.exiting = false;
    it.removed = false;
    it.freshSlot = true;
    it.hovered = false;
    it.focused = false;
    it.index = -1;
    it.exitIndex = -1;
    it.prev = null;
    it.next = null;
    it.exitPrev = null;
    it.exitNext = null;
    it.slot = null;
    it.card = null;
    it.iconBox = null;
    it.visual = null;
    it.badge = null;
    it.textEl = null;
    it.nameEl = null;
    it.subEl = null;
    it.folderEl = null;
    it.folderBdi = null;
    it.mainEl = null;
    it.isMainButton = false;
    buildStructuredItem(it);
    return it;
  }

  function createLegacyItem(text) {
    const it = newRecord();
    it.key = 'auto:' + numToStr((autoKey += 1));
    it.state = 'legacy';
    it.name = '';
    it.folder = '';
    it.ext = '';
    it.icon = '';
    it.tokenOpen = '';
    it.timer = 0;
    it.remaining = 0;
    it.startedAt = 0;
    it.badgeTimer = 0;
    it.subTimer = 0;
    it.enterTimer = 0;
    it.exitTimer = 0;
    it.exiting = false;
    it.removed = false;
    it.freshSlot = true;
    it.hovered = false;
    it.focused = false;
    it.index = -1;
    it.exitIndex = -1;
    it.prev = null;
    it.next = null;
    it.exitPrev = null;
    it.exitNext = null;
    it.slot = null;
    it.card = null;
    it.iconBox = null;
    it.visual = null;
    it.badge = null;
    it.textEl = null;
    it.nameEl = null;
    it.subEl = null;
    it.folderEl = null;
    it.folderBdi = null;
    it.srEl = null;
    it.mainEl = null;
    it.isMainButton = false;
    buildLegacyDom(it, text);
    return it;
  }

  function insertNewItem(it) {
    // Existing fresh cards must be allowed to transition down when a new card replaces them.
    let existing = head;
    while (existing) {
      if (existing.freshSlot) {
        existing.freshSlot = false;
        call1(removeAttribute, existing.slot, 'data-fresh');
      }
      existing = existing.next;
    }
    call2(insertBefore, list, it.slot, head ? head.slot : null);
    it.prev = null;
    it.next = head;
    if (head) head.prev = it;
    else tail = it;
    head = it;
    itemCount += 1;
    const enterDelay = reduceMotion() ? DUR_REDUCE + 30 : 280;
    it.enterTimer = later(function () {
      it.enterTimer = 0;
      if (!it.removed) call1(removeAttribute, it.slot, 'data-enter');
    }, enterDelay);
    syncLayout();
    scheduleLayout();
    schedule(it);
    evictOverflow();
  }

  function announce(text) {
    if (!live || typeof text !== 'string' || !text) return;
    setText(live, '');
    setText(live, text);
  }

  function applyState(it, payload, state) {
    const prev = it.state;
    const prevFolder = it.folder;
    const prevIcon = it.icon;
    const prevExt = it.ext;

    it.state = state;
    const name = readString(payload, 'name');
    const folder = readString(payload, 'folder');
    const ext = readString(payload, 'ext');
    if (own(payload, 'name') !== undefined) it.name = name;
    if (own(payload, 'folder') !== undefined) it.folder = folder;
    if (own(payload, 'ext') !== undefined) it.ext = ext;
    const icon = own(payload, 'icon');
    if (validIcon(icon)) it.icon = icon;
    const actions = own(payload, 'actions');
    if (actions && typeof actions === 'object') {
      const token = readToken(actions);
      if (token) it.tokenOpen = token;
    }

    call2(setAttribute, it.slot, 'data-state', state);
    refreshText(it);
    if (it.icon !== prevIcon || (!it.icon && it.ext !== prevExt)) renderVisual(it);
    if (prev !== state) setBadge(it, state, true);
    ensureMain(it);
    if (prev === 'done' && state !== 'done' && it.focused) {
      it.focused = false;
    }
    if (prevFolder !== it.folder && !reduceMotion()) {
      if (it.subTimer) {
        cancelLater(it.subTimer);
        it.subTimer = 0;
      }
      call2(setAttribute, it.subEl, 'class', 'dsc-dl-sub dsc-dl-sub--fade');
      it.subTimer = later(function () {
        it.subTimer = 0;
        if (!it.removed) call2(setAttribute, it.subEl, 'class', 'dsc-dl-sub');
      }, 180);
    }
    updatePaused();
    schedule(it);
    if (prev !== state) announce(readString(payload, 'announce'));
  }

  function keyOfId(id) {
    if (typeof id !== 'string' && typeof id !== 'number') return '';
    const text = toStr(id);
    return text === '' ? '' : 'id:' + text;
  }

  function normalizeState(value) {
    return value === 'downloading' || value === 'done' || value === 'failed' ? value : '';
  }

  function fallbackText(payload) {
    const message = readString(payload, 'message');
    if (message) return message;
    const name = readString(payload, 'name');
    if (name) return name;
    return readString(payload, 'announce');
  }

  function upsertLegacy(text) {
    ensureShell();
    const it = createLegacyItem(text);
    insertNewItem(it);
    announce(text);
  }

  function upsertStructured(payload) {
    const state = normalizeState(own(payload, 'state'));
    if (!state) {
      const text = fallbackText(payload);
      if (!text) return;
      upsertLegacy(text);
      return;
    }

    ensureShell();

    const key = keyOfId(own(payload, 'id'));
    if (key) {
      const existing = findItemByKey(key);
      if (existing) {
        applyState(existing, payload, state);
        return;
      }
      if (findExitingByKey(key) || isRetired(key)) return;
    }

    const it = createStructuredItem(payload, state, key || 'auto:' + numToStr((autoKey += 1)));
    insertNewItem(it);
    announce(readString(payload, 'announce'));
  }

  /* ---------- public entry points ---------- */

  function notice(payload) {
    if (payload === null || payload === undefined) return;
    if (typeof payload !== 'object') {
      let text = '';
      if (typeof payload === 'string') text = payload;
      else if (typeof payload === 'number') text = numToStr(payload);
      if (!text) return;
      upsertLegacy(text);
      return;
    }
    upsertStructured(payload);
  }

  function noticeIcon(id, icon) {
    if (id === null || id === undefined) return;
    if (typeof icon !== 'string' || !validIcon(icon)) return;
    if (!host || !nodeConnected(host)) return;
    const key = keyOfId(id);
    if (!key) return;
    const it = findItemByKey(key);
    if (!it || !it.iconBox) return;
    it.icon = icon;
    renderVisual(it);
  }

  function applyCopy(next) {
    const parsed = readCopy(next);
    if (!parsed) return;
    copy = parsed;
    const root = docElement();
    if (root && copy.lang) call2(setAttribute, root, 'lang', copy.lang);
    if (host) syncHostCopy();
    let cur = head;
    while (cur) {
      refreshStatus(cur);
      if (cur.isMainButton && cur.mainEl) setMainLabel(cur.mainEl, cur);
      cur = cur.next;
    }
  }

  function readBootCopy() {
    try {
      const boot = own(win, '__dscDownloadsBoot');
      return boot ? readCopy(own(boot, 'copy')) : null;
    } catch (_) {
      return null;
    }
  }

  function defineGlobal(name, value) {
    try {
      if (call1(hasOwn, win, name)) return;
      const desc = newRecord();
      desc.value = value;
      desc.writable = false;
      desc.configurable = false;
      desc.enumerable = false;
      call3(defineProperty, objectCtor, win, name, desc);
    } catch (_) {}
  }

  copy = readBootCopy();

  defineGlobal('__dscDownloadNotice', notice);
  defineGlobal('__dscDownloadNoticeIcon', noticeIcon);
  defineGlobal('__dscDownloadsViewport', setMainViewport);
  defineGlobal('__dscDownloadsCopy', applyCopy);

  /* ---------- init-time observers (no DOM until the first notice) ---------- */

  call2(addEventListener, doc, 'DOMContentLoaded', function () {
    if (!host) return;
    const body = docBody();
    if (body && nodeParent(host) !== body) call1(appendChild, body, host);
    observeTheme();
  });

  call2(addEventListener, win, 'resize', onResize);

  if (darkQuery) {
    const onSchemeChange = function () {
      if (host) observeTheme();
    };
    try {
      call2(addEventListener, darkQuery, 'change', onSchemeChange);
    } catch (_) {
      try {
        if (mqlAddListener) call2(mqlAddListener, darkQuery, 'change', onSchemeChange);
      } catch (_) {}
    }
  }
})();
