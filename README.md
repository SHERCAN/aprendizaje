# Aprendo a leer

Juego offline-first para aprender a leer con sílabas (español latinoamericano, 5-7 años).  
Rust + WASM + Leptos, PWA instalable, sin cuentas, sin anuncios, sin telemetría.

![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Rust](https://img.shields.io/badge/rust-1.88+-orange)
![Leptos](https://img.shields.io/badge/leptos-0.8-green)
![Deploy](https://img.shields.io/badge/deploy-GitHub%20Pages-brightgreen)

## 🎯 Características

- **Fonética progresiva**: 3 módulos (vocales → M P L → S T N), 25 palabras base
- **Modelado por voz**: `SpeechSynthesis` solo con voces en español (nunca inglés)
- **Repetición espaciada**: Algoritmo SM-2 adaptado (cajas 1-5, umbral 80%)
- **Offline-first**: Service worker precacha todo (WASM, fuentes, ilustraciones)
- **Persistencia local**: IndexedDB (rexie) + exportación/importación JSON
- **Compuerta adulta**: Hold 3 s + suma simple (sin contraseñas)
- **Accesibilidad**: `prefers-reduced-motion`, alto contraste, tamaños de fuente ajustables
- **Cero dependencias externas**: Fuentes Andika (OFL), ilustraciones SVG inline, iconos generados

## 🚀 Demo

https://shercan.github.io/aprendizaje/

## 🛠 Desarrollo local

```bash
# Requisitos: Rust 1.88+, Node 20+ (solo para e2e)
rustup target add wasm32-unknown-unknown

# Compilar y servir (puerto 1420)
cargo install trunk --locked
trunk serve

# Build release (carpeta dist/)
trunk build --release --public-url /aprendizaje/
node scripts/gen-sw.mjs
```

### Pruebas

```bash
# Unitarias + integración
cargo test --workspace

# Linter pedagógico (R1-R12)
cargo run -p curriculum-lint -- assets/curriculum/es-419

# e2e (requiere build previo)
npm ci
npx playwright test
```

## 📁 Estructura

```
├── crates/
│   ├── domain/          # Modelos, currículo, scheduler SM-2, voz, migraciones
│   ├── app/             # Leptos CSR (8 pantallas)
│   └── curriculum-lint/ # Validador R1-R12
├── assets/
│   ├── curriculum/es-419/   # m00.json, m01.json, m02.json (contenido editable)
│   ├── fonts/               # Andika 400/700 woff2 + OFL.txt
│   ├── illustrations/       # 25 SVGs placeholder (emoji + label)
│   └── icons/               # favicon.svg + PNG 192/512/maskable
├── styles/main.css        # Hoja única, variables CSS, tema cálido
├── scripts/
│   ├── gen-placeholders.mjs  # Genera ilustraciones
│   ├── gen-icons.ps1         # Genera PNGs desde SVG
│   ├── gen-sw.mjs            # Genera sw.js con precache exacto
│   └── serve-dist.mjs        # Servidor estático local para e2e
├── tests/e2e/             # Playwright (flujo + voz)
├── .github/workflows/     # CI + Deploy Pages
└── LICENSE                # MIT OR Apache-2.0
```

## 📝 Contenido editable

El currículo vive en `assets/curriculum/es-419/*.json`. Cada palabra incluye:
- `text`, `syllables`, `image`, `image_alt`, `audio` (opcional), `decodable`, `sight_word`

Para añadir palabras: edita el JSON → `cargo run -p curriculum-lint` → rebuild.

## 🔊 Voz del sistema

La app **nunca** usa una voz en inglés para leer español.  
Selección en `crates/domain/src/voice.rs`:
1. Solo voces con `lang` que empiece por `es` / `es-`
2. Prefiere variantes latinoamericanas (`es-419`, `es-MX`, `es-US`…)
3. Prefiere voces `local_service = true` (funcionan offline)
4. Si no hay ninguna → silencio + aviso en Zona Adulta

## 📦 Despliegue

GitHub Pages (project site) en `/aprendizaje/`:

```yaml
# .github/workflows/deploy-gh-pages.yml
trunk build --release --public-url /aprendizaje/
node scripts/gen-sw.mjs
actions/upload-pages-artifact@v3 + actions/deploy-pages@v4
```

El `public-url` asegura que `index.html`, `sw.js` y recursos usen rutas relativas correctas.

## 📄 Licencia

- **Código**: MIT OR Apache-2.0 (ver `LICENSE`)
- **Fuente Andika**: SIL Open Font License 1.1 (`assets/fonts/OFL.txt`)
- **Dependencias**: Todas MIT/Apache-2.0 (Leptos, wasm-bindgen, serde, rexie, gloo-timers, web-sys…)

Sin CDN, sin suscripciones, sin pagos. 100% auto-contenido.

## 🗺 Roadmap

Ver `ROADMAP.md` (H0-H6: MVP → Módulos 3-5 → Álbum → PWA hardening → i18n → Analytics opcional).

---

**¿Problemas?** Abre un issue. ¿Ideas? PRs bienvenidos.