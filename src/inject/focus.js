(() => {
  const EDITABLE = 'textarea, [contenteditable="true"], [role="textbox"]';

  function focusComposer() {
    const active = document.activeElement;
    if (active && active.matches(EDITABLE)) return true;

    const candidates = Array.from(document.querySelectorAll(EDITABLE)).filter((el) => {
      const rect = el.getBoundingClientRect();
      return rect.width > 0 && rect.height > 0 && getComputedStyle(el).visibility !== 'hidden';
    });
    if (candidates.length === 0) return false;

    // The chat composer sits at the bottom of the page; sidebar search fields sit above it.
    candidates.sort((a, b) => b.getBoundingClientRect().top - a.getBoundingClientRect().top);
    candidates[0].focus({ preventScroll: true });
    return true;
  }

  window.__dscFocusComposer = focusComposer;
})();
