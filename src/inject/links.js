(() => {
  if (window.top !== window || !window.__dscBoot) return;

  const { actionBase, actions } = window.__dscBoot;

  function routeToSystemBrowser(url) {
    window.location.href = window.location.origin + actionBase + actions.openExternal + '?url=' + encodeURIComponent(url);
  }

  function handle(event) {
    if (event.type === 'auxclick' ? event.button !== 1 : event.button !== 0) return;
    const anchor = event.target instanceof Element ? event.target.closest('a[href]') : null;
    if (!anchor || anchor.hasAttribute('download')) return;

    const href = anchor.getAttribute('href');
    if (!href || href.startsWith('#')) return;

    let url;
    try {
      url = new URL(anchor.href, document.baseURI);
    } catch (_) {
      return;
    }

    const http = url.protocol === 'http:' || url.protocol === 'https:';
    const messaging = url.protocol === 'mailto:' || url.protocol === 'tel:';
    if (!http && !messaging) return;

    const opensNewWindow = (anchor.getAttribute('target') || '').toLowerCase() === '_blank';
    const crossOrigin = http && url.origin !== window.location.origin;
    if (!opensNewWindow && !crossOrigin) return;

    event.preventDefault();
    event.stopPropagation();
    event.stopImmediatePropagation();
    routeToSystemBrowser(url.href);
  }

  document.addEventListener('click', handle, true);
  document.addEventListener('auxclick', handle, true);
})();
