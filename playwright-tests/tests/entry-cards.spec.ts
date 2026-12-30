import { test, expect, Page, Locator, Expect } from "@playwright/test"
import { assertHasTextNTimes, loadPdf } from "../util/pdf-util"

const ID_PDF_EMBED = "#embed-pdf"
const SRC = "data"
const ID_PREVIEW_UNAVAILABLE = "#preview-unavailable"

const CONTACT_DETAILS = "Contact Details"
const CONTACT_DETAILS_VALUE = "john.smith@example.com"

const ENTRANTS_NAME = "Entrant's Name"
const ENTRANTS_NAME_VALUE = "Timmy Smith"

const ENTRANTS_AGE = "Entrant's Age"
const ENTRANTS_AGE_VALUE = "8"

const SECTION = "Section"
const SECTION_VALUE = "Collage/Mixed Media"
const DEFAULT_SECTION_VALUE = "None (or I don't know)"

test.describe("Entry Cards", () => {
    test.beforeEach(async ({ page }) => {
        // Fail on any crash in the page, even if it still appears to work
        page.on("pageerror", error => {
            throw error
        })

        await page.goto("") // uses config'd baseURL
        await slowPageLoadOfWASMElems(page) // may be slow due to WASM
    })

    test("has title", async ({ page }) => {
        await expect(page).toHaveTitle(/Entry Cards/)
    })

    test("has dismissable privacy banner that returns on reload", async ({
        page,
    }) => {
        const banner = page.locator("#privacy-banner")
        await expect(banner).toBeVisible()
        await expect(banner).toBeInViewport()

        const dismissButton = banner.getByRole("button", { name: "Dismiss" })
        await dismissButton.click()
        await expect(banner).not.toBeInViewport()
        await expect(banner).not.toBeVisible()

        await page.reload()
        await slowPageLoadOfWASMElems(page) // may be slow due to WASM
        await expect(banner).toBeVisible()
        await expect(banner).toBeInViewport()
    })

    test("previews the pdf on desktop, or shows a message if the browser can't", async ({
        page,
        browserName,
        isMobile,
    }) => {
        test.skip(
            browserName === "firefox",
            "Playwright's Firefox behaves differently in CI and locally",
        )
        // Playwright's WebKit has no PDF viewer, unlike real Safari
        const canPreview = !isMobile && browserName === "chromium"

        await expect(page.locator(ID_PDF_EMBED)).toBeVisible()
        await expect(page.locator(ID_PREVIEW_UNAVAILABLE)).toBeVisible({
            visible: !canPreview,
        })
    })

    test(`typing ${CONTACT_DETAILS} causes pdf render`, async ({ page }) => {
        await pdfRenderAfterInput(page, CONTACT_DETAILS, CONTACT_DETAILS_VALUE)
    })

    test(`typing ${ENTRANTS_NAME} causes pdf render`, async ({ page }) => {
        await pdfRenderAfterInput(page, ENTRANTS_NAME, ENTRANTS_NAME_VALUE)
    })

    test(`typing ${ENTRANTS_AGE} causes pdf render`, async ({ page }) => {
        await pdfRenderAfterInput(page, ENTRANTS_AGE, ENTRANTS_AGE_VALUE)
    })

    test(`entering ${SECTION} causes pdf render`, async ({ page }) => {
        await pdfRenderAfterDropdown(page, SECTION, SECTION_VALUE)
    })

    test(`${SECTION}s are grouped (optgroup is unselectable), except the default 'None' option`, async ({
        page,
    }) => {
        const sectionDropdown = page.locator("#section")
        await expect(sectionDropdown).toBeVisible()
        await expect(sectionDropdown).toBeInViewport()

        expect(await sectionDropdown.inputValue()).toEqual(
            DEFAULT_SECTION_VALUE,
        )

        const sectionDropdownChildren = await page.locator("#section > *").all()
        for (const child of sectionDropdownChildren) {
            const tagName = await child.evaluate(el => el.tagName)
            switch (tagName) {
                case "OPTION":
                    expect(await child.innerText()).toEqual(
                        DEFAULT_SECTION_VALUE,
                    )
                    break
                case "OPTGROUP":
                    const options = await child.getByRole("option").all()
                    expect(options.length).toBeGreaterThanOrEqual(1) // no empty groups
                    expect(options.length).toBeLessThan(6) // no groups too large
                    break
            }
        }
    })

    test("warns about ages outside the expected range", async ({ page }) => {
        const age = page.getByLabel(ENTRANTS_AGE)
        const warning = page.locator("#age-warning")
        await expect(warning).toBeHidden()

        for (const invalid of ["3", "17", "7.5"]) {
            await age.fill(invalid)
            await expect(warning).toBeVisible()
        }

        for (const valid of ["4", "16", ""]) {
            await age.fill(valid)
            await expect(warning).toBeHidden()
        }
    })

    test(`entering ${CONTACT_DETAILS} & ${ENTRANTS_NAME} & ${ENTRANTS_AGE} & ${SECTION} causes pdf text to contain them`, async ({
        page,
    }) => {
        const pdfEmbed = page.locator(ID_PDF_EMBED)
        let pdfSrc = await pdfEmbed.getAttribute(SRC)

        await page.getByLabel(CONTACT_DETAILS).fill(CONTACT_DETAILS_VALUE)
        await srcToChange(pdfEmbed, pdfSrc)
        pdfSrc = await pdfEmbed.getAttribute(SRC)

        await page.getByLabel(ENTRANTS_NAME).fill(ENTRANTS_NAME_VALUE)
        await srcToChange(pdfEmbed, pdfSrc)
        pdfSrc = await pdfEmbed.getAttribute(SRC)

        await page.getByLabel(ENTRANTS_AGE).fill(ENTRANTS_AGE_VALUE)
        await srcToChange(pdfEmbed, pdfSrc)
        pdfSrc = await pdfEmbed.getAttribute(SRC)

        await page.getByLabel(SECTION).selectOption(SECTION_VALUE)
        await srcToChange(pdfEmbed, pdfSrc)
        pdfSrc = await pdfEmbed.getAttribute(SRC)

        const downloadPromise = page.waitForEvent("download")
        await page.getByText("Save Pre-filled Entry Card PDF").click()
        const download = await downloadPromise

        expect(download.suggestedFilename()).toBe("prefilled-entry-card.pdf")
        const path = await download.path()
        const pdf = await loadPdf(path)
        expect(pdf.pageCount).toBe(1)

        // quick sense check of some contained text
        assertHasTextNTimes(pdf, "This side up for judging!", 2)
        assertHasTextNTimes(pdf, "Cut here", 2)
        assertHasTextNTimes(pdf, "Fold here", 2)

        // check specifically filled fields
        assertHasTextNTimes(pdf, CONTACT_DETAILS, 2)
        assertHasTextNTimes(pdf, CONTACT_DETAILS_VALUE, 2)

        assertHasTextNTimes(pdf, ENTRANTS_NAME, 2)
        assertHasTextNTimes(pdf, ENTRANTS_NAME_VALUE, 2)

        assertHasTextNTimes(pdf, ENTRANTS_AGE, 2)
        assertHasTextNTimes(pdf, ENTRANTS_AGE_VALUE, 2)

        assertHasTextNTimes(pdf, SECTION, 2)
        assertHasTextNTimes(pdf, SECTION_VALUE, 2)
    })

    test("saving immediately after typing includes the latest input", async ({
        page,
    }) => {
        await page.getByLabel(ENTRANTS_NAME).fill(ENTRANTS_NAME_VALUE)

        // deliberately not waiting for the preview to update
        const downloadPromise = page.waitForEvent("download")
        await page.getByText("Save Pre-filled Entry Card PDF").click()
        const download = await downloadPromise

        const pdf = await loadPdf(await download.path())
        assertHasTextNTimes(pdf, ENTRANTS_NAME_VALUE, 2)
    })
})

