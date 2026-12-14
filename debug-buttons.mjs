import { chromium } from "@playwright/test";

const browser = await chromium.launch({ headless: false });
const page = await browser.newPage();

await page.goto("http://127.0.0.1:4173/");
await page.getByTestId("start-button").click();
await page.getByTestId("profile-name-input").fill("Test");
await page.getByTestId("create-profile-button").click();
await page.getByTestId("module-card").first().click();

await page.waitForSelector(".step-visual", { timeout: 10000 });

// Check buttons
const buttons = await page.locator('button').all();
for (const btn of buttons) {
  const role = await btn.getAttribute('role');
  const ariaLabel = await btn.getAttribute('aria-label');
  const className = await btn.getAttribute('class');
  const text = await btn.textContent();
  console.log(`role=${role} aria-label="${ariaLabel}" class="${className}" text="${text?.trim()}"`);
}

await browser.close();