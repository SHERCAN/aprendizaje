use crate::ctx::{AppCtx, Screen};
use crate::quiz_items::{image_options, vowel_image_options};
use gloo_timers::future::TimeoutFuture;
use lectura_domain::models::Word;
use lectura_domain::text::normalize;
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen_futures::spawn_local;

const VOWELS: [&str; 5] = ["a", "e", "i", "o", "u"];

#[component]
pub fn LessonScreen(module_id: String) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let Some(module) = lectura_domain::module_by_id(&module_id) else {
        return view! {
            <main class="screen">
                <p>"No encontramos este módulo."</p>
                <button class="btn btn-primary" on:click=move |_| ctx.go(Screen::Home)>
                    "Volver"
                </button>
            </main>
        }
        .into_any();
    };

    let words: &'static [Word] = &module.module.words;
    if words.is_empty() {
        return view! {
            <main class="screen">
                <p>"Este módulo todavía no tiene palabras."</p>
                <button class="btn btn-primary" on:click=move |_| ctx.go(Screen::Home)>
                    "Volver"
                </button>
            </main>
        }
        .into_any();
    }

    let total = words.len();
    let (index, set_index) = signal(0usize);
    let (step, set_step) = signal(1u8);
    let (active, set_active) = signal(None::<usize>);
    let (fills, set_fills) = signal(Vec::<String>::new());
    let (wrong, set_wrong) = signal(None::<String>);
    let (hint, set_hint) = signal(false);
    let (done, set_done) = signal(false);

    let current = move || {
        words
            .get(index.get())
            .cloned()
            .unwrap_or_else(|| words[0].clone())
    };

    let advance = move || {
        set_active.set(None);
        set_fills.set(Vec::new());
        set_wrong.set(None);
        set_hint.set(false);
        let next = index.get_untracked() + 1;
        if next >= total {
            set_done.set(true);
            crate::audio::engine().chime(true);
        } else {
            set_index.set(next);
            set_step.set(1);
        }
    };

    let exit = { move |_| ctx.go(Screen::Home) };

    let speak_word = move |_| {
        let word = current();
        let syllables = word.syllables.clone();
        let audio_file = word.audio.as_ref().map(|a| a.file.clone());
        let text = word.text.clone();
        let audio = crate::audio::engine();
        set_active.set(None);
        spawn_local(async move {
            for (position, syllable) in syllables.iter().enumerate() {
                set_active.set(Some(position));
                audio.say_slow(syllable);
                TimeoutFuture::new(760).await;
            }
            set_active.set(None);
            audio.play_clip(audio_file.as_deref(), &text);
        });
    };

    let choose_chip = move |syllable: String| {
        let word = current();
        let filled = fills.get_untracked();
        if filled.len() >= word.syllables.len() {
            return;
        }
        let expected = &word.syllables[filled.len()];
        if normalize(&syllable) == normalize(expected) {
            crate::audio::engine().say(&syllable);
            let mut next = filled;
            next.push(syllable);
            set_fills.set(next.clone());
            if next.len() == word.syllables.len() {
                crate::audio::engine().chime(true);
                crate::audio::engine()
                    .play_clip(word.audio.as_ref().map(|a| a.file.as_str()), &word.text);
                set_timeout(move || set_step.set(3), Duration::from_millis(950));
            }
        } else {
            set_wrong.set(Some(syllable));
            crate::audio::engine().chime(false);
            set_timeout(move || set_wrong.set(None), Duration::from_millis(520));
        }
    };

    let choose_vowel = move |vowel: String| {
        let word = current();
        let expected = word.initial_sound.clone().unwrap_or_default();
        if normalize(&vowel) == normalize(&expected) {
            crate::audio::engine().chime(true);
            crate::audio::engine()
                .play_clip(word.audio.as_ref().map(|a| a.file.as_str()), &word.text);
            set_timeout(move || set_step.set(3), Duration::from_millis(950));
        } else {
            set_wrong.set(Some(vowel));
            crate::audio::engine().chime(false);
            set_timeout(move || set_wrong.set(None), Duration::from_millis(520));
        }
    };

    let pick_image = {
        let module_key = module_id.clone();
        move |id: String| {
            let word = current();
            if id == word.id {
                crate::audio::engine().chime(true);
                crate::audio::engine()
                    .play_clip(word.audio.as_ref().map(|a| a.file.as_str()), &word.text);
                ctx.mark_word_learned(&module_key, &word, true);
                set_timeout(advance, Duration::from_millis(1000));
            } else {
                set_wrong.set(Some(id));
                crate::audio::engine().chime(false);
                set_timeout(move || set_wrong.set(None), Duration::from_millis(520));
            }
        }
    };

    let reset_slots = move |from: usize| {
        set_fills.update(|fills| fills.truncate(from));
    };

    let restart = {
        let module_key = module_id.clone();
        move |_| {
            set_index.set(0);
            set_step.set(1);
            set_fills.set(Vec::new());
            set_wrong.set(None);
            set_done.set(false);
            set_hint.set(false);
            ctx.begin_lesson(&module_key);
        }
    };

    let go_quiz = {
        let module_key = module_id.clone();
        move |_| ctx.go(Screen::Quiz(module_key.clone()))
    };

    view! {
        <main class="screen lesson-screen" data-testid="lesson-screen">
            {move || {
                if done.get() {
                    return view! {
                        <div class="lesson-done">
                            <div class="celebration" aria-hidden="true">"🎉"</div>
                            <h1>"¡Lección terminada!"</h1>
                            <p class="lede">
                                {format!("Practicaste {} palabras de este módulo.", total)}
                            </p>
                            <div class="button-row">
                                <button
                                    class="btn btn-primary"
                                    data-testid="go-quiz-button"
                                    on:click=go_quiz.clone()
                                >
                                    "Ir a la prueba"
                                </button>
                                <button class="btn btn-ghost" on:click=restart.clone()>
                                    "Repetir lección"
                                </button>
                                <button class="btn btn-ghost" on:click=exit>
                                    "Volver al inicio"
                                </button>
                            </div>
                        </div>
                    }
                    .into_any();
                }

                let word = current();
                let step_number = step.get();
                let percent = ((index.get() + 1) * 100) / total;

                view! {
                    <header class="lesson-head">
                        <button class="icon-btn" aria-label="Salir de la lección" on:click=exit>
                            "←"
                        </button>
                        <div class="lesson-progress">
                            <div class="progress-track" aria-hidden="true">
                                <div class="progress-fill" style=format!("width: {percent}%")></div>
                            </div>
                            <span class="progress-label">
                                {format!("Palabra {} de {}", index.get() + 1, total)}
                            </span>
                        </div>
                        <button
                            class="icon-btn"
                            aria-label="Escuchar la palabra"
                            on:click=speak_word
                        >
                            "🔊"
                        </button>
                    </header>

                    <section class="lesson-body">
                        {match step_number {
                            1 => step_one(&word, active, speak_word, set_step, set_fills),
                            2 if word.decodable => step_two(
                                &word,
                                fills,
                                wrong,
                                choose_chip,
                                reset_slots,
                            ),
                            2 => step_two_vowels(&word, wrong, choose_vowel),
                            _ => step_three(
                                &word,
                                words,
                                index.get(),
                                hint,
                                set_hint,
                                wrong,
                                pick_image.clone(),
                                set_step,
                            ),
                        }}
                    </section>

                    <footer class="lesson-foot">
                        <p class="fine-print">"Sin prisa. Puedes escuchar todas las veces que quieras."</p>
                    </footer>
                }
                .into_any()
            }}
        </main>
    }
    .into_any()
}

