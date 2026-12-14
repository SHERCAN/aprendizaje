# Roadmap de implementación

**Proyecto:** Aprendo a leer — PWA didáctica de lectura infantil
**Versión de referencia:** v2.1 de `alcance_y_arquitectura_app_de_lectura_infantil_rust_wasm.md`
**Modelo:** 100 % estático · GitHub Pages · Rust + WebAssembly · offline-first

El roadmap conserva los hitos del documento de arquitectura (sección 17) y los
convierte en entregables verificables. Cada hito termina con una lista de
comprobación que debe estar en verde antes de pasar al siguiente.

---

## Estado actual

| Hito | Estado | Nota |
|---|---|---|
| H0. Definición | 🟡 En curso | Decisiones tomadas y documentadas en ADR; quedan por confirmar las decisiones pedagógicas. |
| H1. Prototipo y ronda 1 | 🟡 Parcial | Mecánica continua de 3 pasos, arrastre y audio en cada toque implementados; falta la ronda con niños. |
| H2. Vertical slice | 🟢 Implementado | Lección completa, offline, PWA y despliegue en GitHub Pages configurados. |
| H3. Contenido Módulos 0–2 | 🟡 Parcial | Currículo, linter e ilustraciones placeholder listos; falta audio humano y revisión pedagógica. |
| H4. MVP funcional | 🟡 Parcial | Perfiles, ruta continua de niveles, repaso espaciado, álbum, zona adulta, export/import y PWA implementados. |
| H5. Piloto | ⚪ Pendiente | Requiere dispositivos reales y niños. |
| H6. Lanzamiento v1.0 | ⚪ Pendiente | Requiere revisión legal y pedagógica. |

Leyenda: 🟢 implementado · 🟡 parcial · ⚪ pendiente · 🔴 bloqueado.

---

## H0 — Definición (1 semana)

Objetivo: cerrar las decisiones que condicionan el resto del trabajo.

- [x] Framework UI: **Leptos 0.6 (CSR)** — ADR-0001.
- [x] Persistencia: **IndexedDB** (`rexie`) con export/import JSON — ADR-0002.
- [x] Audio: clips pregrabados con fallback a `SpeechSynthesis` en el prototipo — ADR-0003.
- [x] Empaquetado: **Trunk** + Service Worker propio — ADR-0004.
- [x] Variante por defecto: **es-419** (se puede añadir otro paquete de contenido).
- [x] Edad objetivo propuesta: **5–7 años**.
- [ ] Confirmar revisor pedagógico (docente o logopeda).
- [ ] Confirmar licencia del contenido (propuesta: CC BY 4.0).
- [ ] Revisar aviso parental / normativa de menores antes de publicar.

**Salida:** ADR-0001 a ADR-0004 + este roadmap aprobados.

---

## H1 — Prototipo y ronda 1 con niños (1–2 semanas)

Objetivo: validar que un niño entiende la mecánica sin leer instrucciones.

- [x] Flujo "Toca para empezar" con desbloqueo de audio.
- [x] Ruta continua de niveles (sin menú de módulos ni prueba aparte).
- [x] Lección de 3 pasos (escuchar → arrastrar sílabas → leer).
- [x] Arrastre real con Pointer Events y alternativa táctil (tocar ficha y casilla).
- [x] Audio en cada toque: sílaba al tocarla, palabra al completarla y pista en el error.
- [x] Feedback amable sin pantallas de "perdiste".
- [x] Botones de 64 px mínimo y diseño responsive.
- [x] `prefers-reduced-motion` y modo tranquilo.
- [ ] Ronda 1 con 3–5 niños (prototipo de una palabra).
- [ ] Ajustar mecánica según observaciones.
- [ ] Validar tipografía de lectura con niños.

**Criterio de salida:** un niño completa una palabra sin ayuda; se registran
dudas y se corrigen antes de ampliar contenido.

---

## H2 — Vertical slice en Rust (2–3 semanas)

Objetivo: una palabra completa de extremo a extremo, offline y publicada.

- [x] Workspace Rust (`domain`, `app`, `curriculum-lint`).
- [x] App Leptos CSR compilada a `wasm32-unknown-unknown`.
- [x] Carga de currículo embebida (sin peticiones de red).
- [x] `manifest.webmanifest`, iconos y Service Worker con versionado de caché.
- [x] Flujo de actualización segura (el SW espera y el adulto aplica).
- [x] Workflow de CI y de despliegue a GitHub Pages.
- [x] Ruta base configurable para *project pages*.
- [ ] Probar audio y almacenamiento en iPad y Android reales.
- [ ] Medir tamaño del `.wasm` y tiempo de arranque (presupuesto 11.5).
- [ ] Elegir formato de audio definitivo tras pruebas en iOS.

**Criterio de salida:** la app carga, se instala y funciona en modo avión en al
menos un Android y un iPad reales.

---

