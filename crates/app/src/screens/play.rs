//! Juego continuo: una ruta de niveles, sin menús intermedios.
//!
//! Cada nivel trabaja una palabra en tres pasos:
//! 1. Escuchar: se pronuncian las sílabas una a una y se resaltan.
//! 2. Armar: el niño arrastra las sílabas a su casilla (o toca ficha y
//!    casilla, para quien no puede arrastrar).
//! 3. Leer: se ve la palabra completa, se puede oír otra vez y se avanza.
//!
//! Cada ficha suena al tocarla y cada acierto suena; los errores no castigan:
//! la ficha vuelve y la app pronuncia la sílaba que sí iba en esa casilla.

use crate::ctx::{AppCtx, Screen};
use lectura_domain::path::{Level, LevelKind};
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::JsCast;

thread_local! {
    /// Rectángulos de las casillas capturados justo al empezar un arrastre.
    static SLOT_RECTS: RefCell<Vec<SlotRect>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Listen,
    Build,
    Read,
}

#[derive(Clone, Debug, PartialEq)]
struct Chip {
    id: usize,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct PlacedChip {
    id: usize,
    text: String,
}

#[derive(Clone, Debug)]
struct DragState {
    text: String,
    start_x: f64,
    start_y: f64,
    x: f64,
    y: f64,
    moved: bool,
}

#[derive(Clone, Copy, Debug)]
struct SlotRect {
    slot: usize,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[component]
pub fn PlayScreen(start: usize) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let path = lectura_domain::learning_path();
    let total = path.len();
    if total == 0 {
        return view! {
            <main class="screen">
                <p>"Todavía no hay niveles para jugar."</p>
                <button class="btn btn-primary" on:click=move |_| ctx.go(Screen::Home)>
                    "Volver"
                </button>
            </main>
        }
        .into_any();
    }

    let first = start.min(total - 1);
    let (index, set_index) = signal(first);
    let (step, set_step) = signal(Step::Listen);
    let (filled, set_filled) = signal(initial_filled(&path[first]));
    let (chips, set_chips) = signal(build_chips(&path[first]));
    let (selected, set_selected) = signal(None::<usize>);
    let (wrong_slot, set_wrong_slot) = signal(None::<usize>);
    let (active, set_active) = signal(None::<usize>);
    let (celebrate, set_celebrate) = signal(false);
    let (finished, set_finished) = signal(false);
    let (drag, set_drag) = signal(None::<DragState>);

    // ------------------------------------------------------------------
    // Audio del paso actual: modelado con resaltado de sílabas.
    // ------------------------------------------------------------------
    Effect::new(move |_| {
        let idx = index.get();
        let current_step = step.get();
        if finished.get_untracked() {
            return;
        }
        let Some(level) = path.get(idx) else {
            return;
        };
        match current_step {
            Step::Listen | Step::Read => {
                let parts = model_parts(level);
                let targets_len = level.targets().len();
                let initial = level.kind == LevelKind::InitialSound;
                let on_part = Rc::new(move |position: usize| {
                    if initial {
                        set_active.set(if position == 1 { Some(0) } else { None });
                    } else if position < targets_len {
                        set_active.set(Some(position));
                    } else {
                        set_active.set(None);
                    }
                });
                crate::audio::engine().speak_parts(parts, 0.78, on_part);
            }
            Step::Build => {
                set_active.set(None);
                let (prompt_id, prompt) = if level.kind == LevelKind::InitialSound {
                    (
                        "build_initial",
                        "Arrastra la vocal con la que empieza la palabra.",
                    )
                } else {
                    (
                        "build_syllables",
                        "Arrastra las sílabas en orden para armar la palabra.",
                    )
                };
                crate::audio::engine().say_prompt(prompt_id, prompt);
            }
        }
    });

    // ------------------------------------------------------------------
    // Piezas y colocación.
    // ------------------------------------------------------------------

