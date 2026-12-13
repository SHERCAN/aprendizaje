# Especificación de Producto y Arquitectura v2.1
# Plataforma Didáctica de Lectura Infantil (Open Source / Zero-Backend)

**Versión:** 2.1  
**Estado:** Borrador consolidado — decisiones pendientes marcadas como `[POR CONFIRMAR]` y reunidas en la sección 20  
**Modelo de despliegue:** 100% estático (GitHub Pages + PWA offline-first)  
**Stack principal:** Rust + WebAssembly (WASM)  
**Licencias propuestas:** código MIT / Apache-2.0; contenido (currículo, audio, ilustraciones) bajo licencia Creative Commons `[POR CONFIRMAR]` (ver sección 14)

---

## 0. Resumen ejecutivo (una página)

**Qué es.** Una PWA gratuita, offline-first y open source para que niños hispanohablantes en etapa inicial de lectura practiquen la lectura en español con un método fonético-silábico progresivo, multisensorial y sin frustración.

**Para quién.** Niños de 5 a 7 años (prelectores y lectores iniciales) que usan la app en casa o en el aula, acompañados por un adulto en el MVP.

**Cómo funciona.** Sin backend, sin cuentas, sin telemetría. El progreso vive en el dispositivo del usuario (`IndexedDB`, con `LocalStorage` solo para preferencias mínimas) y puede exportarse/importarse como JSON versionado. Tras la primera carga, la app funciona offline.

**Por qué Rust/WASM.** Es una decisión de implementación (rendimiento, seguridad de memoria, binario único, ejecución local instantánea), no el propósito del producto.

**Criterio de éxito del producto.** Un niño completa una lección corta sin leer instrucciones, con audio claro, feedback positivo y funcionamiento offline. Un adulto puede revisar el progreso y reiniciar un perfil en menos de un minuto.

**Alcance del MVP.** Módulos 0–2, actividades “Escuchar / Armar / Leer-Asociar”, audio humano pregrabado, SVG propios o con licencia clara, 1–3 perfiles locales, PWA offline, zona adulta protegida con exportación/importación de progreso.

**Qué cambia en la v2.1.** Se corrigen inconsistencias de decodificación en el currículo, se redistribuyen los módulos sobrecargados, se añaden lectura de pseudopalabras, textos decodificables y repaso espaciado, y se incorporan secciones nuevas: accesibilidad, modelo de datos, calidad y pruebas, producción de contenido, roadmap, riesgos, criterios de aceptación y decisiones pendientes.

### 0.1 Registro de cambios v2.0 → v2.1

| Área | Cambio | Motivo |
|---|---|---|
| Currículo | Se retiran *pie* y *mío* del Módulo 1; pasan al nuevo módulo de diptongos e hiatos | Rompían la progresión de sílabas directas |
| Currículo | Se retiran *sol*, *el* y los plurales con *-s* del Módulo 2 (*el* queda como palabra de vista) | Son sílabas cerradas que se enseñaban recién en el Módulo 3 |
| Currículo | Se elimina la repetición de *luna* y *sol* entre Módulos 2 y 3; *diente* pasa al módulo de diptongos | Evitar repeticiones y diptongos prematuros |
| Currículo | El Módulo 5 de v2.0 (`R`, `RR`, `V`, `Ñ`) se divide en dos; el Módulo 6 (`G`, `J`, `CH`, `LL`, `Y`) se divide en dos | Carga cognitiva excesiva |
| Currículo | Nuevo módulo de diptongos e hiatos antes de las sílabas trabadas | Dar lugar a palabras ya usadas (*pie*, *mío*, *diente*) |
| Pedagogía | Se añaden pseudopalabras, distractores parecidos, textos decodificables y repaso espaciado | Verificar decodificación real y consolidar lo aprendido |
| Evaluación | Dominio medido por sílaba y banco de ítems, no solo “4 de 5” | Un puntaje de 5 ítems es demasiado grueso |
| Técnica | Pointer Events, desbloqueo de audio, IndexedDB persistente, esquemas versionados, fuentes autoalojadas, cache con flujo de actualización seguro | Riesgos reales en iOS/Safari y en offline |
| Documento | Nuevas secciones 10, 12, 15–20 | Cubrir accesibilidad, datos, calidad, contenido, planificación y riesgos |

---

## 1. Visión y propósito

Crear una PWA gratuita, accesible desde cualquier navegador o tablet, diseñada para enseñar a leer en español mediante un enfoque **fonético-silábico progresivo, multisensorial y lúdico**.

La aplicación funcionará enteramente en el dispositivo del usuario, sin servidores, sin creación de cuentas, sin suscripciones y sin conexión permanente a internet tras la primera carga. El progreso se guardará localmente por perfil infantil y podrá exportarse/importarse como JSON. El adulto acompañante podrá revisar avances desde una zona protegida.

**El éxito del producto no será “estar hecho en Rust/WASM”, sino que un niño pueda completar una lección corta sin leer instrucciones, con audio claro, feedback positivo y funcionamiento offline.**

### 1.1 Principios de diseño

1. **El niño no lee instrucciones.** Toda navegación se guía por iconos, botones grandes y voz.
2. **Sin frustración.** No hay “perdiste”, no hay cronómetros, no hay penalizaciones, no hay rachas que se pierdan.
3. **Privacidad por defecto.** Sin cuentas, sin PII, sin telemetría, y sin peticiones a servicios de terceros en tiempo de ejecución (fuentes, scripts e imágenes se sirven desde la propia app).
4. **Offline real.** La app debe funcionar en modo avión tras la primera carga.
5. **Contenido editable sin Rust.** Docentes y padres pueden ampliar vocabulario editando JSON, y un validador automático les avisa si algo rompe la progresión.
6. **Progreso portable.** Export/import JSON versionado para cambiar de dispositivo sin nube.
7. **Decodificar, no adivinar.** Las actividades deben exigir leer la palabra, no deducirla por el dibujo o por descarte.
8. **Rust/WASM como medio, no como fin.** Si una decisión técnica no mejora la experiencia del niño o del adulto, se descarta.
9. **Validar con niños reales temprano.** Ninguna mecánica se da por buena hasta probarla con niños de la edad objetivo.

---

## 2. Usuarios y contexto de uso

### 2.1 Usuarios principales

| Usuario | Edad / rol | Necesidades clave |
|---|---|---|
| Niño prelector o lector inicial | 5–7 años `[POR CONFIRMAR: 4–6 o 6–8]` | Botones grandes, audio, iconos, cero instrucciones escritas, refuerzo positivo |
| Adulto acompañante | Padre, madre, docente, terapeuta | Ver progreso, reiniciar perfil, exportar/importar datos, crear perfiles, grabar su propia voz para palabras nuevas |
| Colaborador open source | Docente o desarrollador | Editar contenido sin tocar Rust, validar el currículo automáticamente, reportar issues, proponer mejoras |

### 2.2 Contexto de uso

- Casa o aula, con tablet o móvil.
- Sesiones cortas de 5–10 minutos `[POR CONFIRMAR con pruebas con niños]`.
- Uso con acompañamiento adulto en el MVP.
- Sin conexión tras la primera carga.
- Dispositivos de gama media o baja: la app no puede asumir hardware potente.
- Español latinoamericano neutro `[POR CONFIRMAR: variante local]` (ver sección 4.9).

---

## 3. No objetivos (fuera de alcance del MVP)

Estos puntos existen para evitar que el alcance crezca sin control:

