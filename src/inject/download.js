(() => {
  if (window.top !== window) return;

  let timer = 0;

  window.__dscDownloadNotice = (message, lang) => {
    if (!message) return;

    let notice = document.getElementById('__dsc_download_notice');
    if (!notice) {
      notice = document.createElement('div');
      notice.id = '__dsc_download_notice';
      notice.setAttribute('role', 'status');
      notice.setAttribute('aria-live', 'polite');
      notice.setAttribute('aria-atomic', 'true');
      notice.style.cssText = [
        'position:fixed',
        'right:20px',
        'bottom:20px',
        'z-index:2147483647',
        'max-width:min(420px,calc(100vw - 40px))',
        'padding:10px 14px',
        'box-sizing:border-box',
        'border-radius:12px',
        'background:rgba(32,33,36,.94)',
        'color:#f9fafb',
        'font:13px/20px -apple-system,BlinkMacSystemFont,"Segoe UI","Microsoft YaHei UI",sans-serif',
        'box-shadow:0 8px 24px rgba(0,0,0,.28)',
        'pointer-events:none',
        'overflow:hidden',
        'text-overflow:ellipsis',
        'white-space:nowrap',
        'opacity:0',
        'transition:opacity 160ms ease',
      ].join(';');
      document.documentElement.appendChild(notice);
    }
    if (lang) notice.setAttribute('lang', lang);
    notice.textContent = message;
    notice.style.opacity = '1';
    window.clearTimeout(timer);
    timer = window.setTimeout(() => {
      notice.style.opacity = '0';
      timer = window.setTimeout(() => {
        notice.textContent = '';
      }, 200);
    }, 5200);
  };
})();
