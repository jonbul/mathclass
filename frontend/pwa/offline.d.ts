export type OfflineLang = 'en' | 'es' | 'eu' | 'ca' | 'gl'
export const MESSAGES: Record<OfflineLang, { title: string; text: string; retry: string }>
export function pickLang(stored: string | null | undefined, languages: readonly (string | undefined | null)[] | undefined): OfflineLang
export function pickTheme(stored: string | null | undefined, systemDark: boolean): 'light' | 'dark'
export function render(
  doc: Document,
  env: { storage: Pick<Storage, 'getItem'> | null; languages: readonly (string | undefined | null)[] | undefined; systemDark: boolean },
  reload: () => void,
): { lang: OfflineLang; theme: 'light' | 'dark' }