- No gestión de aula ni panel docente multialumno.
- No cuentas, login, correo ni sincronización en la nube.
- No telemetría ni analítica invasiva.
- No IA generativa ni contenido infinito.
- No reconocimiento de voz del niño: las APIs de los navegadores suelen enviar el audio a servidores externos, lo que contradice la privacidad y el modo offline.
- No app nativa iOS/Android (solo PWA).
- No currículo completo: el MVP se limita a Módulos 0–2.
- No certificación psicométrica ni diagnóstico clínico.
- No multijugador, redes sociales ni muros de pago.
- No personalización avanzada por IA.
- No accesibilidad completa WCAG AAA en MVP (se apunta a AA como meta).

---

## 4. Fundamento pedagógico (Ciencia de la Lectura en Español)

Para garantizar que la aplicación sea realmente efectiva y no solo un juego visual, el diseño curricular se basa en el consenso actual de la **Ciencia de la Lectura (Science of Reading)** aplicado a lenguas transparentes como el español:

1. **Conciencia fonológica y principio alfabético.** Antes de memorizar palabras completas, el niño debe asociar cada grafema con su fonema y comprender cómo se fusionan en sílabas.
2. **Transparencia ortográfica del español.** A diferencia del inglés, el español tiene una correspondencia casi biunívoca entre letra y sonido. El **método silábico-fonético** es el más eficiente: dominar vocales abiertas/cerradas y combinarlas con consonantes de alta frecuencia y articulación sencilla.
3. **Aprendizaje multisensorial (VAK):**
   - **Visual:** resaltado sincronizado tipo karaoke de la sílaba mientras suena, ilustraciones claras y codificación sutil entre consonantes y vocales (nunca solo por color; ver sección 10).
   - **Auditivo:** locución clara y natural de cada fonema, sílaba y palabra completa.
   - **Kinestésico/táctil:** arrastrar y soltar o tocar fichas silábicas para ensamblar palabras en pantalla; trazado de letras como mejora post-MVP.
4. **Carga cognitiva controlada.** Introducción gradual de letras para evitar confusiones visuales o fonéticas tempranas (por ejemplo, separar la enseñanza de *b/v*, *c/q/k* o *g/j* en etapas distintas). Máximo de **tres consonantes nuevas por módulo**.
5. **Refuerzo positivo inmediato sin penalización frustrante.** Si el niño coloca una sílaba incorrecta, la ficha regresa suavemente a su origen con un sonido amable y una pista visual, sin pantallas de “Perdiste” ni contadores de tiempo estresantes.
6. **Validación pedagógica.** Un docente o logopeda revisa el currículo antes de publicar el MVP. `[POR CONFIRMAR: identificar al revisor]`. Esta revisión se considera requisito de salida del MVP (sección 19).
7. **Sonidos, no nombres de letras.** El audio enseña el sonido de cada grafema (/m/, /s/), no su nombre (“eme”, “ese”). Los nombres de las letras pueden añadirse más adelante como contenido opcional. Se debe cuidar que los sonidos de consonantes oclusivas (*p*, *t*, *c*) se graben sin vocal añadida (evitar “pe”, “te”).
8. **Orden de las consonantes.** Muchos programas comienzan con sonidos continuos (*m, s, l*), porque se prolongan y se funden mejor en sílabas, y dejan las oclusivas (*p, t*) para después. La secuencia propuesta (M, P → L, S, T) se mantiene como hipótesis y se somete a revisión del logopeda `[POR CONFIRMAR]`.
9. **Variante del español.** Hay que fijar la variante antes de grabar audio y fijar vocabulario. En el español latinoamericano predominan el *seseo* (*s, c, z* suenan igual) y el *yeísmo* (*ll* y *y* suenan igual), por lo que *c/z/s* y *ll/y* se enseñan como cuestión de ortografía y no de sonido. El vocabulario debe evitar regionalismos (por ejemplo, *pelota* frente a *balón*) o gestionarse con paquetes de contenido por variante (`es-419`, `es-ES`, etc.).
10. **Lectura de pseudopalabras.** Para comprobar que el niño decodifica y no memoriza ni adivina por el dibujo, se incluyen ítems con palabras inventadas (*mupa*, *sipo*) en la prueba de dominio y como actividad opcional.
11. **Textos decodificables tempranos.** Desde el Módulo 1–2 se ofrecen frases cortas compuestas solo por sílabas ya enseñadas más un pequeño conjunto de **palabras de vista** (*el, la, y, es, de, un*), para que el niño experimente leer algo con sentido antes del Módulo de lectura comprensiva.
12. **Repaso espaciado ligero.** Cada sílaba tiene un nivel de dominio (cajas tipo Leitner, ver sección 12). Las sílabas débiles reaparecen en lecciones posteriores, mezcladas con contenido nuevo, sin avisar al niño de que “está repasando”.
13. **Fuente tipográfica para alfabetización.** Se usa una tipografía con formas de letra sin ambigüedades (la *a* y la *g* de un solo piso, *b/d/p/q* bien diferenciadas), por ejemplo *Andika* (SIL, licencia OFL) `[POR CONFIRMAR]`, y se decide la letra de imprenta antes que la cursiva.

---

## 5. Alcance curricular

Cada módulo sigue una progresión estricta de menor a mayor complejidad articulatoria y ortográfica, con un máximo de tres consonantes nuevas por módulo. El MVP cubre Módulos 0–2; el resto queda como post-MVP. Todo el currículo está sujeto a revisión del docente o logopeda `[POR CONFIRMAR]`.

### 5.1 Mapa de módulos y equivalencia con la v2.0

| Módulo v2.1 | Contenido nuevo | Equivalente en v2.0 | Estado |
|---|---|---|---|
| 0 | Vocales y conciencia sonora | 0 | MVP |
| 1 | `M`, `P` | 1 | MVP |
| 2 | `L`, `S`, `T` | 2 | MVP |
| 3 | `D`, `N` + sílabas cerradas y plurales con *-s* | 3 | Post-MVP |
| 4 | `C` fuerte, `F`, `B` | 4 | Post-MVP |
| 5 | `R` suave, `R` inicial y `RR` | 5 (parte) | Post-MVP |
| 6 | `V`, `Ñ` | 5 (parte) | Post-MVP |
| 7 | `G` suave (*ga, go, gu*), `J` | 6 (parte) | Post-MVP |
| 8 | Dígrafos `CH`, `LL` y `Y` | 6 (parte) | Post-MVP |
| 9 | Ortografía contextual (9A y 9B) | 7 | Post-MVP |
| 10 | Diptongos e hiatos | Nuevo | Post-MVP |
| 11 | Sílabas trabadas | 8 | Post-MVP |
| 12 | Lectura comprensiva inicial | 9 | Post-MVP |

### Módulo 0: Las vocales y conciencia sonora (MVP)
- **Objetivo:** reconocer visual y auditivamente las 5 vocales (`A, E, I, O, U`) en mayúscula y minúscula, e identificar el sonido inicial de objetos cotidianos.
- **Vocabulario clave:** *Avión, elefante, iglú, oso, uva, ala, ojo.*
- **Nota:** en este módulo las palabras se trabajan solo por **escucha y sonido inicial**; no se exige leerlas completas (contienen letras y grupos aún no enseñados).

### Módulo 1: Consonantes bilabiales y nasales (`M`, `P`) (MVP)
- **Objetivo:** formar las primeras sílabas directas (`ma, me, mi, mo, mu` / `pa, pe, pi, po, pu`) y unirlas para leer las primeras palabras con significado afectivo.
- **Vocabulario base:** *ama, mamá, papá, mapa, puma, pipa, mimo, pomo, mi.*
- **Frases decodificables:** *“Mamá ama a papá.”*, *“Mi mamá me ama.”*
- **Nota:** *pie* y *mío* salen de este módulo (diptongo e hiato) y pasan al Módulo 10.

