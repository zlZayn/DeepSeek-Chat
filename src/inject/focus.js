(() => {
  const EDITABLE =
    'textarea, [contenteditable="true"], [contenteditable="plaintext-only"], [role="textbox"]';

  // Intentionally keep readOnly fields eligible: streaming may make the composer
  // read-only while it is still the element that should receive focus.
  function isUsableComposer(el) {
    if (
      el.disabled ||
      el.getAttribute('aria-disabled') === 'true' ||
      el.closest('[inert]')
    ) {
      return false;
    }
    const rect = el.getBoundingClientRect();
    if (
      rect.width <= 0 ||
      rect.height <= 0 ||
      rect.bottom <= 0 ||
      rect.top >= window.innerHeight ||
      rect.right <= 0 ||
      rect.left >= window.innerWidth
    ) {
      return false;
    }
    const style = window.getComputedStyle(el);
    return style.visibility !== 'hidden' && style.display !== 'none' && style.opacity !== '0';
  }

  function focusComposer() {
    const active = document.activeElement;
    if (active && active.matches(EDITABLE) && isUsableComposer(active)) return true;

    const candidates = Array.from(document.querySelectorAll(EDITABLE)).filter(isUsableComposer);
    if (candidates.length === 0) return false;

    // The chat composer sits at the bottom of the page; sidebar search fields sit above it.
    candidates.sort((a, b) => b.getBoundingClientRect().top - a.getBoundingClientRect().top);
    const target = candidates[0];
    target.focus({ preventScroll: true });
    const focused = document.activeElement;
    return focused === target || target.contains(focused);
  }

  window.__dscFocusComposer = focusComposer;
})();