## H3 — Contenido Módulos 0–2 (3–5 semanas, en paralelo desde H2)

Objetivo: currículo completo del MVP con linter en verde.

- [x] `curriculum-lint` con reglas R1–R12.
- [x] JSON de Módulos 0, 1 y 2 en `assets/curriculum/es-419/`.
- [x] Ilustraciones SVG placeholder con texto alternativo y licencia.
- [x] Frases decodificables y pseudopalabras.
- [x] Clips estáticos de sílabas, palabras y avisos con Piper `es_MX-claude-high` (Apache-2.0).
- [ ] Grabar audio humano y sustituir los clips neuronales si la escucha no convence.
- [ ] Reemplazar ilustraciones placeholder por definitivas (≈ 40–55 SVG).
- [ ] Revisión pedagógica del currículo por docente/logopeda.
- [ ] Integrar clips y `segments_ms` para resaltado karaoke.

**Criterio de salida:** `cargo run -p curriculum-lint -- assets/curriculum/es-419`
sin errores, audio integrado y revisión pedagógica firmada.

---

## H4 — MVP funcional (3–4 semanas)

Objetivo: cumplir todos los criterios de aceptación de la sección 19.

- [x] Perfiles locales (crear, elegir, eliminar) sin cuentas.
- [x] Camino de niveles con desbloqueo secuencial y reanudación.
- [x] Niveles continuos de 3 pasos con consolidación por palabra.
- [x] Dominio por sílaba (cajas Leitner) y repaso espaciado.
- [x] Álbum de pegatinas.
- [x] Zona adulta con compuerta de fricción.
- [x] Exportar/importar progreso JSON versionado.
- [x] Ajustes de volumen, movimiento, modo tranquilo y tamaño de texto.
- [x] Borrado completo de datos.
- [x] PWA instalable y offline.
- [ ] Grabación de voz del adulto (post-MVP según decisión 15).
- [ ] Prueba de ubicación opcional.
- [ ] Migración de datos entre versiones de esquema con pruebas.
- [ ] Pruebas e2e ampliadas (export/import entre dispositivos, actualización).

**Criterio de salida:** checklist de la sección 19 en verde (salvo los puntos
que dependen de H3/H5).

---

## H5 — Piloto (4–6 semanas)

Objetivo: uso real en casa o aula y auditoría de accesibilidad.

- [ ] Ronda 2 con 5–8 niños y una lección real.
- [ ] Uso piloto acompañado por adultos (cuestionario externo opcional).
- [ ] Auditoría WCAG 2.2 AA (axe + revisión manual).
- [ ] Lighthouse: instalabilidad, rendimiento y accesibilidad ≥ 95.
- [ ] Pruebas en Android gama baja, tablet Android, iPad y portátil.
- [ ] Revisión legal de privacidad y protección de menores.
- [ ] Lista de correcciones priorizada.

**Criterio de salida:** informe de piloto con hallazgos y plan de corrección.

---

## H6 — Lanzamiento v1.0

- [ ] `README.md`, `CONTRIBUTING.md`, `PRIVACY.md`, `CREDITS.md` y licencias.
- [ ] Plantillas de issues (error, contenido, accesibilidad).
- [ ] Código de conducta publicado.
- [ ] Tag `v1.0.0` y release con notas.
- [ ] Página de GitHub Pages verificada en producción.
- [ ] Convocatoria abierta a docentes y colaboradores.

---

## Post-MVP

Orden propuesto según valor y riesgo:

1. Módulos 3–12 con el mismo linter y revisión pedagógica.
2. Palabras personalizadas con grabación de voz del adulto.
3. Trazado de letras con Pointer Events.
4. Hojas imprimibles sin conexión.
5. Paquetes de contenido por variante (`es-ES`, etc.).
6. Mascota con voz (según costo de producción).
7. Migración a un framework UI más nuevo cuando la API se estabilice.

---

## Backlog técnico inmediato

| Prioridad | Tarea | Hito |
|---|---|---|
| Alta | Grabar voz humana si la voz neural no convence (el pipeline de audios ya está listo) | H3 |
| Alta | Pruebas en iOS/iPadOS y elección de formato | H2 |
| Alta | Revisión pedagógica y corrección de `luna` (ver `docs/pedagogia.md`) | H3 |
| Media | Prueba de ubicación al crear perfil | H4 |
| Media | Pruebas Playwright de offline y export/import | H4 |
| Baja | Trazado de letras | Post-MVP |

---

## Convenciones de trabajo

- Ramas: `feat/…`, `fix/…`, `content/…`, `docs/…`.
- Commits: Conventional Commits (`feat:`, `fix:`, `content:`, `docs:`).
- Todo cambio de contenido pasa `curriculum-lint` y, si toca el currículo,
  requiere revisión pedagógica.
- Todo cambio de esquema incrementa `schema_version` y añade migración + test.
- El despliegue solo ocurre desde `main` y con CI en verde.