### Módulo 2: Consonantes líquidas y dentales (`L`, `S`, `T`) (MVP)
- **Objetivo:** ampliar el repertorio silábico (`la, le, li, lo, lu` / `sa… su` / `ta… tu`) e introducir el artículo *la*.
- **Vocabulario base:** *luna, sala, mesa, pata, lata, sopa, suma, lupa, sapo, mula, pelota, tomate.*
- **Palabras de vista:** *el, es, de, y* (se muestran enteras, sin desglose silábico, hasta que se enseñen sus grafemas o sílabas cerradas).
- **Frases decodificables:** *“Mamá toma sopa.”*, *“Papá pasa la pelota.”*, *“La luna sale.”*, *“El sapo sale.”*, *“La sopa es de mamá.”*
- **Nota:** *sol*, *el* como sílaba y los plurales con *-s* salen de este módulo; se enseñan en el Módulo 3.

### Módulo 3: Consonantes dentales y nasales (`D`, `N`) + sílabas cerradas — post-MVP
- **Objetivo:** dominar `da-du` y `na-nu`, incorporando sílabas inversas y cerradas simples (`an, en, in, on, un`, `al, el`), y los plurales con *-s*.
- **Vocabulario base:** *dado, dedo, nido, nudo, mano, mono, lana, dama, pan, sol, sal, mundo, tinta, monte, un, el; plurales: mesas, patas, lunas.*
- **Nota:** `D` y `B` (Módulo 4) son visualmente confundibles; ver decisión sobre distanciarlos en la sección 20.

### Módulo 4: Consonantes velares y labiodentales (`C` fuerte: *ca, co, cu*, `F`, `B`) — post-MVP
- **Objetivo:** introducir `ca, co, cu` (reservando *ce, ci* para el Módulo 9 para evitar confusión), `fa-fu` y `ba-bu`.
- **Vocabulario base:** *casa, cama, coco, cuna, foca, foto, café, bote, boca, nube, bebé.*

### Módulo 5: Vibrantes (`R` suave, `R` inicial / `RR`) — post-MVP
- **Objetivo:** diferenciar el sonido suave de la *r* intervocálica (*loro, pera*) frente a la *r* inicial o doble *rr* (*ratón, perro*).
- **Vocabulario base:** *pera, loro, toro, oro, aro, rata, rama, rosa, ropa, ratón, perro, carro.*
- **Nota:** los casos de *r* fuerte tras *n, l, s* (*Enrique*, *alrededor*) quedan fuera por ahora.

### Módulo 6: Labiodental y palatal (`V`, `Ñ`) — post-MVP
- **Objetivo:** introducir *v* (que suena igual que *b*, y se enseña como ortografía) y *ñ*.
- **Vocabulario base:** *vaca, vaso, vela, nave, uva, piña, niño, moño, baño, uña, año.*

### Módulo 7: Velares suaves (`G`: *ga, go, gu*, `J`) — post-MVP
- **Objetivo:** distinguir el sonido de *g* suave (*ga, go, gu*) del de *j*, evitando todavía *ge, gi*.
- **Vocabulario base:** *gato, goma, gusano, mago, lago, jugo, jabón, jirafa, ojo.*

### Módulo 8: Dígrafos (`CH`, `LL`, `Y`) — post-MVP
- **Objetivo:** comprender sonidos compuestos con dos letras (`ch, ll`) y el uso de *y* como consonante.
- **Vocabulario base:** *leche, ficha, chivo, chupete, llave, pollo, silla, calle, yoyo, yema.*
- **Nota:** en variantes yeístas *ll* e *y* suenan igual; se enseñan como grafías distintas del mismo sonido.

### Módulo 9: Ortografía contextual — post-MVP
- **9A:** `QUE-QUI`, `GUE-GUI` (y *güe-güi*), `H` muda.
- **9B:** `CE-CI`, `GE-GI`, `Z`.
- **Objetivo:** superar las reglas ortográficas especiales del español mediante asociación visual y auditiva constante.
- **Vocabulario base:** *queso, bosque, guitarra, juguete, cepillo, cine, girasol, zapato, helado, hoja.*
- **Nota:** en español con seseo, *ce, ci, za, zo, zu* suenan como *se, si, sa, so, su*; se enseña como ortografía.

### Módulo 10: Diptongos e hiatos — post-MVP
- **Objetivo:** leer sílabas con dos vocales juntas (diptongos) y las que se separan (hiatos).
- **Vocabulario base:** *pie, mío, tía, día, diente, agua, aire, cielo, puerta, fuego.*

### Módulo 11: Sílabas trabadas / grupos consonánticos (`BL, BR, PL, PR, CL, CR, FL, FR, GL, GR, TR, DR`) — post-MVP
- **Objetivo:** lograr fluidez en sílabas complejas de tres letras antes de pasar a lectura de oraciones cortas.
- **Vocabulario base:** *blusa, brazo, plato, primo, clavo, crema, flor, fruta, globo, tigre, tren, dragón.*

### Módulo 12: Lectura comprensiva inicial (frases cortas) — post-MVP
- **Objetivo:** conectar 3 a 5 palabras conocidas para formar oraciones con sentido completo y asociarlas a una escena ilustrada.
- **Ejemplos:** *“El gato toma leche”*, *“Mi mamá ama a papá”*, *“La rana salta en el lago”*.

---

## 6. Reglas de secuenciación y validación automática del currículo

Para que cualquier persona pueda ampliar el contenido sin romper la progresión pedagógica, las reglas se codifican en una herramienta de línea de comandos (`curriculum-lint`) que se ejecuta localmente y en CI.

### 6.1 Reglas

| # | Regla | Severidad |
|---|---|---|
| R1 | Cada palabra marcada como decodificable usa solo grafemas y sílabas introducidos en el módulo actual o en anteriores | Error |
| R2 | Un módulo introduce como máximo 3 consonantes nuevas | Error |
| R3 | No hay sílabas cerradas, trabadas, diptongos ni hiatos antes de su módulo (salvo palabras de vista declaradas) | Error |
| R4 | Las palabras de vista están declaradas explícitamente por módulo y no se usan como ejercicios de armado silábico | Error |
| R5 | Las sílabas de cada palabra, concatenadas, reproducen exactamente su texto (incluida la tilde) | Error |
| R6 | Todo audio, ilustración y referencia de distractor existe en `assets/` | Error |
| R7 | Cada palabra tiene al menos un distractor silábico y al menos un distractor visual | Error |
| R8 | Las frases decodificables solo contienen palabras decodificables y palabras de vista ya declaradas | Error |
| R9 | No hay palabras repetidas entre módulos, salvo que se marquen como `review: true` | Aviso |
| R10 | Pares visualmente confundibles (`b/d`, `p/q`, `b/p`) no se introducen en módulos consecutivos | Aviso |
| R11 | Cada ilustración tiene texto alternativo y una licencia declarada | Error |
| R12 | Cada palabra de un módulo tiene vocabulario compatible con la variante de español declarada | Aviso |

### 6.2 Uso

- `cargo run -p curriculum-lint -- assets/curriculum/es-419` valida un paquete de contenido.
- En CI, un error en cualquier regla bloquea la publicación.
- Los avisos se muestran como anotaciones en el *pull request* pero no bloquean.
- El validador es también la documentación viva del método: la lista de reglas se publica en `docs/pedagogia.md`.

