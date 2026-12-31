(() => {
  // The overlay never adopts site-supplied colors: a page could make the cards invisible and
  // turn its native rectangle into a clickjacking target. Only the light/dark mode is followed.
  function apply(dark) {
    const body = document.body;
    if (!body) return;
    body.classList.toggle('dark', dark);
    body.classList.toggle('light', !dark);
    if (dark) body.setAttribute('data-ds-dark-theme', '');
    else body.removeAttribute('data-ds-dark-theme');
  }

  window.__dscDownloadsTheme = function (dark) {
    apply(Boolean(dark));
  };

  const boot = window.__dscDownloadsBoot || {};
  let dark = boot.dark;
  if (typeof dark !== 'boolean') {
    try {
      dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    } catch (_) {
      dark = false;
    }
  }
  apply(dark);
})();
