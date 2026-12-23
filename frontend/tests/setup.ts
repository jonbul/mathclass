import { LOCALES } from '@/api/types'
import { loadLocale } from '@/i18n'

// Component tests switch languages on the spot: have all five loaded (cycle42-i18n.spec.ts tests the loading).
await Promise.all(LOCALES.map((l) => loadLocale(l)))