async function slowPageLoadOfWASMElems(page: Page) {
    const slowExpect = slowExpectForWASM()
    const banner = page.locator("#privacy-banner")
    await slowExpect(banner).toBeVisible()
    await slowExpect(banner).toBeInViewport()
}

async function pdfRenderAfterInput(
    page: Page,
    inputLabel: string,
    fillValue: string,
) {
    await pdfRenderAfterAction(page, () =>
        page.getByLabel(inputLabel).fill(fillValue),
    )
}

async function pdfRenderAfterDropdown(
    page: Page,
    inputLabel: string,
    selectValue: string,
) {
    await pdfRenderAfterAction(page, () =>
        page.getByLabel(inputLabel).selectOption(selectValue),
    )
}

async function pdfRenderAfterAction(page: Page, action: Function) {
    const pdfEmbed = page.locator(ID_PDF_EMBED)
    const pdfBefore = await pdfEmbed.getAttribute(SRC)

    await action()

    await srcToChange(pdfEmbed, pdfBefore)
}

async function srcToChange(locator: Locator, prevSrc: string | null) {
    const slowExpect = slowExpectForWASM()
    if (prevSrc) await slowExpect(locator).not.toHaveAttribute(SRC, prevSrc)
    else await slowExpect(locator).toHaveAttribute(SRC)
}

function slowExpectForWASM(): Expect {
    return expect.configure({ timeout: 30_000 })
}