---

## 7. Mecánica didáctica de cada lección

### 7.1 Estructura de una lección

- Una **lección** agrupa 2–3 palabras nuevas del módulo y toma entre 5 y 8 minutos `[POR CONFIRMAR con pruebas con niños]`.
- Cada palabra se trabaja en **3 pasos interactivos obligatorios** (7.2 a 7.4).
- Al inicio de cada lección se intercalan 1–2 ítems de **repaso** de sílabas débiles (sección 12.3), presentados igual que el contenido nuevo, sin etiqueta de “repaso”.
- Al final de los Módulos 1 y 2, una **mini-lectura** de 1–3 frases decodificables (sección 5) con resaltado sincronizado y botón de escucha.
- Al superar los 10 minutos de uso continuo, aparece una invitación suave a descansar (icono y voz), sin bloquear la actividad.

### 7.2 Paso 1: Escuchar y observar (modelado)
- Aparece una ilustración grande y atractiva (ej. una *mesa*).
- Debajo aparecen las sílabas separadas en tarjetas grandes: `[ me ]` `[ sa ]`.
- Al tocar el botón de altavoz o tocar la tarjeta, la app reproduce el audio de cada sílaba iluminando exactamente la tarjeta que está sonando, y luego pronuncia la palabra completa (*“me - sa… ¡mesa!”*).
- El niño puede repetir el audio cuantas veces quiera.

### 7.3 Paso 2: Conectar y armar (construcción kinestésica)
- Se muestra la ilustración y dos espacios vacíos con contorno punteado: `[ ___ ]` `[ ___ ]`.
- En la parte inferior aparecen 3 o 4 fichas silábicas desordenadas (incluyendo 1 o 2 distractores fonéticos, ej. `me`, `sa`, `ma`, `so`).
- El niño arrastra (o toca en orden) las sílabas hacia los espacios vacíos. La interacción se implementa con **Pointer Events** (no con la API HTML5 de arrastrar y soltar, que se comporta mal en pantallas táctiles), y siempre existe la alternativa de **tocar la ficha y luego tocar el hueco**.
- Cada vez que toca una ficha, esta pronuncia su sonido para ayudarle a autoevaluarse antes de soltarla.
- Si la ficha es incorrecta, regresa suavemente a su origen con un sonido amable y una pista visual. Sin penalización.
- Si el niño no logra avanzar tras varios intentos, la app ofrece una pista progresiva (resalta el hueco, luego la ficha correcta) y nunca resuelve el ejercicio sin su participación.

### 7.4 Paso 3: Leer y asociar (reconocimiento activo)
- Se muestra únicamente la palabra escrita (sin dibujo inicial) con apoyo de resaltado silábico opcional si el niño pide pista.
- El niño debe leerla y seleccionar entre 3 ilustraciones cuál corresponde a lo que acaba de leer.
- **Distractores exigentes:** al menos un distractor es una palabra gráficamente parecida (*mesa/misa*, *mapa/mamá*, *pata/lata*), para que no se pueda acertar por simple descarte.
- **Variante con pseudopalabras (opcional en MVP, obligatoria en la prueba de dominio):** se muestra una palabra inventada (*mupa*) y el niño debe tocar la ficha que suena igual al escucharla, o arma la palabra a partir del audio. Sirve para comprobar que está decodificando y no memorizando imágenes.

### 7.5 Reglas transversales
- Audio siempre repetible.
- Sin cronómetros.
- Sin pantallas de “Perdiste”.
- Botones táctiles de mínimo 64×64 px, con espacio suficiente entre sí; los botones principales pueden ser mayores `[POR CONFIRMAR con pruebas]`.
- Instrucciones guiadas por voz, no por texto.
- La **primera pantalla** siempre requiere un toque (“Toca para empezar”): los navegadores no permiten reproducir audio hasta que haya un gesto del usuario.
- Los ejercicios no se interrumpen con actualizaciones de la app (sección 11.4).

### 7.6 Post-MVP: trazado de letras
- Modo de trazado con el dedo sobre la letra guía, usando Pointer Events y un canvas ligero, sin evaluación estricta de trazo (se valida el recorrido general, no la precisión).

---

## 8. Evaluación de fin de módulo (mini-reto sin estrés)

Al completar las palabras de un módulo, se desbloquea una **Prueba de Dominio (5 retos rápidos)** diseñada para validar el aprendizaje sin generar ansiedad.

- **Estructura:** 2 ejercicios de armado de palabras por audio (dictado silábico visual), 2 ejercicios de lectura palabra-imagen y 1 ejercicio de completar la sílaba faltante. Al menos 1 de los 5 ítems usa una pseudopalabra.
- **Banco de ítems:** los 5 retos se sacan de un banco más grande (mínimo 12–15 ítems por módulo) para que reintentar no repita exactamente la misma prueba.
- **Criterio de dominio sugerido:** 4 de 5 aciertos **y** ninguna sílaba fallada de forma repetida. Los resultados se guardan **por sílaba** (sección 12.3), no solo como puntaje del módulo.
- **Retroalimentación adaptativa:** si el niño falla una sílaba específica (ej. confunde *pa* con *ma*), la prueba no lo bloquea con mensajes negativos; le entrega una medalla de esfuerzo y le sugiere repasar las 2 palabras donde tuvo duda antes de darle su insignia de módulo completado.
- **Lenguaje:** se evita “aprobado/reprobado”; se usa “dominio sugerido” o “recomendación de repaso”.
- **Control del adulto:** el adulto puede desbloquear un módulo manualmente, o marcar una prueba como superada, desde la zona adulta.
- **Prueba de ubicación opcional:** al crear un perfil, el adulto puede lanzar una prueba breve de vocales y primeras sílabas para sugerir el módulo de inicio, de modo que un niño que ya domina las vocales no repita el Módulo 0.

---

## 9. Motivación y recompensas

- **Álbum de pegatinas:** cada palabra completada desbloquea una pegatina (la ilustración de la palabra) en un álbum personal; coleccionar es el objetivo, no competir.
- **Sin rachas, ranking ni pérdidas:** no hay contadores diarios que se rompan, ni comparaciones entre perfiles, ni elementos que se pierdan por no jugar.
- **Celebraciones breves:** animación y sonido de 1–2 segundos al completar un paso; duración corta para no interrumpir el ritmo.
- **Recompensa por esfuerzo, no por perfección:** el feedback valora intentar y corregirse (“¡Casi!”, “¡Otra vez!”).
- **Mascota opcional:** un personaje que “habla” las instrucciones con voz grabada; es un elemento de producción post-MVP si el costo de audio e ilustración lo permite `[POR CONFIRMAR]`.

---

## 10. Accesibilidad y diseño sensorial

Meta: **WCAG 2.2 nivel AA** donde aplique a la interfaz de la app y de la zona adulta.

| Área | Requisito |
|---|---|
| Color | La distinción consonante/vocal nunca depende solo del color: se refuerza con forma, borde o posición (aprox. 1 de cada 12 niños varones tiene daltonismo) |
| Contraste | Texto y controles con contraste mínimo 4.5:1 (texto grande 3:1) |
| Tipografía | Fuente de alfabetización con formas inequívocas (ej. *Andika*), autoalojada, tamaño mínimo grande en el contenido de lectura |
| Táctil | Objetivos de mínimo 64×64 px, con separación para evitar toques accidentales; alternativa de toque para cada arrastre |
| Movimiento | Respeta `prefers-reduced-motion`; ajuste manual para reducir animaciones; sin destellos |
| Audio | Control de volumen visible en la zona adulta; sonidos de feedback suaves y breves; opción de silenciar efectos y mantener voz |
| Modo tranquilo | Opción en zona adulta para reducir estímulos (menos animación, menos sonidos de celebración) |
| Orientación | Funciona en vertical y horizontal sin pérdida de contenido |
| Teclado y lector de pantalla | Zona adulta totalmente operable con teclado y con etiquetas accesibles; actividades infantiles con alternativa de teclado/conmutador como mejora gradual |
| Idioma | Atributo `lang="es"` y variante declarada; el contenido en otras lenguas se marca con su `lang` |
| Ayuda visual | Posibilidad de aumentar tamaño del texto de lectura desde la zona adulta |

