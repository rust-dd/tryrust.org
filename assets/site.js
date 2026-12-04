(() => {
  window.focusCodeInput = () => setTimeout(() => document.getElementById('code-input')?.focus(), 30);

  // Progress used to live in localStorage; carry it over once to the cookie the server reads.
  const saved = Number.parseInt(localStorage.getItem('tryrust_progress') ?? '', 10);
  if (!Number.isNaN(saved)) {
    localStorage.removeItem('tryrust_progress');
    const cookie = Number.parseInt(document.cookie.match(/(?:^|; )tryrust_progress=(\d+)/)?.[1] ?? '0', 10);
    if (saved > cookie) {
      document.cookie = `tryrust_progress=${saved}; path=/; max-age=31536000; samesite=lax`;
      location.reload();
      return;
    }
  }

  const follow = (id, update) => {
    const watch = () => {
      const element = document.getElementById(id);
      if (!element) return;
      update(element);
      new MutationObserver(() => update(document.getElementById(id) || element))
        .observe(element.parentElement || element, { childList: true, subtree: true });
    };
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', watch);
    else watch();
  };

  follow('term-out', element => { element.scrollTop = element.scrollHeight; });
  let lastExercise = null;
  follow('catalog', () => {
    const current = document.getElementById('current-exercise');
    if (current && current !== lastExercise) {
      lastExercise = current;
      current.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    }
  });
})();
