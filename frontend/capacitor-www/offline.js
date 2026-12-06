// Offline fallback page of the Android app (Capacitor `server.errorPath`).
// Bundled into the APK, so it must work without the network: no imports, no external assets.

/** The live site the app loads (same as `server.url` in capacitor.config.json). */
export const APP_URL = 'https://jonbul.ddns.net:10000/'

export const MESSAGES = {
  en: { title: 'No connection', text: "We can't reach MathClass. Check your internet connection.", retry: 'Try again' },
  es: { title: 'Sin conexión', text: 'No podemos conectar con MathClass. Revisa tu conexión a internet.', retry: 'Reintentar' },
  eu: { title: 'Konexiorik ez', text: 'Ezin gara MathClass-era konektatu. Egiaztatu interneteko konexioa.', retry: 'Saiatu berriro' },
  ca: { title: 'Sense connexió', text: 'No podem connectar amb MathClass. Comprova la connexió a internet.', retry: 'Torna-ho a provar' },
  gl: { title: 'Sen conexión', text: 'Non podemos conectar con MathClass. Comproba a túa conexión a internet.', retry: 'Tentar de novo' },
}

/** First supported base language of the device (`ca-ES-valencia` → ca), else Basque like the web app. */
export function pickLang(languages) {
  for (const l of languages || []) {
    const base = String(l || '').toLowerCase().split('-')[0]
    if (Object.prototype.hasOwnProperty.call(MESSAGES, base)) return base
  }
  return 'eu'
}

/** Fill the page in the device language and wire the retry button. */
export function render(doc, nav, go) {
  const lang = pickLang(nav && nav.languages && nav.languages.length ? nav.languages : [nav && nav.language])
  const m = MESSAGES[lang]
  doc.documentElement.lang = lang
  doc.title = `${m.title} · MathClass`
  doc.getElementById('title').textContent = m.title
  doc.getElementById('text').textContent = m.text
  const btn = doc.getElementById('retry')
  btn.textContent = m.retry
  btn.addEventListener('click', () => go(APP_URL))
  return lang
}

if (typeof document !== 'undefined' && document.getElementById('retry')) {
  render(document, navigator, (url) => window.location.replace(url))
}