    let place = move |chip: Chip, slot: usize| {
        let idx = index.get_untracked();
        let Some(level) = path.get(idx) else {
            return;
        };
        let targets = level.targets();
        let Some(expected) = targets.get(slot).cloned() else {
            return;
        };
        let mut slots = filled.get_untracked();
        if slot >= slots.len() || slots[slot].is_some() {
            return;
        }
        if !same_syllable(&chip.text, &expected) {
            set_wrong_slot.set(Some(slot));
            set_active.set(None);
            crate::audio::engine().chime(false);
            // Pista amable y concreta: aquí va esta sílaba.
            crate::audio::engine().say_syllable(&expected);
            set_timeout(move || set_wrong_slot.set(None), Duration::from_millis(700));
            return;
        }

        // Se muestra la sílaba tal como está escrita en la palabra: si el niño
        // coloca «ma» donde va «má», la casilla mantiene la tilde correcta.
        slots[slot] = Some(PlacedChip {
            id: chip.id,
            text: expected.clone(),
        });
        let complete = slots.iter().all(|entry| entry.is_some());
        set_filled.set(slots);
        set_selected.set(None);
        set_wrong_slot.set(None);
        set_active.set(None);
        crate::audio::engine().chime(true);
        crate::audio::engine().say_syllable(&expected);

        if complete {
            ctx.complete_level(level);
            set_celebrate.set(true);
            crate::audio::engine().say_slow(&level.word.text);
            set_timeout(
                move || {
                    set_celebrate.set(false);
                    set_step.set(Step::Read);
                },
                Duration::from_millis(1500),
            );
        }
    };

    // Tocar una ficha sin arrastrarla: la pronuncia y, si es la sílaba que
    // toca ahora, la coloca. Así el juego también funciona a dos toques.
    let tap_place = move |chip: Chip| {
        set_selected.set(Some(chip.id));
        let idx = index.get_untracked();
        let Some(level) = path.get(idx) else {
            return;
        };
        let targets = level.targets();
        let slots = filled.get_untracked();
        if let Some((slot, _)) = slots.iter().enumerate().find(|(_, value)| value.is_none())
            && targets
                .get(slot)
                .map(|expected| same_syllable(expected, &chip.text))
                .unwrap_or(false)
        {
            place(chip, slot);
        }
    };

    let slot_click = move |slot: usize| {
        let slots = filled.get_untracked();
        if let Some(Some(placed)) = slots.get(slot).cloned() {
            // Tocar una ficha ya colocada la devuelve al tablero.
            set_filled.update(|slots| {
                if let Some(entry) = slots.get_mut(slot) {
                    *entry = None;
                }
            });
            set_selected.set(None);
            set_active.set(None);
            crate::audio::engine().say_syllable(&placed.text);
            return;
        }
        if let Some(chip_id) = selected.get_untracked()
            && let Some(chip) = chips
                .get_untracked()
                .iter()
                .find(|chip| chip.id == chip_id)
                .cloned()
        {
            place(chip, slot);
        }
    };

    let advance = move || {
        let next = index.get_untracked() + 1;
        if next >= total {
            set_finished.set(true);
            crate::audio::engine().chime(true);
            crate::audio::engine().say_prompt("finished", "¡Terminaste el camino! ¡Muy bien!");
            return;
        }
        let next_level = &path[next];
        set_filled.set(initial_filled(next_level));
        set_chips.set(build_chips(next_level));
        set_selected.set(None);
        set_wrong_slot.set(None);
        set_active.set(None);
        set_celebrate.set(false);
        set_drag.set(None);
        set_index.set(next);
        set_step.set(Step::Listen);
    };

    let replay = {
        move |_| {
            set_filled.set(initial_filled(&path[0]));
            set_chips.set(build_chips(&path[0]));
            set_selected.set(None);
            set_wrong_slot.set(None);
            set_active.set(None);
            set_celebrate.set(false);
            set_drag.set(None);
            set_finished.set(false);
            set_index.set(0);
            set_step.set(Step::Listen);
        }
    };

    let go_home = {
        move |_| {
            crate::audio::engine().stop();
            ctx.go(Screen::Home);
        }
    };