---

## 11. Arquitectura tecnológica (Rust + WASM en GitHub Pages)

Para cumplir con el objetivo de ser una aplicación ultrarrápida, gratuita, mantenible y alineada con el ecosistema moderno de **Rust**, se propone la siguiente arquitectura.

### 11.1 Stack técnico recomendado

- **Lenguaje core:** **Rust** compilado a `wasm32-unknown-unknown`.
- **Framework UI en Rust:**
  - **Opción A (recomendada para el MVP):** **Leptos** o **Dioxus**. Renderizan DOM nativo con animaciones CSS suaves, excelente accesibilidad táctil, diseño responsivo y facilidad para eventos *Pointer*. Generan paquetes WASM livianos (≈ 300 KB–1.2 MB, a verificar con el proyecto real), ideales para carga instantánea en GitHub Pages.
  - **Opción B (descartada para el MVP):** **Bevy** en modo 2D ligero o **egui** sobre `<canvas>` WebGL/WebGPU. Añade complejidad innecesaria para una UI táctil basada en DOM.
  - La elección final (Leptos o Dioxus) se registra en un **ADR** (*Architecture Decision Record*) en `docs/adr/`, con los criterios usados: experiencia del equipo, tamaño del binario, madurez de la accesibilidad y estabilidad de la API. Estos frameworks evolucionan rápido, así que se fijan las versiones en `Cargo.lock` y las actualizaciones mayores se hacen de forma planificada. `[POR CONFIRMAR: ¿el equipo ya sabe Rust? ¿hay fecha límite?]`
- **Interacción táctil:** *Pointer Events* para arrastrar y soltar, con alternativa de toque (ver 7.3).
- **Tipografía:** fuentes autoalojadas en `assets/fonts/`; **no se usan CDN de fuentes** ni recursos de terceros.

### 11.2 Motor de audio (híbrido offline)

- **Web Audio API (`web-sys`)** para reproducción de efectos (acierto, encaje de ficha, celebración) y de locuciones pregrabadas.
- **Desbloqueo por gesto:** el `AudioContext` se crea o reanuda en el primer toque del usuario (“Toca para empezar”); sin esto, iOS y otros navegadores no reproducen audio.
- **Formato:** se elige un formato con soporte comprobado en los navegadores objetivo, y se prueba en iOS/iPadOS antes de producir todo el audio. Si un solo formato no cubre todos los dispositivos, se genera un formato alternativo (por ejemplo AAC en `.m4a`) y se selecciona en tiempo de ejecución. `[POR CONFIRMAR tras pruebas en dispositivos reales]`
- **Archivos por palabra con marcas de tiempo:** cada palabra se graba como un único clip (*“me - sa… ¡mesa!”*) con un arreglo de tiempos por sílaba (`segments_ms`) en el JSON del currículo; así el resaltado tipo karaoke se sincroniza con precisión sin cortar audios a mano en la app.
- **Carga diferida por módulo:** los audios de cada módulo se descargan al abrir ese módulo o al instalarse la app (según la estrategia de caché, 11.4).
- **Voz propia del adulto (en lugar de TTS):** para palabras personalizadas, el adulto graba su voz desde la zona adulta (`MediaRecorder`, permiso de micrófono solo ahí). Los clips se guardan en `IndexedDB` en el dispositivo. La síntesis de voz del navegador (`SpeechSynthesis`) se limita a un último recurso, porque pronuncia mal sílabas aisladas.

### 11.3 Gestión de estado y persistencia local

- **Estructuras serializadas** con `serde` + `serde_json`.
- **IndexedDB** para el progreso, los perfiles y las grabaciones del adulto (mediante `web-sys` o una librería ligera); **LocalStorage** solo para preferencias mínimas (perfil activo, volumen, ajustes de movimiento).
- **Almacenamiento persistente:** al iniciar, la app solicita almacenamiento persistente (`navigator.storage.persist()`) cuando el navegador lo permite.
- **Riesgo en iOS/Safari:** los datos de sitios web que no se usan durante varios días pueden ser eliminados por el navegador, salvo que la PWA esté instalada en la pantalla de inicio. Mitigaciones: invitar al adulto a **instalar la PWA**, mostrar un **recordatorio de exportar el progreso** cada cierto número de lecciones, y mostrar la fecha de la última exportación en la zona adulta.
- **Múltiples perfiles** locales (ej. *“Sofía”*, *“Mateo”*), sin contraseñas ni correos; se recomienda usar un apodo y no el nombre completo.
- **Exportación / importación:** JSON con `schema_version`, `app_version` y fecha. Al importar se valida el esquema, se ofrece una vista previa y se pide confirmación antes de sobrescribir; un archivo corrupto o de una versión desconocida nunca borra los datos existentes.
- **Migraciones:** cada cambio de esquema incrementa `schema_version` y añade una función de migración con su prueba unitaria.
- **Varias pestañas:** se detecta el caso de dos pestañas abiertas sobre los mismos datos (por ejemplo, con `BroadcastChannel`) para evitar escrituras que se pisen.

### 11.4 Modo offline (PWA)

- `manifest.json` + **Service Worker** que cachea el binario `.wasm`, HTML/JS generados por `trunk`, fuentes, audio e ilustraciones SVG.
- **Versionado de caché obligatorio** para no servir versiones viejas del `.wasm`.
- **Flujo de actualización seguro:** cuando hay una versión nueva, el Service Worker queda en espera y la app muestra un aviso discreto en la zona adulta (“Hay una actualización. Aplicar ahora”). Nunca se recarga la app en medio de una lección.
- **Estrategia de caché:** *precache* del núcleo (binario, UI, fuentes, Módulos 0–2) y descarga diferida de módulos posteriores cuando existan. Debe existir una pantalla de “instalando contenido offline” que informe del progreso de la descarga, con la voz y los iconos de siempre.
- **Ruta base en GitHub Pages:** si el repositorio se publica como *project page* (`usuario.github.io/lectura-rust-wasm/`), hay que configurar la URL pública en Trunk y el alcance (*scope*) del Service Worker y del `manifest.json` para esa ruta; es una fuente frecuente de errores de offline y de instalación.
- **Sin peticiones externas:** la app no debe hacer ninguna petición a otros dominios en tiempo de ejecución; esto se comprueba en CI (sección 16).

### 11.5 Presupuesto de rendimiento y compatibilidad `[POR CONFIRMAR con mediciones]`

| Métrica | Objetivo propuesto |
|---|---|
| Binario `.wasm` (optimizado con `wasm-opt`) | ≤ 1.5 MB |
| Peso total offline del MVP (Módulos 0–2: código, audio, SVG, fuentes) | ≤ 10 MB |
| Tiempo hasta interactivo en tablet de gama media con red 4G (primera carga) | ≤ 4 s |
| Arranque posterior con caché | ≤ 1.5 s |
| Fotogramas en arrastre de fichas | Fluido, sin saltos perceptibles en tablet de gama media |
| Lighthouse (PWA, Rendimiento, Accesibilidad) | Sin errores de instalabilidad; Accesibilidad ≥ 95 |

