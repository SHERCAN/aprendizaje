# Aprendo a leer

Juego offline para aprender a leer con sílabas (español latinoamericano, 5-7 años).  
Rust + WASM + Leptos, PWA instalable. Sin cuentas, sin anuncios, sin telemetría.

## Estado

![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Rust](https://img.shields.io/badge/rust-1.100-orange)
![Leptos](https://img.shields.io/badge/leptos-0.8.23-green)
![Trunk](https://img.shields.io/badge/trunk-0.22.2-blue)
![Deploy](https://img.shields.io/badge/deploy-GitHub%20Pages-brightgreen)

## Qué hace

- **Ruta secuencial de 25 niveles**: una palabra por nivel, sin menús de módulos ni pruebas separadas
- **Tres pasos por nivel**: escuchar el modelado → arrastrar las sílabas a su casilla → leer la palabra
- **Audio en cada toque**: cada ficha suena al tocarla; al formar la palabra se lee completa y lenta
- **Audios empaquetados**: sílabas, palabras y avisos en WAV (voz neuronal Piper es_MX), sin depender de la voz del sistema
- **Resaltado sincronizado**: la sílaba que suena se ilumina mientras se pronuncia
- **Arrastre real con Pointer Events** (ratón, dedo y lápiz) con alternativa de tocar ficha y casilla
- **Refuerzo amable**: sin pantallas de "perdiste"; el error devuelve la ficha y pronuncia la sílaba correcta
- Modelado por voz de respaldo con SpeechSynthesis (solo voces en español) para contenido sin clip
- Repetición espaciada SM-2 (cajas 1-5, umbral 80%)
- Service worker precacha todo: WASM, fuentes, ilustraciones, iconos
- Persistencia en IndexedDB (rexie) + export/import JSON
- Compuerta adulta: hold 3 s + suma simple
- Accesibilidad: prefers-reduced-motion, alto contraste, tamaño de fuente ajustable
- 0 dependencias externas: fuentes Andika (OFL), SVGs inline, iconos generados

## Demo

https://shercan.github.io/aprendizaje/

## Desarrollo local

```bash
# Rust 1.100+, Node 20+ (solo e2e)
rustup target add wasm32-unknown-unknown

# Dev server (puerto 1420)
cargo install trunk --locked --version 0.22.2
trunk serve

# Release build (carpeta dist/)
trunk build --release --public-url /aprendizaje/
node scripts/gen-sw.mjs
```

## Versiones principales

| Componente | Versión |
|------------|---------|
| Rust | 1.100 (edition 2024) |
| Leptos | 0.8.23 (csr) |
| Trunk | 0.22.2 |
| web-sys / js-sys / wasm-bindgen | 0.3.107 / 0.3.107 / 0.2.130 |
| serde / serde_json / serde-wasm-bindgen | 1.0.230 / 1.0.157 / 0.6.5 |
| rexie (IndexedDB) | 0.6.2 |
| gloo-timers | 0.4.1 |
| console_error_panic_hook | 0.1.7 |
| Playwright (e2e) | 1.63.0 |
| Node (CI) | 20 |

## Pruebas

```bash
# Unitarias + integración
cargo test --workspace

# Linter pedagógico (R1-R12)
cargo run -p curriculum-lint -- assets/curriculum/es-419

# e2e (requiere build previo)
npm ci
npx playwright test
```

## Estructura

```
├── crates/
│   ├── domain/          # Modelos, currículo, ruta de niveles, scheduler SM-2, voz
│   ├── app/             # Leptos CSR (7 pantallas, juego continuo y arrastre)
│   └── curriculum-lint/ # Validador R1-R12
├── assets/
│   ├── curriculum/es-419/   # m00.json, m01.json, m02.json (editable)
│   ├── audio/es-419/        # WAV de sílabas, palabras y avisos + manifiesto
│   ├── fonts/               # Andika 400/700 woff2 + OFL.txt
│   ├── illustrations/       # 25 SVGs placeholder (emoji + label)
│   └── icons/               # favicon.svg + PNG 192/512/maskable
├── styles/main.css        # Hoja única, variables CSS, tema cálido
├── scripts/
│   ├── generate-audio.py     # Regenera los WAV con Piper
│   ├── gen-placeholders.mjs  # Genera ilustraciones
│   ├── gen-icons.ps1         # Genera PNGs desde SVG
│   ├── gen-sw.mjs            # Genera sw.js con precache exacto
│   └── serve-dist.mjs        # Servidor estático local para e2e
├── tests/e2e/             # Playwright (flujo + voz)
├── .github/workflows/     # CI + Deploy Pages
└── LICENSE                # MIT OR Apache-2.0
```

## Contenido editable

El currículo está en `assets/curriculum/es-419/*.json`. Cada palabra:
- `text`, `syllables`, `image`, `image_alt`, `audio` (opcional), `decodable`, `sight_word`

Para añadir palabras: edita JSON → `cargo run -p curriculum-lint` → regenera
audios con `scripts/generate-audio.py` → rebuild. El campo `audio` del JSON no
es necesario: los clips se resuelven por texto normalizado en `assets/audio`.

## Audio

El juego trae sus propios WAV en `assets/audio/es-419/`:

- Sílabas y vocales (`syllables/`), palabras (`words/`) y avisos (`prompts/`).
- Voz **es_MX-claude-high** de [Piper](https://github.com/OHF-Voice/piper1-gpl),
  modelo Apache-2.0. Ver `assets/audio/es-419/NOTICE.md`.
- `manifest.json` mapea cada texto normalizado a su archivo; lo genera
  `scripts/generate-audio.py`.

Así el sonido es idéntico en Windows, Android e iPad y el juego funciona sin
conexión aunque el sistema no tenga voces en español. `SpeechSynthesis` queda
solo como respaldo para contenido nuevo que aún no tenga clip.

## Voz del sistema (respaldo)

Selección en `crates/domain/src/voice.rs`:
1. Solo voces con `lang` que empiece por `es` / `es-`
2. Prefiere variantes latinoamericanas (`es-419`, `es-MX`, `es-US`…)
3. Prefiere voces `local_service = true` (offline)
4. Sin voz española → la app mantiene los audios grabados y avisa en Zona Adulta

## Despliegue

GitHub Pages (project site) en `/aprendizaje/`:

```yaml
trunk build --release --public-url /aprendizaje/
node scripts/gen-sw.mjs
actions/upload-pages-artifact@v3 + actions/deploy-pages@v4
```

Habilitar Pages → Source: GitHub Actions en settings/pages.

## Licencia

- Código: MIT OR Apache-2.0 (`LICENSE`)
- Fuente Andika: SIL OFL 1.1 (`assets/fonts/OFL.txt`)
- Audio: WAV generados con Piper (MIT) y voz `es_MX-claude-high`
  (Apache-2.0, ver `assets/audio/es-419/NOTICE.md`)
- Dependencias: MIT/Apache-2.0

Sin CDN, sin suscripciones, sin pagos. 100% auto-contenido.

## Roadmap

Ver `ROADMAP.md` (H0-H6).

---

¿Problemas? Issue. ¿Ideas? PR.