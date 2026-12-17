/**
 * Offline practice (cycle 41): a tiny key/value layer over IndexedDB.
 *
 * One database (`mathclass-offline`) with one object store (`kv`). Everything kept for offline
 * play lives here — the pack, the answers waiting to be synced, cached lessons and a small
 * snapshot of the signed-in user — always under keys that start with the owner's user id, so
 * another account on the same device never sees it, and logout wipes it all (`clear()`).
 *
 * The app only talks to the `OfflineKv` interface: the real IndexedDB one in the browser, a
 * memory one when IndexedDB is missing (private mode in some browsers, jsdom in unit tests).
 */
export interface OfflineKv {
  get<T>(key: string): Promise<T | undefined>
  set(key: string, value: unknown): Promise<void>
  del(key: string): Promise<void>
  /** Every key (to drop another user's leftovers). */
  keys(): Promise<string[]>
  clear(): Promise<void>
}

export const DB_NAME = 'mathclass-offline'
export const STORE = 'kv'
export const DB_VERSION = 1

/** Keys, per user. */
export const keyFor = {
  pack: (userId: number) => `u${userId}:pack`,
  queue: (userId: number) => `u${userId}:queue`,
  lessons: (userId: number) => `u${userId}:lessons`,
  meta: (userId: number) => `u${userId}:meta`,
  /** The last signed-in user (no user id in the key: it is read before we know who it is). */
  user: 'user',
}

/** The user id a key belongs to (null for shared keys). */
export function ownerOf(key: string): number | null {
  const m = /^u(\d+):/.exec(key)
  return m ? Number(m[1]) : null
}

export function memoryKv(): OfflineKv {
  const m = new Map<string, unknown>()
  // structuredClone: what goes in is a copy, like IndexedDB (no shared references)
  const copy = <T>(v: T): T => (v === undefined ? v : structuredClone(v))
  return {
    async get<T>(k: string) {
      return copy(m.get(k)) as T | undefined
    },
    async set(k, v) {
      m.set(k, copy(v))
    },
    async del(k) {
      m.delete(k)
    },
    async keys() {
      return [...m.keys()]
    },
    async clear() {
      m.clear()
    },
  }
}

function promisify<T>(req: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    req.onsuccess = () => resolve(req.result)
    req.onerror = () => reject(req.error)
  })
}

/** IndexedDB-backed store. `factory` is injectable for tests. */
export function idbKv(factory: IDBFactory): OfflineKv {
  let dbp: Promise<IDBDatabase> | null = null
  function open(): Promise<IDBDatabase> {
    if (!dbp) {
      dbp = new Promise<IDBDatabase>((resolve, reject) => {
        const req = factory.open(DB_NAME, DB_VERSION)
        req.onupgradeneeded = () => {
          const db = req.result
          if (!db.objectStoreNames.contains(STORE)) db.createObjectStore(STORE)
        }
        req.onsuccess = () => {
          const db = req.result
          // another tab upgrades the schema: let it, reopen next time
          db.onversionchange = () => {
            db.close()
            dbp = null
          }
          resolve(db)
        }
        req.onerror = () => reject(req.error)
        req.onblocked = () => reject(new Error('indexeddb blocked'))
      }).catch((e) => {
        dbp = null
        throw e
      })
    }
    return dbp
  }
  async function run<T>(mode: IDBTransactionMode, fn: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const db = await open()
    const tx = db.transaction(STORE, mode)
    const result = promisify(fn(tx.objectStore(STORE)))
    if (mode === 'readwrite') {
      await new Promise<void>((resolve, reject) => {
        tx.oncomplete = () => resolve()
        tx.onerror = () => reject(tx.error)
        tx.onabort = () => reject(tx.error ?? new Error('aborted'))
      })
    }
    return result
  }
  return {
    get: <T>(k: string) => run('readonly', (s) => s.get(k) as IDBRequest<T | undefined>),
    set: async (k, v) => {
      await run('readwrite', (s) => s.put(v, k))
    },
    del: async (k) => {
      await run('readwrite', (s) => s.delete(k))
    },
    keys: async () => (await run('readonly', (s) => s.getAllKeys())).map(String),
    clear: async () => {
      await run('readwrite', (s) => s.clear())
    },
  }
}

/**
 * IndexedDB when it works, else memory (the session then simply has no offline pack after a
 * reload). A store that fails its first call (blocked, quota, private mode) falls back for good.
 */
export function safeKv(primary: OfflineKv | null, fallback: OfflineKv = memoryKv()): OfflineKv {
  let broken = !primary
  const pick = async <T>(fn: (kv: OfflineKv) => Promise<T>): Promise<T> => {
    if (!broken) {
      try {
        return await fn(primary!)
      } catch (e) {
        console.warn('[offline] IndexedDB unavailable, keeping the offline data in memory', e)
        broken = true
      }
    }
    return fn(fallback)
  }
  return {
    get: <T>(k: string) => pick((kv) => kv.get<T>(k)),
    // everything kept offline is JSON; this also turns Vue's reactive proxies into plain data
    // (IndexedDB's structured clone refuses proxies)
    set: (k, v) => pick((kv) => kv.set(k, plain(v))),
    del: (k) => pick((kv) => kv.del(k)),
    keys: () => pick((kv) => kv.keys()),
    clear: () => pick((kv) => kv.clear()),
  }
}

/** A plain JSON copy (drops proxies, functions and undefined fields). */
export function plain<T>(v: T): T {
  return v === undefined ? v : (JSON.parse(JSON.stringify(v)) as T)
}

let shared: OfflineKv | null = null
/** The app's store (created on first use). */
export function offlineKv(): OfflineKv {
  if (!shared) shared = safeKv(typeof indexedDB !== 'undefined' && indexedDB ? idbKv(indexedDB) : null)
  return shared
}
/** Tests: use this store instead (wrapped like the real one). */
export function setOfflineKv(kv: OfflineKv | null) {
  shared = kv ? safeKv(kv) : null
}