**Matriz de compatibilidad (mínimo):** últimas dos versiones mayores de Chrome/Edge y Firefox en escritorio y Android, y Safari en iPadOS/iOS `[POR CONFIRMAR: versión mínima de iOS/iPadOS]`. Se prueba en al menos un dispositivo real de cada familia (Android de gama baja, iPad, portátil). Firefox de escritorio no ofrece instalación de PWA, pero la app debe seguir funcionando como página web con caché.

### 11.6 Estructura del repositorio en GitHub

```text
lectura-rust-wasm/
├── .github/
│   ├── workflows/
│   │   ├── ci.yml                    # fmt, clippy, tests, curriculum-lint, build, comprobaciones
│   │   └── deploy-gh-pages.yml       # Compila Rust->WASM con Trunk y publica automáticamente
│   └── ISSUE_TEMPLATE/              # Plantillas: error, propuesta de contenido, accesibilidad
├── assets/
│   ├── audio/                        # Audios por variante: es-419/m00, m01, m02...
│   ├── illustrations/                # SVG livianos con texto alternativo y licencia declarada
│   ├── fonts/                        # Fuentes autoalojadas (licencias OFL)
│   └── curriculum/
│       └── es-419/                   # JSON/TOML con módulos, palabras, sílabas y frases
├── crates/
│   ├── app/                          # Aplicación WASM (UI + motor)
│   │   └── src/
│   │       ├── main.rs               # Punto de entrada WASM
│   │       ├── models/
│   │       │   ├── module.rs         # Módulo, Palabra, Sílaba, Frase y Evaluación
│   │       │   ├── progress.rs       # Perfil, medallas, pegatinas y dominio por sílaba
│   │       │   ├── schema.rs         # Validación del currículo y del progreso
│   │       │   └── migrations.rs     # Migraciones de esquema
│   │       ├── engine/
│   │       │   ├── audio.rs          # Web Audio API, desbloqueo y sincronización de resaltado
│   │       │   ├── storage.rs        # IndexedDB, almacenamiento persistente, import/export
│   │       │   ├── scheduler.rs      # Selección de repaso espaciado
│   │       │   └── evaluator.rs      # Lógica pedagógica de validación y pistas adaptativas
│   │       └── ui/
│   │           ├── start.rs          # "Toca para empezar" y desbloqueo de audio
│   │           ├── home.rs           # Mapa visual de módulos (camino de aprendizaje)
│   │           ├── lesson.rs         # Pantalla interactiva de 3 pasos
│   │           ├── quiz.rs           # Prueba final de módulo
│   │           ├── album.rs          # Álbum de pegatinas
│   │           └── parent_zone.rs    # Zona adulta protegida
│   └── curriculum-lint/              # Validador del currículo (reglas R1–R12)
├── docs/
│   ├── adr/                          # Registros de decisiones de arquitectura
│   ├── pedagogia.md                  # Fundamento, secuencia y reglas del método
│   └── produccion-contenido.md       # Guía de grabación de audio e ilustración
├── tests/
│   └── e2e/                          # Pruebas de extremo a extremo (incluido modo offline)
├── index.html                        # Shell HTML + registro de Service Worker
├── Cargo.toml                        # Workspace de Rust
├── Trunk.toml                        # Configuración de empaquetado estático (incluye URL pública)
├── CONTRIBUTING.md                   # Cómo aportar contenido, código y traducciones
├── CODE_OF_CONDUCT.md
├── CREDITS.md                        # Atribuciones de audio, ilustraciones y fuentes
├── PRIVACY.md                        # Aviso de privacidad (en lenguaje claro)
├── LICENSE-MIT / LICENSE-APACHE      # Licencias del código
├── LICENSE-CONTENT                   # Licencia del contenido
└── README.md
```

---

## 12. Modelo de datos

### 12.1 Currículo (ejemplo abreviado de un módulo)

```json
{
  "schema_version": 1,
  "locale": "es-419",
  "module": {
    "id": "m02",
    "title": "Las consonantes L, S, T",
    "new_graphemes": ["l", "s", "t"],
    "syllables": ["la", "le", "li", "lo", "lu", "sa", "se", "si", "so", "su", "ta", "te", "ti", "to", "tu"],
    "sight_words": ["el", "es", "de", "y"],
    "words": [
      {
        "id": "mesa",
        "text": "mesa",
        "syllables": ["me", "sa"],
        "decodable": true,
        "image": "illustrations/m02/mesa.svg",
        "image_alt": "Una mesa de madera",
        "audio": {
          "file": "audio/es-419/m02/mesa.ogg",
          "segments_ms": [[0, 450], [600, 1050], [1250, 1900]]
        },
        "syllable_distractors": ["ma", "so"],
        "image_distractors": [
          { "word": "misa", "similar": true },
          { "word": "pata", "similar": false }
        ]
      }
    ],
    "pseudowords": [
      { "text": "sipo", "syllables": ["si", "po"] }
    ],
    "sentences": [
      { "id": "s01", "text": "Mamá toma sopa.", "words": ["mamá", "toma", "sopa"] }
    ]
  }
}
```

Notas: `segments_ms` contiene primero un segmento por cada sílaba y, al final, el de la palabra completa. El formato de audio de los ejemplos es ilustrativo (ver 11.2).

### 12.2 Progreso y exportación (ejemplo abreviado)

```json
{
  "schema_version": 1,
  "app_version": "0.1.0",
  "exported_at": "2026-12-13T10:00:00Z",
  "profiles": [
    {
      "id": "p_01",
      "display_name": "Sofía",
      "avatar": "gato",
      "settings": { "reduce_motion": false, "calm_mode": false, "volume": 0.8 },
      "lesson_counter": 24,
      "modules": {
        "m00": { "status": "completed", "badge": true },
        "m01": { "status": "in_progress", "words_done": ["mamá", "papá", "mapa"] }
      },
      "syllables": {
        "ma": { "box": 4, "seen": 9, "correct": 8, "last_lesson": 23 },
        "pa": { "box": 2, "seen": 6, "correct": 3, "last_lesson": 22 }
      },
      "stickers": ["mamá", "papá", "mapa"]
    }
  ]
}
```

Las grabaciones de voz del adulto no se incluyen por defecto en la exportación (por tamaño); se ofrece como opción aparte `[POR CONFIRMAR]`.

### 12.3 Modelo de dominio por sílaba (repaso espaciado)

| Elemento | Regla |
|---|---|
| Cajas | 5 niveles de dominio por sílaba (1 = nueva o débil, 5 = consolidada) |
| Acierto | La sílaba sube una caja |
| Error | La sílaba baja una caja (nunca cae por debajo de la caja 1); el niño no recibe mensaje negativo |
| Intervalos | Se miden en **lecciones**, no en días, para no generar presión por la frecuencia de uso |
| Selección de repaso | Cada lección incorpora hasta 2 sílabas de las cajas 1–3, priorizando las menos recientes |
| Dominada | Caja 4 o 5 |
| Datos del adulto | La zona adulta muestra, por módulo, las sílabas dominadas y las que necesitan práctica |

---

## 13. Zona adulta protegida

### 13.1 Acceso
- Compuerta de acceso de **fricción** (por ejemplo, mantener pulsado un botón 3 segundos y resolver una operación simple); su objetivo es evitar toques accidentales del niño, no ofrecer seguridad real.
- No se usan contraseñas ni correos.