fn step_one(
    word: &Word,
    active: ReadSignal<Option<usize>>,
    speak: impl Fn(web_sys::MouseEvent) + Clone + 'static,
    set_step: WriteSignal<u8>,
    set_fills: WriteSignal<Vec<String>>,
) -> AnyView {
    let syllables = word.syllables.clone();
    let decodable = word.decodable;
    let word_text = word.text.clone();
    let image = word.image.clone();
    let alt = word.image_alt.clone();
    let go_next = move |_| {
        set_fills.set(Vec::new());
        set_step.set(2);
    };

    view! {
        <div class="step step-model">
            <p class="step-kicker">"Paso 1 · Escucha y observa"</p>
            <img class="word-image" src=image alt=alt />
            {if decodable {
                view! {
                    <div class="syllable-row" aria-label="Sílabas de la palabra">
                        {syllables
                            .iter()
                            .enumerate()
                            .map(|(position, syllable)| {
                                let syllable = syllable.clone();
                                view! {
                                    <span
                                        class="syllable-tile"
                                        class:active=move || active.get() == Some(position)
                                    >
                                        {syllable}
                                    </span>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <p class="word-display small" aria-label="Palabra">
                        {word_text}
                    </p>
                }
                .into_any()
            }}
            <div class="button-row">
                <button class="btn btn-primary" on:click=speak>"Escuchar"</button>
                <button class="btn btn-ghost" on:click=go_next>"Siguiente"</button>
            </div>
        </div>
    }
    .into_any()
}

fn step_two(
    word: &Word,
    fills: ReadSignal<Vec<String>>,
    wrong: ReadSignal<Option<String>>,
    choose: impl Fn(String) + Clone + 'static,
    reset: impl Fn(usize) + Clone + 'static,
) -> AnyView {
    let image = word.image.clone();
    let alt = word.image_alt.clone();
    let chips = chip_options(word);
    let slot_count = word.syllables.len();

    view! {
        <div class="step step-assembly">
            <p class="step-kicker">"Paso 2 · Conecta y arma"</p>
            <img class="word-image medium" src=image alt=alt />
            <div class="slots" aria-label="Espacios para las sílabas">
                {(0..slot_count)
                    .map(|position| {
                        let reset = reset.clone();
                        view! {
                            <button
                                class="slot"
                                class:filled=move || fills.get().get(position).is_some()
                                aria-label=format!("Sílaba {}", position + 1)
                                on:click=move |_| reset(position)
                            >
                                {move || {
                                    fills
                                        .get()
                                        .get(position)
                                        .cloned()
                                        .unwrap_or_else(|| "＿".to_string())
                                }}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="chips">
                {chips
                    .into_iter()
                    .map(|chip| {
                        let chip_for_click = chip.clone();
                        let chip_for_class = chip.clone();
                        let choose = choose.clone();
                        view! {
                            <button
                                class="chip"
                                class:wrong=move || wrong.get().as_deref() == Some(chip_for_class.as_str())
                                on:click=move |_| choose(chip_for_click.clone())
                            >
                                {chip}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
    .into_any()
}

fn step_two_vowels(
    word: &Word,
    wrong: ReadSignal<Option<String>>,
    choose: impl Fn(String) + Clone + 'static,
) -> AnyView {
    let image = word.image.clone();
    let alt = word.image_alt.clone();

    view! {
        <div class="step step-vowels">
            <p class="step-kicker">"Paso 2 · Escucha el sonido inicial"</p>
            <img class="word-image medium" src=image alt=alt />
            <p class="prompt">"¿Con qué vocal empieza?"</p>
            <div class="chips vowel-chips">
                {VOWELS
                    .iter()
                    .map(|vowel| {
                        let vowel = vowel.to_string();
                        let for_click = vowel.clone();
                        let for_class = vowel.clone();
                        let choose = choose.clone();
                        view! {
                            <button
                                class="chip chip-vowel"
                                class:wrong=move || wrong.get().as_deref() == Some(for_class.as_str())
                                on:click=move |_| choose(for_click.clone())
                            >
                                {vowel.to_uppercase()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
    .into_any()
}

#[allow(clippy::too_many_arguments)]
fn step_three(
    word: &Word,
    all_words: &'static [Word],
    salt: usize,
    hint: ReadSignal<bool>,
    set_hint: WriteSignal<bool>,
    wrong: ReadSignal<Option<String>>,
    pick: impl Fn(String) + Clone + 'static,
    set_step: WriteSignal<u8>,
) -> AnyView {
    let options = if word.decodable {
        image_options(word, all_words, salt)
    } else {
        vowel_image_options(word, all_words, salt)
    };
    let text = word.text.clone();
    let syllables = word.syllables.clone();
    let vowel = word
        .initial_sound
        .clone()
        .unwrap_or_default()
        .to_uppercase();
    let decodable = word.decodable;

    view! {
        <div class="step step-read">
            <p class="step-kicker">"Paso 3 · Lee y asocia"</p>
            {if decodable {
                view! {
                    <p class="prompt">"Lee la palabra y toca su imagen"</p>
                    <p class="word-display" aria-label="Palabra para leer">{text}</p>
                    <button
                        class="btn btn-ghost small"
                        on:click=move |_| set_hint.update(|value| *value = !*value)
                    >
                        "Pista de sílabas"
                    </button>
                    <Show when=move || hint.get() fallback=|| ()>
                        <div class="syllable-row small">
                            {syllables
                                .iter()
                                .map(|syllable| {
                                    view! { <span class="syllable-tile small">{syllable.clone()}</span> }
                                })
                                .collect_view()}
                        </div>
                    </Show>
                }
                .into_any()
            } else {
                view! {
                    <p class="prompt">"Toca la imagen que empieza con esta vocal"</p>
                    <p class="vowel-display" aria-label="Vocal">{vowel}</p>
                }
                .into_any()
            }}

            <div class="image-options">
                {options
                    .into_iter()
                    .map(|option| {
                        let id_for_click = option.id.clone();
                        let id_for_class = option.id.clone();
                        let pick = pick.clone();
                        let image = option.image.clone();
                        let alt = option.image_alt.clone();
                        view! {
                            <button
                                class="image-option"
                                class:wrong=move || wrong.get().as_deref() == Some(id_for_class.as_str())
                                on:click=move |_| pick(id_for_click.clone())
                            >
                                <img src=image alt=alt />
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <button class="btn btn-ghost small" on:click=move |_| set_step.set(2)>
                "Volver a armar"
            </button>
        </div>
    }
    .into_any()
}

fn chip_options(word: &Word) -> Vec<String> {
    let mut options: Vec<String> = Vec::new();
    for syllable in word
        .syllables
        .iter()
        .chain(word.syllable_distractors.iter())
    {
        if !options
            .iter()
            .any(|existing| normalize(existing) == normalize(syllable))
        {
            options.push(syllable.clone());
        }
    }
    if options.len() > 1 {
        let shift = word.text.chars().count() % options.len();
        options.rotate_left(shift);
    }
    options
}
