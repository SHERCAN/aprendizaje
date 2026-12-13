import { chromium } from "@playwright/test";

const browser = await chromium.launch();
const page = await browser.newPage();
page.on("console", (m) => console.log("console:", m.text()));
page.on("pageerror", (e) => console.log("pageerror:", e.message));

await page.addInitScript(() => {
  const proto = window.SpeechSynthesisVoice?.prototype ?? Object.prototype;
  const make = (lang, name, localService) => {
    const fake = Object.create(proto);
    for (const [key, value] of Object.entries({ lang, name, voiceURI: name, localService, default: false })) {
      Object.defineProperty(fake, key, { value, enumerable: true, configurable: true });
    }
    return fake;
  };
  window.speechSynthesis.getVoices = () => [make("en-US", "English", true)];
});

await page.goto("http://127.0.0.1:4173/");
await page.getByTestId("start-button").click();
await page.getByTestId("profile-name-input").fill("Ana");
await page.getByTestId("create-profile-button").click();
await page.getByTestId("parent-gate-button").click();

const hold = page.getByTestId("parent-hold-button");
await hold.hover();
await page.mouse.down();
await page.waitForTimeout(3500);
await page.mouse.up();

const challenge = page.locator(".gate-challenge");
const challengeCount = await challenge.count();
console.log("challenge count:", challengeCount);
if (challengeCount === 0) {
  const body = await page.content();
  console.log("body:", body.slice(0, 2000));
}

const question = page.locator(".math-question");
const text = (await question.textContent()) ?? "";
console.log("question text:", text);
const [left, right] = text.replace("=", "").split("+").map((part) => Number(part.trim()));
await page.getByLabel("Respuesta").fill(String(left + right));
await page.getByRole("button", { name: "Entrar" }).click();

await page.waitForTimeout(500);
const cards = await page.locator(".card").all();
console.log("cards:", cards.length);
for (let i = 0; i < cards.length; i++) {
  const html = await cards[i].innerHTML();
  console.log(`card ${i}:`, html.slice(0, 200));
}
await browser.close();