### 13.2 Funciones del MVP
- Crear, renombrar, elegir avatar y eliminar perfiles (1–3).
- Ver avance por módulo y lista de sílabas que necesitan práctica.
- Reiniciar un perfil o un módulo, con confirmación explícita.
- Desbloquear módulos manualmente y lanzar la prueba de ubicación opcional.
- Exportar e importar el progreso (con aviso de “última exportación”).
- Ajustes: volumen, reducir movimiento, modo tranquilo, tamaño del texto de lectura.
- Instalar la app y aplicar actualizaciones disponibles.
- Borrar todos los datos del dispositivo.

### 13.3 Funciones post-MVP
- Mapa de calor por sílaba con histórico por lección.
- Hojas imprimibles sin conexión (trazado, lectura de sílabas y palabras) con estilos de impresión.
- Palabras personalizadas con grabación de voz propia (11.2) y validación con el linter en el propio dispositivo.
- Paquetes de contenido por variante del español.

---

## 14. Privacidad, licencias y gobernanza

### 14.1 Privacidad
- Sin PII. Perfiles solo con apodo local. Sin telemetría. Sin cookies de seguimiento. Sin peticiones a terceros en tiempo de ejecución (fuentes, scripts e imágenes autoalojados).
- El micrófono se usa únicamente en la zona adulta, para grabar la voz del adulto; las grabaciones permanecen en el dispositivo.
- Se publica un `PRIVACY.md` en lenguaje claro que explica qué se guarda, dónde, cómo exportarlo y cómo borrarlo.
- `[POR CONFIRMAR: ¿la app será pública para menores? ¿Hace falta aviso parental o revisión legal (GDPR, COPPA u otras normas locales de protección de datos de menores)?]`. Aunque no se recopilen datos, conviene una revisión legal antes de publicar.
- Si en el futuro se añade cualquier tipo de medición, será **opcional, anónima, local por defecto** y se documentará antes de implementarse.

### 14.2 Licencias
| Elemento | Licencia propuesta |
|---|---|
| Código | MIT o Apache-2.0 (doble licencia) |
| Currículo (JSON, guías pedagógicas) | CC BY 4.0 o CC BY-SA 4.0 `[POR CONFIRMAR]` |
| Audio e ilustraciones | CC BY 4.0, CC BY-SA 4.0 o CC0, según acuerdo con quien los cree `[POR CONFIRMAR]` |
| Fuentes tipográficas | SIL OFL u otra licencia libre, con atribución en `CREDITS.md` |

Cada recurso de terceros se registra en `CREDITS.md` con autor, fuente y licencia; quien graba la voz firma una autorización clara de uso bajo la licencia elegida.

### 14.3 Gobernanza open source
- `CONTRIBUTING.md` con tres vías: **contenido** (editar JSON y pasar el linter), **código** y **revisión pedagógica**.
- Plantillas de *issues* para errores, propuestas de contenido y problemas de accesibilidad.
- `CODE_OF_CONDUCT.md`.
- Los cambios al currículo requieren revisión de una persona con perfil docente o de logopedia, además de la revisión técnica.

---

## 15. Producción de contenido (audio e ilustraciones)

### 15.1 Volumen estimado para el MVP (Módulos 0–2)

| Tipo | Estimación |
|---|---|
| Sonidos de letras, sílabas y palabras | ≈ 60–70 clips |
| Frases decodificables y pseudopalabras | ≈ 10–15 clips |
| Palabras distractoras (con audio e ilustración) | ≈ 10–15 clips |
| Instrucciones por voz y frases de ánimo | ≈ 25–30 clips |
| Efectos de sonido (acierto, encaje, celebración, error amable) | ≈ 8–10 |
| **Total de audios** | **≈ 120–160** |
| **Ilustraciones SVG** | **≈ 40–55** |

### 15.2 Guía de grabación de voz
- Locutor/a nativo de la variante elegida, con dicción clara y ritmo calmado, sin exageración infantil.
- Sala silenciosa y distancia constante al micrófono; grabación maestra sin compresión (por ejemplo WAV) y exportación final a los formatos de la app.
- Sonidos de consonantes oclusivas sin vocal añadida; sílabas grabadas de forma natural dentro de la palabra y también aisladas.
- Normalización de volumen entre todos los clips y recorte consistente del silencio inicial y final.
- Convención de nombres: `m02_mesa.ogg`, `m02_syl_sa.ogg`, `ui_toca_para_empezar.ogg`.
- Revisión del audio por el docente o logopeda antes de integrarlo.

### 15.3 Guía de ilustración
- Estilo consistente, alto contraste, un solo objeto principal, fondo limpio y sin texto dentro de la imagen.
- Imágenes inequívocas: si un objeto puede confundirse con otro (*mesa/silla*, *pata/pie*), se rediseña o se cambia la palabra.
- SVG optimizados (objetivo ≤ 20 KB cada uno), con texto alternativo y licencia declarada.
- `[POR CONFIRMAR: política sobre ilustraciones generadas con IA, su licencia y su revisión]`.

### 15.4 Flujo de trabajo
1. Se aprueba la lista de palabras del módulo (con el linter en verde).
2. Se redacta el guion de audio y se graba.
3. Se ilustra y se optimiza el SVG.
4. Se integra, se ejecuta el linter y se revisa pedagógicamente.
5. Se prueba con niños en el siguiente ciclo de pruebas (sección 17).

---

## 16. Calidad y pruebas

### 16.1 Canal de integración continua (`ci.yml`)
1. `cargo fmt --check` y `cargo clippy -- -D warnings`.
2. `cargo test` nativo (lógica pedagógica, repaso espaciado, migraciones, validación de importación).
3. `wasm-bindgen-test` en navegador para la lógica que depende de APIs web.
4. **`curriculum-lint`** sobre todos los paquetes de contenido (sección 6).
5. `trunk build --release` y control de tamaño del `.wasm` y del peso total de caché frente al presupuesto (11.5).
6. Comprobación de que la compilación final **no contiene peticiones a dominios externos**.
7. Pruebas de extremo a extremo (Playwright) incluyendo: primera carga con red, recarga **sin red**, lección completa, quiz, exportar e importar y actualización de versión.
8. Auditoría de accesibilidad automática (por ejemplo axe) y Lighthouse.
9. Despliegue a GitHub Pages solo desde la rama principal y con todo en verde.

### 16.2 Pruebas manuales en dispositivos reales
- Al menos: un teléfono Android de gama baja, una tablet Android, un iPad y un portátil.
- Escenarios: modo avión tras instalar, reanudación de audio tras bloquear la pantalla, instalación en la pantalla de inicio, importación de un archivo de otro dispositivo, actualización de versión con una lección abierta.

### 16.3 Pruebas con niños (usabilidad)
- **Ronda 1 (prototipo):** 3–5 niños de la edad objetivo con una palabra completa; **ronda 2 (MVP):** 5–8 niños con una lección real.
- El facilitador no ayuda salvo que el niño lo pida o se frustre; observa y anota.
- Se registran: ¿entendió qué hacer sin instrucciones escritas?, ¿dónde dudó o se frustró?, ¿tocó fuera de los objetivos?, ¿pidió repetir el audio?, ¿quiso seguir jugando?
- Consentimiento informado de madres, padres o tutores; no se guardan datos personales; las grabaciones de pantalla o vídeo solo se hacen con autorización expresa.

### 16.4 Medir el éxito sin telemetría
- Criterios cualitativos de las pruebas con niños (16.3) y de la prueba piloto (sección 17).
- Cuestionario breve y opcional para adultos (formulario externo, no integrado en la app).
- Conteo de descargas o estrellas del repositorio como indicador de adopción, sin información personal.

