(() => {
  // Cosmetic only; never inspect account data or modify the game's execution.
  if (window.top !== window || location.protocol !== 'https:' ||
      !['valoridle.com.br', 'www.valoridle.com.br'].includes(location.hostname)) return;
  const install = () => {
    if (document.getElementById('valor-idle-hub-economy')) return;
    const style = document.createElement('style');
    style.id = 'valor-idle-hub-economy';
    style.textContent = `
      *, *::before, *::after {
        box-shadow: none !important;
        text-shadow: none !important;
        backdrop-filter: none !important;
        -webkit-backdrop-filter: none !important;
        transition-duration: 0s !important;
        transition-delay: 0s !important;
        scroll-behavior: auto !important;
      }
    `;
    (document.head || document.documentElement)?.appendChild(style);
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', install, { once: true });
  } else {
    install();
  }
})();
