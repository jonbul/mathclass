import { ApiError } from '@/api/client'

/** i18n key for any thrown value. */
export function errorKey(e: unknown): string {
  if (e instanceof ApiError) return `errors.${e.code}`
  return 'errors.network'
}
