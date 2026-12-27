'use strict';

// Apply the saved preference before first paint.
(() => {
  const THEME_KEY = 'srtts:theme';
  let savedTheme = null;

  try {
    savedTheme = localStorage.getItem(THEME_KEY);
  } catch (_error) {
    // A disabled/unavailable storage backend must not prevent first paint.
  }

  document.documentElement.dataset.theme = ['light', 'graphite'].includes(savedTheme)
    ? savedTheme
    : 'dark';
})();
