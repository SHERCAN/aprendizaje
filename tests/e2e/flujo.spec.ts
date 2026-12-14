import { expect, test, type Page } from "@playwright/test";

// Ruta del MVP: m00 (5 vocales) + m01 (8 palabras) + m02 (12 palabras).
const TOTAL_LEVELS = 25;

const VOWEL_WORDS = [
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

test("arranque, perfil nuevo y camino secuencial", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(error.message));

  await startWithProfile(page);

  await expect(page.getByRole("heading", { name: "Sofía" })).toBeVisible();
  await expect(page.getByTestId("continue-button")).toHaveText("Empezar a leer");
  await expect(page.locator(".path-node")).toHaveCount(TOTAL_LEVELS);

  const nodes = page.locator(".path-node");
  await expect(nodes.nth(0)).toHaveClass(/current/);
  await expect(nodes.nth(0)).toBeEnabled();
  await expect(nodes.nth(1)).toBeDisabled();
  await expect(nodes.nth(1)).toHaveClass(/future/);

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

test("primer nivel completo: escuchar, tocar la vocal y leer", async ({ page }) => {
  await startWithProfile(page, "Lucía");
  await page.getByTestId("continue-button").click();

  await expect(page.getByTestId("play-screen")).toBeVisible();
  await expect(page.locator(".progress-label")).toContainText("Nivel 1 de 25");
  await expect(page.locator(".listen-step")).toBeVisible();
  await expect(page.getByAltText(VOWEL_WORDS[0].alt)).toBeVisible();
  await expect(page.locator(".word-display")).toHaveText("avión");

  await page.getByTestId("listen-next").click();
  await expect(page.locator(".build-step")).toBeVisible();
  await expect(page.locator(".tray .chip")).toHaveCount(5);

  // Tocar la ficha correcta la pronuncia y la coloca en la única casilla.
  await page.getByRole("button", { name: "Sílaba A", exact: true }).click();
  await expect(page.locator(".drop-slot.filled")).toHaveCount(1);

  await expect(page.locator(".read-step")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator(".word-display.big")).toHaveText("avión");

  await page.getByTestId("read-next").click();
  await expect(page.locator(".listen-step")).toBeVisible();
  await expect(page.getByAltText(VOWEL_WORDS[1].alt)).toBeVisible();
  await expect(page.locator(".progress-label")).toContainText("Nivel 2 de 25");
});

test("el niño arrastra sílabas y avanza sin cambiar de pantalla", async ({ page }) => {
  await startWithProfile(page, "Diego");
  await page.getByTestId("continue-button").click();

  // Completa los cinco niveles de vocales tocando la ficha correcta.
  for (const [index, word] of VOWEL_WORDS.entries()) {
    await expect(page.locator(".listen-step")).toBeVisible();
    await expect(page.getByAltText(word.alt)).toBeVisible();
    await page.getByTestId("listen-next").click();
    await page.getByRole("button", { name: `Sílaba ${word.vowel}`, exact: true }).click();
    await expect(page.locator(".read-step")).toBeVisible({ timeout: 15_000 });
    await expect(page.locator(".word-display.big")).toHaveText(word.text);
    if (index < VOWEL_WORDS.length - 1) {
      await page.getByTestId("read-next").click();
    }
  }

  // El nivel 6 ya es una palabra con sílabas (mamá): arrastre real.
  await page.getByTestId("read-next").click();
  await expect(page.locator(".listen-step")).toBeVisible();
  await expect(page.getByAltText("Una mamá sonriente")).toBeVisible();
  await expect(page.locator(".syllable-tile")).toHaveCount(2);

  await page.getByTestId("listen-next").click();
  await expect(page.locator(".build-step")).toBeVisible();

  const chip = page.getByRole("button", { name: "Sílaba ma", exact: true });
  const firstSlot = page.locator('.drop-slot[data-slot="0"]');
  await chip.dragTo(firstSlot);
  await expect(page.locator(".drop-slot.filled")).toHaveCount(1);

  await page.getByRole("button", { name: "Sílaba má", exact: true }).click();
  await expect(page.locator(".read-step")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator(".word-display.big")).toHaveText("mamá");

  await page.getByTestId("read-next").click();
  await expect(page.locator(".progress-label")).toContainText("Nivel 7 de 25");
});

test("el progreso se conserva y el camino permite volver a un nivel", async ({ page }) => {
  await startWithProfile(page, "Ana");
  await page.getByTestId("continue-button").click();

  await page.getByTestId("listen-next").click();
  await page.getByRole("button", { name: "Sílaba A", exact: true }).click();
  await expect(page.locator(".read-step")).toBeVisible({ timeout: 15_000 });
  await page.getByTestId("read-next").click();
  await expect(page.locator(".listen-step")).toBeVisible();

  await page.getByRole("button", { name: "Salir al inicio" }).click();
  await expect(page.getByTestId("home-screen")).toBeVisible();
  await expect(page.getByTestId("continue-button")).toHaveText("Seguir leyendo");
  await expect(page.locator(".continue-word")).toHaveText("elefante");

  const doneNode = page.locator(".path-node.done");
  await expect(doneNode).toHaveCount(1);
  await doneNode.click();
  await expect(page.locator(".progress-label")).toContainText("Nivel 1 de 25");
  await expect(page.locator(".word-display")).toHaveText("avión");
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
