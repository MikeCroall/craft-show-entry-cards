import { defineConfig, devices } from "@playwright/test"

/**
 * See https://playwright.dev/docs/test-configuration.
 */
export default defineConfig({
    testDir: "./tests",
    fullyParallel: true,

    forbidOnly: !!process.env.CI,
    retries: 3, // firefox and webkit are unreasonably flaky
    workers: process.env.CI ? 1 : undefined,

    reporter: "html",

    use: {
        // Base URL to use in actions like `await page.goto('')`
        baseURL: "http://localhost:8080/craft-show-entry-cards/",

        // Collect trace when retrying the failed test. See https://playwright.dev/docs/trace-viewer
        trace: "on-first-retry",
    },

    projects: [
        {
            name: "chromium",
            // Full Chromium, as the default headless shell has no PDF viewer
            use: { ...devices["Desktop Chrome"], channel: "chromium" },
        },
        {
            name: "firefox",
            use: {
                ...devices["Desktop Firefox"],
                // Playwright turns off Firefox's PDF viewer by default
                launchOptions: { firefoxUserPrefs: { "pdfjs.disabled": false } },
            },
        },
        {
            name: "webkit",
            use: { ...devices["Desktop Safari"] },
        },
        {
            name: "Mobile Chrome",
            use: { ...devices["Pixel 5"] },
        },
        {
            name: "Mobile Safari",
            use: { ...devices["iPhone 12"] },
        },

        /* Test against branded browsers. */
        // {
        //   name: 'Microsoft Edge',
        //   use: { ...devices['Desktop Edge'], channel: 'msedge' },
        // },
        // {
        //   name: 'Google Chrome',
        //   use: { ...devices['Desktop Chrome'], channel: 'chrome' },
        // },
    ],

    webServer: process.env.CI
        ? {
              // CI: serve the prebuilt release page (downloaded to ../site/craft-show-entry-cards)
              name: "static server",
              command: "npx http-server ../site -p 8080 -c-1",
              url: "http://localhost:8080/craft-show-entry-cards/",
              reuseExistingServer: false,
              stdout: "pipe",
              stderr: "pipe",
              timeout: 30_000,
          }
        : {
              // Local: run the dev server before starting the tests
              name: "trunk serve",
              cwd: "../",
              command: "trunk serve --no-autoreload",
              url: "http://localhost:8080/craft-show-entry-cards/",
              reuseExistingServer: true,
              stdout: "pipe",
              stderr: "pipe",
              timeout: 300_000,
          },
})
