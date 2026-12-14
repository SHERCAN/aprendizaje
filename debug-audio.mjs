import { chromium } from "@playwright/test";

const browser = await chromium.launch({ headless: false });
const page = await browser.newPage();
page.on("console", (m) => console.log("CONSOLE:", m.type(), m.text()));
page.on("pageerror", (e) => console.log("PAGEERROR:", e.message));

await page.goto("http://127.0.0.1:4173/");
await page.getByTestId("start-button").click();
await page.getByTestId("profile-name-input").fill("Test");
await page.getByTestId("create-profile-button").click();
await page.getByTestId("module-card").first().click();

// Wait for lesson to load
await page.waitForSelector(".step-kicker:has-text('Escucha y observa')", { timeout: 10000 });

// Check audio engine state
const audioState = await page.evaluate(() => {
  return {
    speechSupported: 'speechSynthesis' in window,
    voices: window.speechSynthesis?.getVoices().length || 0,
    voiceList: window.speechSynthesis?.getVoices().map(v => ({ lang: v.lang, name: v.name, local: v.localService })) || [],
    engineExists: typeof window.wasmBindings !== 'undefined'
  };
});
console.log("AUDIO STATE:", JSON.stringify(audioState, null, 2));

// Click escuchar button
const escucharBtn = page.locator('button:has-text("Escuchar")');
await escucharBtn.click();
await page.waitForTimeout(2000);

// Check if audio played
const audioPlayed = await page.evaluate(() => {
  return window.__spoken || [];
});
console.log("SPOKEN:", audioPlayed);

// Check for any errors
await page.waitForTimeout(3000);
await browser.close();