import { expect, test, type Page } from "@playwright/test";

// Comprueba que la zona adulta informa correctamente del estado de la voz.

async function enterParentZone(page: Page) {
  await page.getByTestId("parent-gate-button").click();
  const hold = page.getByTestId("parent-hold-button");
  await hold.hover();
  await page.mouse.down();
  await page.waitForTimeout(3500);
  await page.mouse.up();

  const challenge = page.locator(".gate-challenge");
  await expect(challenge).toBeVisible();

  const question = page.locator(".math-question");
  await expect(question).toBeVisible();
  const text = (await question.textContent()) ?? "";
  const [left, right] = text.replace("=", "").split("+").map((part) => Number(part.trim()));
  await page.getByLabel("Respuesta").fill(String(left + right));
  await page.getByRole("button", { name: "Entrar" }).click();

  await expect(page.getByTestId("parent-zone")).toBeVisible();
}

test("zona adulta muestra la voz elegida cuando hay voces en español", async ({ page }) => {
  await page.goto("/");
  await page.getByTestId("start-button").click();
  await page.getByTestId("profile-name-input").fill("Ana");
  await page.getByTestId("create-profile-button").click();
  await enterParentZone(page);

  // La pista de voz está en la tarjeta "Ajustes" (tercera .card)
  const settingsCard = page.locator(".card").nth(2);
  const hint = settingsCard.locator(".fine-print");
  await expect(hint).toBeVisible();
  const hintText = await hint.textContent();
  expect(hintText?.length).toBeGreaterThan(10);
});

test("zona adulta advierte si no hay voz en español", async ({ page }) => {
  await page.addInitScript(() => {
    const proto = window.SpeechSynthesisVoice?.prototype ?? Object.prototype;
    const make = (lang, name, localService) => {
      const fake = Object.create(proto);
      for (const [key, value] of Object.entries({ lang, name, voiceURI: name, localService, default: false })) {
        Object.defineProperty(fake, key, { value, enumerable: true, configurable: true });
      }
      return fake;
    };
    window.speechSynthesis.getVoices = () => [
      make("en-US", "English", true),
      make("fr-FR", "Français", true),
    ];
  });

  await page.goto("/");
  await page.getByTestId("start-button").click();
  await page.getByTestId("profile-name-input").fill("Ana");
  await page.getByTestId("create-profile-button").click();
  await enterParentZone(page);

  const settingsCard = page.locator(".card").nth(2);
  const hint = settingsCard.locator(".fine-print");
  await expect(hint).toBeVisible();
  const hintText = await hint.textContent();
  expect(hintText).toContain("no tiene una voz en español");
});
