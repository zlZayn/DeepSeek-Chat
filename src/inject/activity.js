(() => {
  const boot = window.__dscBoot;
  if (!boot || window.top !== window) return;
  const { actionBase, actions } = boot;
  if (!actions || !actions.activity) return;
  const target = window.location.origin + actionBase + actions.activity;
  const QUIET_MS = 2500;
  let lastMutation = 0;
  let reportedBusy = false;
  let observing = false;
  let mutatedSinceTick = false;

  function report(busy) {
    if (busy === reportedBusy) return;
    reportedBusy = busy;
    window.location.href = target + '?busy=' + (busy ? '1' : '0');
  }

  function observe() {
    if (observing || !document.body) return;
    observing = true;
    new MutationObserver(() => {
      lastMutation = Date.now();
      mutatedSinceTick = true;
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
  }

  // Site DOM mutations (streaming output, generation) tell Rust to avoid
  // reclaiming the main window while the page is still producing content.
  window.setInterval(() => {
    if (!observing) {
      if (document.readyState !== 'loading') observe();
      return;
    }
    const busy =
      mutatedSinceTick || (lastMutation > 0 && Date.now() - lastMutation < QUIET_MS);
    mutatedSinceTick = false;
    report(busy);
  }, 1500);

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', observe, { once: true });
  } else {
    observe();
  }
})();
