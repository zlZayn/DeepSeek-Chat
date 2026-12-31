(() => {
  const boot = window.__dscBoot;
  if (!boot || window.top !== window) return;
  const { zoomSignal, actions } = boot;
  if (!zoomSignal || !actions || !actions.zoomIn || !actions.zoomOut || !actions.zoomReset) return;

  const isMac = boot.platform === 'macos';
  // Canceled navigations can flash WebView2 zoom on older runtimes; signal via document.title.
  let zoomSeq = 0;
  let restoreTitle = document.title;
  let restoreTimer = 0;
  const go = (name) => {
    if (!document.title.startsWith(zoomSignal)) restoreTitle = document.title;
    const id = ++zoomSeq;
    document.title = zoomSignal + actions[name] + ':' + id;
    clearTimeout(restoreTimer);
    restoreTimer = setTimeout(() => {
      if (id === zoomSeq && document.title.startsWith(zoomSignal)) document.title = restoreTitle;
    }, 16);
  };

  function keyAction(event) {
    if (event.altKey) return null;
    if (isMac ? !event.metaKey : !event.ctrlKey) return null;
    if (event.key === '+' || event.key === '=') return 'zoomIn';
    if (event.key === '-' || event.key === '_') return 'zoomOut';
    if (event.key === '0') return 'zoomReset';
    switch (event.code) {
      case 'NumpadAdd':
        return 'zoomIn';
      case 'NumpadSubtract':
        return 'zoomOut';
      case 'Numpad0':
        return 'zoomReset';
      default:
        return null;
    }
  }

  window.addEventListener(
    'keydown',
    (event) => {
      const action = keyAction(event);
      if (!action) return;
      event.preventDefault();
      go(action);
    },
    true,
  );

  let lastZoom = 0;
  const sendZoom = (action, minGap) => {
    const now = Date.now();
    if (now - lastZoom < minGap) return;
    lastZoom = now;
    go(action);
  };

  window.addEventListener(
    'wheel',
    (event) => {
      if (!event.ctrlKey || event.deltaY === 0) return;
      event.preventDefault();
      sendZoom(event.deltaY < 0 ? 'zoomIn' : 'zoomOut', 50);
    },
    { capture: true, passive: false },
  );

  // WebKit reports trackpad pinch as gesture events rather than ctrl+wheel.
  if (isMac) {
    let gestureScale = 1;
    const gestureBlock = (event) => {
      event.preventDefault();
    };
    window.addEventListener(
      'gesturestart',
      (event) => {
        gestureBlock(event);
        gestureScale = 1;
      },
      { capture: true, passive: false },
    );
    window.addEventListener(
      'gesturechange',
      (event) => {
        gestureBlock(event);
        const scale = typeof event.scale === 'number' && event.scale > 0 ? event.scale : 1;
        const step = scale / gestureScale;
        if (Math.abs(step - 1) < 0.06) return;
        gestureScale = scale;
        sendZoom(step > 1 ? 'zoomIn' : 'zoomOut', 80);
      },
      { capture: true, passive: false },
    );
    window.addEventListener('gestureend', gestureBlock, { capture: true, passive: false });
  }
})();
