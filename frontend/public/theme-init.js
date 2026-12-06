/* MathClass: set the colour theme before the first paint (no inline script: CSP script-src 'self').
   Same rules as src/utils/theme.ts: localStorage "mc_theme" = light | dark, else the OS setting. */
;(function (d, w) {
  var t = null
  try {
    t = w.localStorage.getItem('mc_theme')
  } catch (e) {
    /* storage unavailable */
  }
  if (t !== 'light' && t !== 'dark') {
    t = w.matchMedia && w.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
  }
  d.documentElement.setAttribute('data-theme', t)
  var c = t === 'dark' ? '#2a1f78' : '#5b3df5'
  var m = d.querySelectorAll('meta[name="theme-color"]')
  for (var i = 0; i < m.length; i++) m[i].setAttribute('content', c)
})(document, window)
