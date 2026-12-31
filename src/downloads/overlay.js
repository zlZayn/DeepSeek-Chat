(() => {
  const invoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
  if (typeof invoke !== 'function') return;

  let host = null;
  let observer = null;
  let hideTimer = 0;
  let lastHeight = -1;
  let lastDpr = 0;

  function send(height) {
    const dpr = window.devicePixelRatio || 1;
    if (height === lastHeight && dpr === lastDpr) return;
    lastHeight = height;
    lastDpr = dpr;
    try {
      const pending = invoke('resize_download_overlay', {
        height,
        dpr,
      });
      if (pending && typeof pending.catch === 'function') pending.catch(() => {});
    } catch (_) {}
  }

  function report() {
    let height = 0;
    if (host) {
      const marked = host.getAttribute('data-overlay-height');
      const parsed = marked === null ? NaN : Number(marked);
      height = Number.isFinite(parsed) && parsed >= 0
        ? Math.ceil(parsed)
        : Math.max(0, Math.ceil(host.getBoundingClientRect().height));
    }
    if (height > 0) {
      if (hideTimer) {
        clearTimeout(hideTimer);
        hideTimer = 0;
      }
      send(height);
    } else if (lastHeight !== 0 && !hideTimer) {
      hideTimer = setTimeout(() => {
        hideTimer = 0;
        send(0);
      }, 300);
    }
  }

  function attach() {
    const el = document.getElementById('__dsc_download_stack');
    if (el === host) {
      report();
      return;
    }
    if (observer) {
      observer.disconnect();
      observer = null;
    }
    host = el;
    if (!host) return;
    if (typeof ResizeObserver === 'function') {
      observer = new ResizeObserver(() => report());
      observer.observe(host);
    }
    report();
  }

  function start() {
    if (!document.body) return;
    const boot = window.__dscDownloadsBoot || {};
    if (typeof window.__dscDownloadsViewport === 'function' && typeof boot.viewportHeight === 'number') {
      try {
        window.__dscDownloadsViewport(boot.viewportHeight);
      } catch (_) {}
    }
    try {
      const ready = invoke('download_overlay_ready');
      if (ready && typeof ready.catch === 'function') ready.catch(() => {});
    } catch (_) {}
    new MutationObserver(attach).observe(document.body, { childList: true });
    attach();
    window.addEventListener('resize', report);
    setInterval(attach, 1000);
  }

  if (document.body) start();
  else document.addEventListener('DOMContentLoaded', start, { once: true });
})();
