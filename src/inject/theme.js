(() => {
  const boot = window.__dscBoot;
  if (!boot || window.top !== window) return;

  const base = window.location.origin + boot.actionBase + boot.actions.theme;
  const media = window.matchMedia('(prefers-color-scheme: dark)');
  let reported = null;

  function detectDark() {
    const body = document.body;
    if (body) {
      if (body.classList.contains('dark') || body.hasAttribute('data-ds-dark-theme')) return true;
      if (body.classList.contains('light')) return false;
    }
    return media.matches;
  }

  function report() {
    const dark = detectDark();
    if (dark === reported) return;
    reported = dark;
    window.location.href = base + '?mode=' + (dark ? 'dark' : 'light');
  }

  function observe() {
    if (!document.body) return;
    new MutationObserver(report).observe(document.body, {
      attributes: true,
      attributeFilter: ['class', 'data-ds-dark-theme'],
    });
    report();
  }

  media.addEventListener('change', report);
  if (document.body) observe();
  else document.addEventListener('DOMContentLoaded', observe, { once: true });
  // Init scripts run before body exists; retry briefly for SPA mounts.
  setTimeout(observe, 200);
  setTimeout(observe, 1000);
})();
