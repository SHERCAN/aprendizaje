import { chromium } from "@playwright/test";

const browser = await chromium.launch();
const page = await browser.newPage();
page.on("console", (m) => console.log("console:", m.type(), m.text()));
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
  const list = [make("en-US", "English", true), make("es-ES", "Google español", false), make("es-MX", "Sabina", true)];
  const synth = window.speechSynthesis;
  window.__spoken = [];
  synth.getVoices = () => list;
  synth.cancel = () => console.log("cancel");
  synth.speak = (u) => {
    console.log("speak!", u.text, u.lang, u.voice && u.voice.name);
    window.__spoken.push({ text: u.text, lang: u.lang, voice: u.voice ? u.voice.name : null });
  };
  console.log("init voices", list.length, list[2].lang, list[2] instanceof window.SpeechSynthesisVoice);
});

await page.goto("http://127.0.0.1:4173/");
await page.getByTestId("start-button").click();
await page.getByTestId("profile-name-input").fill("Ana");
await page.getByTestId("create-profile-button").click();
await page.getByTestId("module-card").first().click();
console.log("lesson ready");
await page.getByRole("button", { name: "Escuchar la palabra" }).click();
await page.waitForTimeout(800);
console.log("spoken:", await page.evaluate(() => window.__spoken));
await page.getByTestId("parent-gate-button").count().catch(() => {});
await browser.close();
