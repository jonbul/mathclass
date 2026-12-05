import { ApiError } from '@/api/client'
import type { ErrorCode } from '@/api/types'

/** Per-screen i18n keys that replace the generic `errors.<code>` message. */
export type ErrorOverrides = Partial<Record<ErrorCode, string>>

/** i18n key for any thrown value. */
export function errorKey(e: unknown, overrides?: ErrorOverrides): string {
  if (e instanceof ApiError) return overrides?.[e.code] ?? `errors.${e.code}`
  return 'errors.network'
}
