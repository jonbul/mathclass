import { defineConfig, devices } from '@playwright/test'
import { assertSafeTarget, baseUrlFromEnv } from './lib/guard.mjs'

// Release guard first: nothing runs against release (port 10000 / public host without :10010).
const BASE_URL = assertSafeTarget(baseUrlFromEnv())
// let context.route / setOffline see service-worker requests (PWA tests, Chromium)
process.env.PW_EXPERIMENTAL_SERVICE_WORKER_NETWORK_EVENTS = '1'
const CI = !!process.env.CI
const REPORT_DIR = process.env.E2E_REPORT_DIR ?? 'reports'

const desktop = { viewport: { width: 1280, height: 800 } }
const browserIgnore = ['unit/**', 'deep/**']
// Self-signed / localhost-mismatched certs: also let service workers register (PWA tests).
const chromeArgs = { launchOptions: { args: ['--ignore-certificate-errors'] } }
const firefoxPrefs = { launchOptions: { firefoxUserPrefs: { 'devtools.serviceWorkers.testing.enabled': true } } }

export default defineConfig({
  testDir: './tests',
  outputDir: `${REPORT_DIR}/test-results`,
  globalSetup: './global-setup.ts',
  fullyParallel: true,
  forbidOnly: CI,
  retries: CI ? 1 : Number(process.env.E2E_RETRIES ?? 0),
  workers: Number(process.env.E2E_WORKERS ?? (CI ? 3 : 4)),
  timeout: 90_000,
  expect: { timeout: 10_000 },
  reporter: [
    [CI ? 'github' : 'list'],
    ['html', { open: 'never', outputFolder: `${REPORT_DIR}/html` }],
    ['json', { outputFile: `${REPORT_DIR}/results.json` }],
  ],
  use: {
    baseURL: BASE_URL,
    ignoreHTTPSErrors: true,
    locale: 'en-US',
    timezoneId: 'Europe/Madrid',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    video: 'off',
    actionTimeout: 15_000,
    navigationTimeout: 30_000,
  },
  projects: [
    // node-only tests of the test helpers (release guard, answer finder, seed planner)
    { name: 'unit', testMatch: 'unit/**/*.spec.ts' },
    // the full desktop suites
    {
      name: 'chromium',
      testIgnore: browserIgnore,
      grep: /@smoke|@full|@i18n|@a11y/,
      use: { ...devices['Desktop Chrome'], ...desktop, ...chromeArgs },
    },
    { name: 'firefox', testIgnore: browserIgnore, grep: /@smoke/, use: { ...devices['Desktop Firefox'], ...desktop, ...firefoxPrefs } },
    // WebKit (software rendered in Docker) is several times slower: 1x pixels, more time
    {
      name: 'webkit',
      testIgnore: browserIgnore,
      grep: /@smoke/,
      timeout: 240_000,
      use: { ...devices['Desktop Safari'], ...desktop, deviceScaleFactor: 1 },
    },
    // phone: 390×844, touch, coarse pointer (keypad, tap)
    {
      name: 'mobile',
      testIgnore: browserIgnore,
      grep: /@smoke/,
      use: { ...devices['Desktop Chrome'], viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 3, ...chromeArgs },
    },
    // API-level suite (Backend agent): tests/deep/**, tag @deep, chromium request context
    { name: 'deep', testMatch: 'deep/**/*.spec.ts', grep: /@deep/, use: { ...devices['Desktop Chrome'] } },
  ],
})
