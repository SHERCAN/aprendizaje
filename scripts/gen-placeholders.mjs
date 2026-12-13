// Genera las ilustraciones provisionales (SVG) del currículo.
//
// Uso:  node scripts/gen-placeholders.mjs
//
// Cada palabra declara `image` en el JSON de su módulo
// (p. ej. "illustrations/m01/mama.svg"); este script crea el archivo en
// `assets/` con un emoji grande y la palabra escrita debajo. Las
// ilustraciones definitivas sustituirán estos marcadores manteniendo el
// mismo nombre de archivo, sin tocar Rust ni el JSON.
import { readFileSync, writeFileSync, mkdirSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));
const CURRICULUM = join(ROOT, "assets", "curriculum", "es-419");

// Emoji provisional por id de palabra. Si falta alguno, el script falla
// para que nunca se publique una ilustración vacía.
const EMOJI = {
  avion: "✈️",
  elefante: "🐘",
  iglu: "🧊",
  oso: "🐻",
  uva: "🍇",
  mama: "👩",
  papa: "👨",
  mapa: "🗺️",
  puma: "🐆",
  pipa: "🫧",
  mimo: "🎭",
  pomo: "🫙",
  ama: "❤️",
  mesa: "🪵",
  sala: "🛋️",
  pata: "🐾",
  lata: "🥫",
  sopa: "🍲",
  suma: "➕",
  lupa: "🔍",
  sapo: "🐸",
  mula: "🐴",
  pelota: "⚽",
  tomate: "🍅",
  moto: "🏍️",
};

// Paleta suave por módulo (fondo de la tarjeta).
const PALETTE = {
  m00: { bg: "#e6f4ff", ring: "#7cc4f2", ink: "#0b4a6f" },
  m01: { bg: "#fff1e6", ring: "#f6b17a", ink: "#7a3b12" },
  m02: { bg: "#eafbea", ring: "#8fd18f", ink: "#1d5b2a" },
};

const escapeXml = (value) =>
  String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");

function svgFor(word, moduleId) {
  const palette = PALETTE[moduleId] ?? PALETTE.m00;
  const emoji = EMOJI[word.id];
  if (!emoji) {
    throw new Error(`Falta el emoji provisional para '${word.id}' (${word.text})`);
  }
  const label = escapeXml(word.text);
  const alt = escapeXml(word.image_alt ?? word.text);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400" role="img" aria-label="${alt}">
  <title>${alt}</title>
  <rect width="400" height="400" rx="48" fill="${palette.bg}"/>
  <circle cx="200" cy="172" r="128" fill="#ffffff" opacity="0.72"/>
  <circle cx="200" cy="172" r="128" fill="none" stroke="${palette.ring}" stroke-width="6" opacity="0.9"/>
  <text x="200" y="196" font-size="132" text-anchor="middle" dominant-baseline="middle">${emoji}</text>
  <text x="200" y="336" font-family="Andika, 'Segoe UI', Verdana, sans-serif" font-size="52" font-weight="700" text-anchor="middle" fill="${palette.ink}">${label}</text>
</svg>
`;
}

let created = 0;
for (const file of readdirSync(CURRICULUM).filter((f) => f.endsWith(".json"))) {
  const data = JSON.parse(readFileSync(join(CURRICULUM, file), "utf8"));
  const moduleId = data.module.id;
  for (const word of data.module.words) {
    const target = join(ROOT, "assets", word.image);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, svgFor(word, moduleId), "utf8");
    created += 1;
  }
}

console.log(`Ilustraciones provisionales generadas: ${created}`);