---

## 17. Roadmap por hitos (sin fechas fijas)

| Hito | Contenido | Resultado esperado |
|---|---|---|
| H0. Definición | Resolver las decisiones críticas de la sección 20 (edad, variante, revisor pedagógico, formato de audio, framework) | Documento v2.1 aprobado |
| H1. Prototipo y ronda 1 con niños | Prototipo en HTML/CSS (sin Rust) de una palabra con los 3 pasos | Mecánica validada o ajustada |
| H2. *Vertical slice* en Rust | Una palabra completa de extremo a extremo, offline, publicada en GitHub Pages; pruebas de audio y almacenamiento en iPad y Android reales | Riesgos técnicos principales descartados |
| H3. Contenido Módulos 0–2 | JSON, audio e ilustraciones con linter en verde y revisión pedagógica | Currículo MVP listo |
| H4. MVP funcional | Perfiles, lecciones, pruebas, repaso espaciado, álbum, zona adulta, export/import, PWA | Todos los criterios de la sección 19 en verde |
| H5. Piloto | Ronda 2 con niños, uso real en casa o aula, revisión de accesibilidad | Lista de correcciones y ajustes |
| H6. Lanzamiento v1.0 | Publicación, `PRIVACY.md`, guía de contribución abierta | Proyecto abierto a la comunidad |
| Post-MVP | Módulos 3–12, trazado, hojas imprimibles, palabras con voz propia, mascota | Según resultados del piloto |

La producción de audio e ilustración puede iniciar en paralelo desde el H2, pero solo después de fijar la variante, el formato de audio y el estilo gráfico.

---

## 18. Riesgos y mitigaciones

| Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|
| Pérdida del progreso en Safari/iOS por borrado de datos de sitios inactivos | Alta | Alto | Instalación como PWA, almacenamiento persistente, recordatorios de exportación (11.3) |
| El audio no suena o falla en algunos dispositivos (política de reproducción, formatos) | Media | Alto | Pantalla de inicio con toque, pruebas tempranas en dispositivos reales, formatos alternativos (11.2) |
| Currículo con errores pedagógicos o de decodificación | Media | Alto | Revisión por docente/logopeda, linter, pruebas con niños (6, 16) |
| Mecánica poco comprensible para niños sin instrucciones escritas | Media | Alto | Prototipo y ronda 1 antes de construir en Rust (H1) |
| Producción de audio más lenta o costosa de lo previsto | Media | Alto | Alcance limitado a Módulos 0–2, guion y guía de grabación, producción en paralelo |
| Caché desactualizada o instalación rota en GitHub Pages por la ruta base | Media | Medio | Configurar URL pública y *scope* desde el inicio, pruebas e2e offline, versionado de caché |
| Cambios de API en Leptos/Dioxus | Media | Medio | Versiones fijadas, ADR, actualizaciones planificadas |
| Rendimiento insuficiente en dispositivos de gama baja | Media | Medio | Presupuesto de rendimiento y pruebas en dispositivo real (11.5) |
| Ampliación del alcance (scope creep) | Alta | Medio | Sección 3, hitos y criterios de aceptación |
| Licencias poco claras de audio o ilustraciones | Baja | Alto | `CREDITS.md`, autorizaciones firmadas, regla R11 del linter |
| Curva de aprendizaje de Rust para colaboradores | Media | Medio | Contenido editable en JSON sin Rust, guía de contribución |
| Cumplimiento legal en la publicación para menores | Baja | Alto | Revisión legal antes del H6 (14.1) |

---

## 19. Criterios de aceptación del MVP

- [ ] Un niño de la edad objetivo completa una lección (3 pasos) **sin leer instrucciones y sin ayuda del adulto** en 5–8 minutos, en pruebas con al menos 5 niños.
- [ ] La app funciona **en modo avión** tras la primera carga, en Android, iPad y escritorio.
- [ ] Todo el audio e ilustraciones de Módulos 0–2 está integrado; `curriculum-lint` pasa sin errores.
- [ ] El currículo fue **revisado por un docente o logopeda**.
- [ ] No existen pantallas de “perdiste”, cronómetros, rachas ni mensajes negativos.
- [ ] Zona adulta: crear y borrar perfiles, ver progreso, reiniciar, exportar e importar, borrar todos los datos; todo en menos de un minuto para tareas básicas.
- [ ] Exportar en un dispositivo e importar en otro restaura el progreso sin pérdida.
- [ ] Una actualización de la app **no interrumpe** una lección en curso.
- [ ] La app no realiza peticiones a dominios externos en tiempo de ejecución.
- [ ] Cumple los presupuestos de rendimiento de 11.5 o están documentadas las excepciones.
- [ ] Accesibilidad: sin dependencia exclusiva del color, `prefers-reduced-motion` respetado, zona adulta operable con teclado, contraste mínimo AA.
- [ ] `README.md`, `CONTRIBUTING.md`, `PRIVACY.md`, `CREDITS.md` y licencias publicadas.

---

## 20. Decisiones pendientes (`[POR CONFIRMAR]`)

| # | Decisión | Opciones | Propuesta por defecto | Antes del hito |
|---|---|---|---|---|
| 1 | Rango de edad | 4–6 / 5–7 / 6–8 | 5–7 | H0 |
| 2 | Duración de la sesión | 5–10 min u otra | 5–8 min por lección; validar | H1 |
| 3 | Variante del español | `es-419`, `es-ES`, local | `es-419` (neutro latinoamericano) | H0 |
| 4 | Revisor pedagógico (docente o logopeda) | Por identificar | Obligatorio para publicar | H0 |
| 5 | Orden de consonantes iniciales | M, P → L, S, T / M, S, L → P, T | Mantener y validar con el revisor | H3 |
| 6 | Distancia entre `D` y `B` (y `P`/`B`) | Módulos consecutivos / separados | Separar si el revisor lo recomienda | H3 |
| 7 | Dividir el Módulo 9 (9A y 9B) en módulos distintos | Sí / No | Mantener 9A y 9B dentro del mismo módulo, revisar post-MVP | Post-MVP |
| 8 | Framework UI | Leptos / Dioxus | Decidir por ADR tras prototipo técnico | H2 |
| 9 | Formato de audio | Ogg/Opus, AAC, MP3 o combinación | Elegir tras pruebas en iOS/iPadOS | H2 |
| 10 | Versión mínima de iOS/iPadOS y navegadores | A definir | Últimas dos versiones mayores | H2 |
| 11 | Licencia del contenido (CC BY / CC BY-SA / CC0) | Ver 14.2 | CC BY 4.0 | H0 |
| 12 | Política sobre ilustraciones generadas con IA | Permitir / prohibir / permitir con revisión | Decidir con el equipo antes de ilustrar | H2 |
| 13 | Aviso parental y normativa de protección de datos de menores | Revisión legal | Revisión antes de la publicación | H5 |
| 14 | Tipografía de lectura (ej. *Andika*) | Varias fuentes libres | *Andika*, validar legibilidad con niños | H1 |
| 15 | Exportar grabaciones de voz del adulto | Incluir / excluir / archivo aparte | Archivo aparte, opcional | Post-MVP |
| 16 | Mascota con voz | Sí / No | Post-MVP según costo de producción | Post-MVP |
| 17 | Tamaño de objetivos táctiles principales | 64 px / 80 px o más | 64 px mínimo; probar mayores | H1 |

---

*Fin del documento v2.1.*
