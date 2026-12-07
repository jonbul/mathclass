// Offline page of the installable web app (cycle 18). The service worker shows it, instead of an
// error page, when a navigation fails because there is no connection. Same spirit and texts as the
// Android shell's capacitor-www/offline.js, but: the language and colour theme come from the web
// app's own settings on this device (localStorage mc_locale / mc_theme, read only), and "Try again"
// reloads the page that was asked for. No imports, no external assets (CSP script-src 'self').

export const MESSAGES = {
  en: { title: 'No connection', text: "We can't reach MathClass. Check your internet connection.", retry: 'Try again' },
  es: { title: 'Sin conexión', text: 'No podemos conectar con MathClass. Revisa tu conexión a internet.', retry: 'Reintentar' },
  eu: { title: 'Konexiorik ez', text: 'Ezin gara MathClass-era konektatu. Egiaztatu interneteko konexioa.', retry: 'Saiatu berriro' },
  ca: { title: 'Sense connexió', text: 'No podem connectar amb MathClass. Comprova la connexió a internet.', retry: 'Torna-ho a provar' },
  gl: { title: 'Sen conexión', text: 'Non podemos conectar con MathClass. Comproba a túa conexión a internet.', retry: 'Tentar de novo' },
}

const has = (k) => Object.prototype.hasOwnProperty.call(MESSAGES, k)

/** The language picked in the app (mc_locale), else the first supported device language, else Basque. */
export function pickLang(stored, languages) {
  if (typeof stored === 'string' && has(stored)) return stored
  for (const l of languages || []) {
    const base = String(l || '').toLowerCase().split('-')[0]
    if (has(base)) return base
  }
  return 'eu'
}

/** Same rule as public/theme-init.js: mc_theme light|dark, else the system setting. */
export function pickTheme(stored, systemDark) {
  return stored === 'light' || stored === 'dark' ? stored : systemDark ? 'dark' : 'light'
}

function read(storage, key) {
  try {
    return storage ? storage.getItem(key) : null
  } catch (e) {
    return null
  }
}

/** Fill the page and wire "Try again". `env`: { storage, languages, systemDark }. */
export function render(doc, env, reload) {
  const lang = pickLang(read(env.storage, 'mc_locale'), env.languages)
  const theme = pickTheme(read(env.storage, 'mc_theme'), !!env.systemDark)
  const m = MESSAGES[lang]
  doc.documentElement.lang = lang
  doc.documentElement.setAttribute('data-theme', theme)
  doc.querySelectorAll('meta[name="theme-color"]').forEach((el) => el.setAttribute('content', theme === 'dark' ? '#2a1f78' : '#5b3df5'))
  doc.title = `${m.title} · MathClass`
  doc.getElementById('title').textContent = m.title
  doc.getElementById('text').textContent = m.text
  const btn = doc.getElementById('retry')
  btn.textContent = m.retry
  btn.addEventListener('click', () => reload())
  return { lang, theme }
}

if (typeof document !== 'undefined' && document.getElementById('retry')) {
  let storage = null
  try {
    storage = window.localStorage
  } catch (e) {
    /* storage blocked */
  }
  render(
    document,
    {
      storage,
      languages: navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language],
      systemDark: !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches),
    },
    () => window.location.reload(),
  )
  // Back online: try again by itself.
  window.addEventListener('online', () => window.location.reload())
}
