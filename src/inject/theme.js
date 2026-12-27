(() => {
  const boot = window.__dscBoot;
  if (!boot || window.top !== window) return;
  const actions = boot.actions || {};
  if (!actions.theme) return;

  const base = window.location.origin + boot.actionBase + actions.theme;
  const TOKEN_VARS = {
    bg: '--dsw-alias-bg-base',
    fg: '--dsw-alias-label-primary',
    icon: '--dsw-alias-label-secondary',
    border: '--dsw-alias-border-l2',
    hover: '--dsw-alias-interactive-bg-hover',
    accent: '--dsw-alias-brand-primary',
    brand: '--dsw-alias-brand-text',
  };
  const media = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  let observer = null;
  let observedBody = null;
  let reported = null;

  function detectDark(body) {
    if (body.classList.contains('dark') || body.hasAttribute('data-ds-dark-theme')) return true;
    if (body.classList.contains('light')) return false;
    return Boolean(media && media.matches);
  }

  function readVar(style, name) {
    const value = style.getPropertyValue(name);
    return value ? value.trim() : '';
  }

  function readTokens(body) {
    const style = window.getComputedStyle(body);
    let bg = readVar(style, TOKEN_VARS.bg);
    if (!bg) {
      const color = (style.backgroundColor || '').trim();
      if (color && color !== 'transparent' && color !== 'rgba(0, 0, 0, 0)') bg = color;
    }
    return {
      bg,
      fg: readVar(style, TOKEN_VARS.fg),
      icon: readVar(style, TOKEN_VARS.icon),
      border: readVar(style, TOKEN_VARS.border),
      hover: readVar(style, TOKEN_VARS.hover),
      accent: readVar(style, TOKEN_VARS.accent),
      brand: readVar(style, TOKEN_VARS.brand),
    };
  }

  function report() {
    const body = document.body;
    if (!body) return;
    const dark = detectDark(body);
    const tokens = readTokens(body);
    const signature = JSON.stringify([dark, tokens]);
    if (signature === reported) return;
    reported = signature;

    const params = new URLSearchParams();
    params.set('mode', dark ? 'dark' : 'light');
    for (const [key, value] of Object.entries(tokens)) {
      if (value) params.set(key, value);
    }
    window.location.href = base + '?' + params.toString();
  }

  function observe() {
    const body = document.body;
    if (!body) return;
    if (!observer) observer = new MutationObserver(report);
    if (observedBody !== body) {
      observer.disconnect();
      observer.observe(body, {
        attributes: true,
        attributeFilter: ['class', 'data-ds-dark-theme'],
      });
      observedBody = body;
    }
    report();
  }

  if (media) media.addEventListener('change', report);
  if (document.body) observe();
  else document.addEventListener('DOMContentLoaded', observe, { once: true });
  // Init scripts run before body exists; retry briefly for SPA mounts.
  setTimeout(observe, 200);
  setTimeout(observe, 1000);
})();