    view! {
        <main class="screen play-screen" data-testid="play-screen">
            {move || {
                if finished.get() {
                    let stickers = ctx
                        .active_profile()
                        .map(|profile| profile.stickers.len())
                        .unwrap_or(0);
                    return view! {
                        <section class="play-done">
                            <div class="celebration" aria-hidden="true">"🌟"</div>
                            <h1>"¡Terminaste el camino!"</h1>
                            <p class="lede">
                                {format!(
                                    "Ya leíste {} palabras y juntaste {} pegatinas.",
                                    total, stickers,
                                )}
                            </p>
                            <div class="button-row">
                                <button class="btn btn-primary btn-huge" on:click=replay>
                                    "Repasar otra vez"
                                </button>
                                <button class="btn btn-ghost" on:click=go_home>
                                    "Volver al inicio"
                                </button>
                            </div>
                        </section>
                    }
                    .into_any();
                }

                let idx = index.get();
                let level = &path[idx];
                let percent = ((idx + 1) * 100) / total;
                let step_number = match step.get() {
                    Step::Listen => 1,
                    Step::Build => 2,
                    Step::Read => 3,
                };

                view! {
                    <header class="play-head">
                        <button
                            class="icon-btn"
                            aria-label="Salir al inicio"
                            on:click=go_home
                        >
                            "←"
                        </button>
                        <div class="play-progress">
                            <div class="progress-track" aria-hidden="true">
                                <div class="progress-fill" style=format!("width: {percent}%")></div>
                            </div>
                            <span class="progress-label">
                                {format!("Nivel {} de {} · paso {}", idx + 1, total, step_number)}
                            </span>
                        </div>
                        <button
                            class="icon-btn"
                            aria-label="Escuchar otra vez"
                            on:click=move |_| {
                                let idx = index.get_untracked();
                                if let Some(level) = path.get(idx) {
                                    let parts = model_parts(level);
                                    let targets_len = level.targets().len();
                                    let initial = level.kind == LevelKind::InitialSound;
                                    let on_part = Rc::new(move |position: usize| {
                                        if initial {
                                            set_active.set(if position == 1 { Some(0) } else { None });
                                        } else if position < targets_len {
                                            set_active.set(Some(position));
                                        } else {
                                            set_active.set(None);
                                        }
                                    });
                                    crate::audio::engine().speak_parts(parts, 0.78, on_part);
                                }
                            }
                        >
                            "🔊"
                        </button>
                    </header>

                    {match step.get() {
                        Step::Listen => listen_step(level, active, set_active, set_step).into_any(),
                        Step::Build => build_step(
                            level,
                            filled,
                            chips,
                            selected,
                            wrong_slot,
                            celebrate,
                            place,
                            tap_place,
                            slot_click,
                            drag,
                            set_drag,
                            set_selected,
                        ),
                        Step::Read => read_step(level, active, set_active, advance).into_any(),
                    }}

                    <footer class="play-foot">
                        <p class="fine-print">
                            "Toca las fichas para oírlas. Sin prisa: puedes repetir todas las veces."
                        </p>
                    </footer>
                }
                .into_any()
            }}

            // Ficha flotante mientras se arrastra.
            {move || {
                drag.get()
                    .map(|drag| {
                        view! {
                            <div
                                class="drag-ghost"
                                style=format!("left: {}px; top: {}px;", drag.x, drag.y)
                                aria-hidden="true"
                            >
                                {drag.text}
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </main>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Paso 1: escuchar
// ---------------------------------------------------------------------------

fn listen_step(
    level: &Level,
    active: ReadSignal<Option<usize>>,
    set_active: WriteSignal<Option<usize>>,
    set_step: WriteSignal<Step>,
) -> AnyView {
    let image = level.word.image.clone();
    let alt = level.word.image_alt.clone();
    let text = level.word.text.clone();
    let sound = level
        .word
        .initial_sound
        .clone()
        .unwrap_or_default()
        .to_uppercase();
    let initial = level.kind == LevelKind::InitialSound;
    let sound_to_say = sound.to_lowercase();

    view! {
        <section class="step play-step listen-step" aria-label="Paso 1: escuchar">
            <p class="step-kicker">"1 · Escucha"</p>
            <div class="listen-board">
                <img class="word-image" src=image alt=alt />
                <div class="listen-word">
                    <p class="word-display" aria-label="Palabra">{text}</p>
                    {if initial {
                        view! {
                            <button
                                type="button"
                                class="sound-badge"
                                class:active=move || active.get() == Some(0)
                                aria-label=format!("Escuchar el sonido {}", sound)
                                on:click=move |_| {
                                    set_active.set(Some(0));
                                    crate::audio::engine().say_syllable(&sound_to_say);
                                    let clear = set_active;
                                    set_timeout(move || clear.set(None), Duration::from_millis(900));
                                }
                            >
                                {sound.clone()}
                            </button>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="syllable-row" aria-label="Sílabas">
                                {level
                                    .word
                                    .syllables
                                    .iter()
                                    .enumerate()
                                    .map(|(position, syllable)| {
                                        let spoken = syllable.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class="syllable-tile tap-tile"
                                                class:active=move || active.get() == Some(position)
                                                aria-label=format!("Escuchar {}", syllable)
                                                on:click=move |_| {
                                                    set_active.set(Some(position));
                                                    crate::audio::engine().say_syllable(&spoken);
                                                    let clear = set_active;
                                                    set_timeout(
                                                        move || clear.set(None),
                                                        Duration::from_millis(900),
                                                    );
                                                }
                                            >
                                                {syllable.clone()}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                        .into_any()
                    }}
                </div>
            </div>
            <div class="step-actions">
                <button
                    class="btn btn-primary btn-wide"
                    data-testid="listen-next"
                    on:click=move |_| set_step.set(Step::Build)
                >
                    "Vamos a armarla ▶"
                </button>
            </div>
        </section>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Paso 2: armar arrastrando
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn build_step(
    level: &Level,
    filled: ReadSignal<Vec<Option<PlacedChip>>>,
    chips: ReadSignal<Vec<Chip>>,
    selected: ReadSignal<Option<usize>>,
    wrong_slot: ReadSignal<Option<usize>>,
    celebrate: ReadSignal<bool>,
    place: impl Fn(Chip, usize) + Copy + 'static,
    tap_place: impl Fn(Chip) + Copy + 'static,
    slot_click: impl Fn(usize) + Copy + 'static,
    drag: ReadSignal<Option<DragState>>,
    set_drag: WriteSignal<Option<DragState>>,
    set_selected: WriteSignal<Option<usize>>,
) -> AnyView {
    let image = level.word.image.clone();
    let alt = level.word.image_alt.clone();
    let targets = level.targets();
    let initial = level.kind == LevelKind::InitialSound;

    let slots_view = (0..targets.len())
        .map(|slot| {
            view! {
                <button
                    type="button"
                    class="drop-slot"
                    data-slot=slot.to_string()
                    class:filled=move || {
                        filled.get().get(slot).map(|entry| entry.is_some()).unwrap_or(false)
                    }
                    class:wrong=move || wrong_slot.get() == Some(slot)
                    aria-label=format!("Casilla {}", slot + 1)
                    on:click=move |_| slot_click(slot)
                >
                    {move || {
                        match filled.get().get(slot).cloned().flatten() {
                            Some(placed) => view! {
                                <span class="placed-text">{placed.text}</span>
                            }
                            .into_any(),
                            None => view! {
                                <span class="slot-hint" aria-hidden="true">{slot + 1}</span>
                            }
                            .into_any(),
                        }
                    }}
                </button>
            }
        })
        .collect_view();

    let chips_view = chips
        .get()
        .into_iter()
        .map(|chip| {
            let chip_theme = if is_vowel_text(&chip.text) {
                " chip-vowel"
            } else {
                ""
            };
            let class_name = format!("chip drag-chip{chip_theme}");

            let on_down = {
                let chip = chip.clone();
                move |ev: web_sys::PointerEvent| {
                    ev.prevent_default();
                    crate::audio::engine().say_syllable(&chip.text);
                    set_selected.set(Some(chip.id));
                    snapshot_slots();
                    if let Some(element) = ev
                        .current_target()
                        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    {
                        let _ = element.set_pointer_capture(ev.pointer_id());
                    }
                    let x = ev.client_x() as f64;
                    let y = ev.client_y() as f64;
                    set_drag.set(Some(DragState {
                        text: chip.text.clone(),
                        start_x: x,
                        start_y: y,
                        x,
                        y,
                        moved: false,
                    }));
                }
            };

            let on_move = move |ev: web_sys::PointerEvent| {
                let Some(mut state) = drag.get_untracked() else {
                    return;
                };
                let x = ev.client_x() as f64;
                let y = ev.client_y() as f64;
                if (x - state.start_x).abs() > 5.0 || (y - state.start_y).abs() > 5.0 {
                    state.moved = true;
                }
                state.x = x;
                state.y = y;
                set_drag.set(Some(state));
                ev.prevent_default();
            };

            let on_up = {
                let chip = chip.clone();
                move |ev: web_sys::PointerEvent| {
                    let Some(state) = drag.get_untracked() else {
                        return;
                    };
                    set_drag.set(None);
                    if let Some(element) = ev
                        .current_target()
                        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    {
                        let _ = element.release_pointer_capture(ev.pointer_id());
                    }
                    if !state.moved {
                        tap_place(chip.clone());
                        return;
                    }
                    if let Some(slot) = slot_under(state.x, state.y) {
                        place(chip.clone(), slot);
                    }
                }
            };

            let on_cancel = move |_| set_drag.set(None);
            let on_key = {
                let chip = chip.clone();
                move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Enter" || ev.key() == " " {
                        ev.prevent_default();
                        crate::audio::engine().say_syllable(&chip.text);
                        tap_place(chip.clone());
                    }
                }
            };

            view! {
                <button
                    type="button"
                    class=class_name
                    class:selected=move || selected.get() == Some(chip.id)
                    class:used=move || {
                        filled
                            .get()
                            .iter()
                            .flatten()
                            .any(|placed| placed.id == chip.id)
                    }
                    aria-label=format!("Sílaba {}", chip.text)
                    on:pointerdown=on_down
                    on:pointermove=on_move
                    on:pointerup=on_up
                    on:pointercancel=on_cancel
                    on:keydown=on_key
                >
                    {chip.text.clone()}
                </button>
            }
        })
        .collect_view();

    let instruction = if initial {
        "Arrastra la vocal que empieza la palabra"
    } else {
        "Arrastra las sílabas en orden"
    };
    let listen_label = if initial {
        "🔊 Escuchar la palabra"
    } else {
        "🔊 Escuchar por sílabas"
    };
    let listen_level = level.clone();
    let replay_model = move |_| {
        let parts = model_parts(&listen_level);
        let on_part = Rc::new(|_position: usize| {});
        crate::audio::engine().speak_parts(parts, 0.72, on_part);
    };

    view! {
        <section class="step play-step build-step" aria-label="Paso 2: armar">
            <p class="step-kicker">"2 · Arrastra"</p>
            <h2 class="build-title">{instruction}</h2>
            <div class="build-board">
                <div class="build-image">
                    <img class="word-image medium" src=image alt=alt />
                </div>
                <button class="btn btn-ghost small" on:click=replay_model>
                    {listen_label}
                </button>
                <div class="slots" role="group" aria-label="Casillas de la palabra">
                    {slots_view}
                </div>
            </div>
            <div class="tray" role="group" aria-label="Sílabas disponibles">
                {chips_view}
            </div>
            <p class="feedback neutral" aria-live="polite">
                {move || {
                    if celebrate.get() {
                        "🌟 ¡Muy bien! Esa es la palabra."
                    } else if selected.get().is_some() {
                        "Ahora toca la casilla donde va."
                    } else {
                        "Arrastra una ficha a su casilla o tócala y luego toca la casilla."
                    }
                }}
            </p>
        </section>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Paso 3: leer
// ---------------------------------------------------------------------------

fn read_step(
    level: &Level,
    active: ReadSignal<Option<usize>>,
    set_active: WriteSignal<Option<usize>>,
    advance: impl Fn() + Copy + 'static,
) -> AnyView {
    let image = level.word.image.clone();
    let alt = level.word.image_alt.clone();
    let text = level.word.text.clone();
    let syllables = level.word.syllables.clone();
    let initial = level.kind == LevelKind::InitialSound;
    let sound = level
        .word
        .initial_sound
        .clone()
        .unwrap_or_default()
        .to_uppercase();
    let replay = {
        let level = level.clone();
        move |_| {
            let parts = model_parts(&level);
            let targets_len = level.targets().len();
            let initial = level.kind == LevelKind::InitialSound;
            let on_part = Rc::new(move |position: usize| {
                if initial {
                    set_active.set(if position == 1 { Some(0) } else { None });
                } else if position < targets_len {
                    set_active.set(Some(position));
                } else {
                    set_active.set(None);
                }
            });
            crate::audio::engine().speak_parts(parts, 0.78, on_part);
        }
    };

    view! {
        <section class="step play-step read-step" aria-label="Paso 3: leer">
            <p class="step-kicker">"3 · Lee"</p>
            <div class="read-card">
                <img class="word-image small" src=image alt=alt />
                <p class="word-display big" aria-label="Palabra">{text}</p>
                {if initial {
                    view! {
                        <p class="read-hint">"Empieza con " {sound}</p>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="syllable-row" aria-label="Sílabas de la palabra">
                            {syllables
                                .iter()
                                .enumerate()
                                .map(|(position, syllable)| {
                                    let spoken = syllable.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="syllable-tile tap-tile"
                                            class:active=move || active.get() == Some(position)
                                            aria-label=format!("Escuchar {}", syllable)
                                            on:click=move |_| {
                                                set_active.set(Some(position));
                                                crate::audio::engine().say_syllable(&spoken);
                                                let clear = set_active;
                                                set_timeout(
                                                    move || clear.set(None),
                                                    Duration::from_millis(900),
                                                );
                                            }
                                        >
                                            {syllable.clone()}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                    .into_any()
                }}
            </div>
            <div class="step-actions">
                <button
                    class="btn btn-ghost"
                    on:click=replay
                >
                    "🔊 Oír otra vez"
                </button>
                <button
                    class="btn btn-primary btn-wide"
                    data-testid="read-next"
                    on:click=move |_| advance()
                >
                    "Siguiente ▶"
                </button>
            </div>
            <p class="feedback" aria-live="polite">
                {format!("¡Muy bien! Leíste «{}».", level.word.text)}
            </p>
        </section>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

fn initial_filled(level: &Level) -> Vec<Option<PlacedChip>> {
    vec![None; level.targets().len()]
}

fn build_chips(level: &Level) -> Vec<Chip> {
    let mut texts: Vec<String> = Vec::new();
    let mut push = |text: &str| {
        let text = text.trim();
        if !text.is_empty()
            && !texts
                .iter()
                .any(|existing| existing.to_lowercase() == text.to_lowercase())
        {
            texts.push(text.to_string());
        }
    };

    match level.kind {
        LevelKind::InitialSound => {
            for vowel in ["A", "E", "I", "O", "U"] {
                push(vowel);
            }
        }
        LevelKind::BuildWord => {
            for syllable in &level.word.syllables {
                push(syllable);
            }
            for syllable in &level.word.syllable_distractors {
                push(syllable);
            }
        }
    }

    if texts.len() > 1 {
        let shift = (level.number * 3 + level.word.text.chars().count()) % texts.len();
        texts.rotate_left(shift);
    }

    texts
        .into_iter()
        .enumerate()
        .map(|(id, text)| Chip { id, text })
        .collect()
}

fn model_parts(level: &Level) -> Vec<String> {
    match level.kind {
        LevelKind::InitialSound => {
            let mut parts = vec![level.word.text.clone()];
            if let Some(sound) = level.word.initial_sound.clone() {
                parts.push(sound);
            }
            parts
        }
        LevelKind::BuildWord => {
            let mut parts = level.word.syllables.clone();
            parts.push(level.word.text.clone());
            parts
        }
    }
}

fn same_syllable(a: &str, b: &str) -> bool {
    lectura_domain::text::normalize(a.trim()) == lectura_domain::text::normalize(b.trim())
}

fn is_vowel_text(text: &str) -> bool {
    matches!(
        text.to_lowercase().as_str(),
        "a" | "e" | "i" | "o" | "u" | "á" | "é" | "í" | "ó" | "ú" | "ü"
    )
}

fn snapshot_slots() {
    let rects = collect_slot_rects();
    SLOT_RECTS.with(|cell| {
        let mut stored = cell.borrow_mut();
        stored.clear();
        stored.extend(rects);
    });
}

fn slot_under(x: f64, y: f64) -> Option<usize> {
    SLOT_RECTS.with(|cell| {
        cell.borrow()
            .iter()
            .find(|rect| x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom)
            .map(|rect| rect.slot)
    })
}

fn collect_slot_rects() -> Vec<SlotRect> {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return Vec::new();
    };
    let Ok(elements) = document.query_selector_all("[data-slot]") else {
        return Vec::new();
    };
    let mut rects = Vec::new();
    for position in 0..elements.length() {
        let Some(node) = elements.get(position) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<web_sys::Element>() else {
            continue;
        };
        let slot = element
            .get_attribute("data-slot")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(position as usize);
        let rect = element.get_bounding_client_rect();
        rects.push(SlotRect {
            slot,
            left: rect.left(),
            top: rect.top(),
            right: rect.right(),
            bottom: rect.bottom(),
        });
    }
    rects
}
