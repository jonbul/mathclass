export type OfflineLang = 'en' | 'es' | 'eu' | 'ca' | 'gl'
export const APP_URL: string
export const MESSAGES: Record<OfflineLang, { title: string; text: string; retry: string }>
export function pickLang(languages: readonly (string | undefined | null)[] | undefined): OfflineLang
export function render(doc: Document, nav: Pick<Navigator, 'languages' | 'language'>, go: (url: string) => void): OfflineLang
