import { expect, test, type Page } from "@playwright/test";

const WORDS = [
  { text: "avión", vowel: "A", alt: "Un avión de papel volando" },
  { text: "elefante", vowel: "E", alt: "Un elefante gris" },
  { text: "iglú", vowel: "I", alt: "Un iglú de hielo" },
  { text: "oso", vowel: "O", alt: "Un oso pardo" },
  { text: "uva", vowel: "U", alt: "Un racimo de uvas" },
];

async function startWithProfile(page: Page, name = "Sofía") {
  await page.goto("/");
  await expect(page.getByTestId("start-button")).toBeVisible();
  await page.getByTestId("start-button").click();

  await expect(page.getByTestId("profiles-screen")).toBeVisible();
  await page.getByTestId("profile-name-input").fill(name);
  await page.getByRole("button", { name: "Avatar leon" }).click();
  await page.getByTestId("create-profile-button").click();

  await expect(page.getByTestId("home-screen")).toBeVisible();
}

test("arranque, perfil nuevo y mapa de módulos", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(error.message));

  await startWithProfile(page);

  await expect(page.getByRole("heading", { name: "Sofía" })).toBeVisible();
  const modules = page.getByTestId("module-card");
  await expect(modules).toHaveCount(3);
  await expect(modules.nth(0)).toBeEnabled();
  await expect(modules.nth(1)).toBeDisabled();
  await expect(modules.nth(2)).toBeDisabled();

  expect(errors).toEqual([]);
});

test("la compuerta adulta exige mantener pulsado y resolver una suma", async ({ page }) => {
  await startWithProfile(page, "Mateo");

  await page.getByTestId("parent-gate-button").click();
  await expect(page.locator(".gate-hold")).toBeVisible();

  const hold = page.getByTestId("parent-hold-button");
  await hold.hover();
  await page.mouse.down();
  await expect(hold).toHaveClass(/holding/);
  await page.waitForTimeout(3300);
  await page.mouse.up();

  const question = page.locator(".math-question");
  await expect(question).toBeVisible();
  const text = (await question.textContent()) ?? "";
  const [left, right] = text
    .replace("=", "")
    .split("+")
    .map((part) => Number(part.trim()));
  await page.getByLabel("Respuesta").fill(String(left + right));
  await page.getByRole("button", { name: "Entrar" }).click();

  await expect(page.getByTestId("parent-zone")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Zona adulta" })).toBeVisible();
});

test("lección completa del módulo 0 y paso a la prueba", async ({ page }) => {
  await startWithProfile(page, "Lucía");
  await page.getByTestId("module-card").first().click();
  await expect(page.getByTestId("lesson-screen")).toBeVisible();

  for (const [index, word] of WORDS.entries()) {
    // Paso 1: visual indicator with number 1 + ear icon
    await expect(page.locator(".step-visual")).toBeVisible();
    await expect(page.locator(".step-number")).toHaveText("1");
    if (index === 0) {
      await expect(page.getByAltText(word.alt)).toBeVisible();
    }
    // Click "Escuchar" (speaker icon button) - the one in the step button row
    await page.locator('.step .btn-primary.btn-icon[aria-label="Escuchar la palabra"]').click();
    await page.waitForTimeout(400);
    // Click "Siguiente" (arrow button)
    await page.locator('.step .btn-ghost.btn-icon[aria-label="Siguiente paso"]').click();

    // Paso 2: visual indicator with number 2 + puzzle/star icon
    await expect(page.locator(".step-visual")).toBeVisible();
    await expect(page.locator(".step-number")).toHaveText("2");
    // Click vowel button (exact match)
    await page.getByRole("button", { name: word.vowel.toUpperCase(), exact: true }).click();

    // Paso 3: visual indicator with number 3 + A icon
    await expect(page.locator(".step-visual")).toBeVisible();
    await expect(page.locator(".step-number")).toHaveText("3");
    await page
      .locator(".image-option")
      .filter({ has: page.getByAltText(word.alt) })
      .click();
  }

  await expect(page.locator(".lesson-done")).toBeVisible();
  await page.getByTestId("go-quiz-button").click();
  await expect(page.getByTestId("quiz-screen")).toBeVisible();
  await expect(page.locator(".progress-label")).toContainText("Reto 1 de");
});

test("service worker precarga todos los recursos", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByTestId("start-button")).toBeVisible();

  // Espera a que el service worker termine de precargar.
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  await expect
    .poll(async () =>
      page.evaluate(async () => {
        const keys = await caches.keys();
        if (keys.length === 0) return 0;
        const cache = await caches.open(keys[0]);
        return (await cache.keys()).length;
      })
    )
    .toBeGreaterThan(10);
});
