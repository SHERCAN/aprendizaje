use crate::ctx::{AppCtx, Screen};
use crate::quiz_items::{QuizItem, build_quiz};
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

#[component]
pub fn QuizScreen(module_id: String) -> impl IntoView {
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

    let attempt = ctx.active_profile().map(|p| p.lesson_counter).unwrap_or(0);
    let quiz = build_quiz(module, attempt);
    if quiz.is_empty() {
        return view! {
            <main class="screen">
                <p>"Esta prueba todavía no tiene retos."</p>
                <button class="btn btn-primary" on:click=move |_| ctx.go(Screen::Home)>
                    "Volver"
                </button>
            </main>
        }
        .into_any();
    }

    let total = quiz.len() as u8;
    let (items, set_items) = signal(quiz);
    let (round, set_round) = signal(0u32);
    let (position, set_position) = signal(0usize);
    let (score, set_score) = signal(0u8);
    let (answered, set_answered) = signal(false);
    let (first_try, set_first_try) = signal(true);
    let (picked, set_picked) = signal(None::<String>);
    let (finished, set_finished) = signal(false);

    let current_item = move || items.with(|list| list.get(position.get()).cloned());

    let answer: Arc<dyn Fn(String) + Send + Sync> = {
        let module_key = module_id.clone();
        Arc::new(move |choice: String| {
            if answered.get_untracked() {
                return;
            }
            let Some(item) = current_item() else {
                return;
            };
            let correct = item.is_correct(&choice);
            if correct {
                set_answered.set(true);
                set_picked.set(Some(choice));
                crate::audio::engine().chime(true);

                let was_first_try = first_try.get_untracked();
                let syllables = item.practice_syllables();
                if was_first_try {
                    set_score.update(|value| *value = value.saturating_add(1));
                    ctx.record_syllables(&syllables, true);
                } else {
                    ctx.record_syllables(&syllables, false);
                }

                let ctx_next = ctx;
                let module_next = module_key.clone();
                set_timeout(
                    move || {
                        let next = position.get_untracked() + 1;
                        if next >= usize::from(total) {
                            let final_score = score.get_untracked();
                            ctx_next.finish_quiz(&module_next, final_score, total);
                            set_finished.set(true);
                        } else {
                            set_position.set(next);
                            set_answered.set(false);
                            set_first_try.set(true);
                            set_picked.set(None);
                        }
                    },
                    Duration::from_millis(950),
                );
            } else {
                set_first_try.set(false);
                set_picked.set(Some(choice));
                crate::audio::engine().chime(false);
                set_timeout(move || set_picked.set(None), Duration::from_millis(520));
            }
        })
    };

    let go_home = { move |_| ctx.go(Screen::Home) };

    let retry = {
        let module_key = module_id.clone();
        move |_| {
            let next_round = round.get_untracked() + 1;
            set_round.set(next_round);
            let attempt = ctx.active_profile().map(|p| p.lesson_counter).unwrap_or(0) + next_round;
            if let Some(module) = lectura_domain::module_by_id(&module_key) {
                set_items.set(build_quiz(module, attempt));
            }
            set_position.set(0);
            set_score.set(0);
            set_answered.set(false);
            set_first_try.set(true);
            set_picked.set(None);
            set_finished.set(false);
            ctx.begin_lesson(&module_key);
        }
    };

    view! {
        <main class="screen quiz-screen" data-testid="quiz-screen">
            {move || {
                if finished.get() {
                    let score_now = score.get();
                    let passed = score_now * 5 >= total * 4;
                    return view! {
                        <div class="quiz-result">
                            <div class="celebration" aria-hidden="true">"🎉"</div>
                            <h1>
                                {if passed {
                                    "¡Módulo dominado!"
                                } else {
                                    "¡Buen esfuerzo!"
                                }}
                            </h1>
                            <p class="score-line">
                                {format!("Acertaste {} de {} retos.", score_now, total)}
                            </p>
                            <div class="stars" aria-label=format!("{} de {} estrellas", score_now, total)>
                                {(0..total)
                                    .map(|index| {
                                        view! {
                                            <span class="star" aria-hidden="true">
                                                {if index < score_now { "⭐" } else { "☆" }}
                                            </span>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <p class="lede">
                                {if passed {
                                    "Puedes seguir al siguiente módulo cuando quieras."
                                } else {
                                    "Repasemos con calma. Puedes intentarlo otra vez sin prisa."
                                }}
                            </p>
                            <div class="button-row">
                                <button class="btn btn-primary" on:click=go_home>
                                    "Volver al inicio"
                                </button>
                                <button class="btn btn-ghost" on:click=retry.clone()>
                                    "Reintentar"
                                </button>
                            </div>
                        </div>
                    }
                    .into_any();
                }

                let Some(item) = current_item() else {
                    return view! { <p>"Cargando reto…"</p> }.into_any();
                };

                let percent = ((position.get() + 1) * 100) / usize::from(total);
                let item_view = render_item(&item, answer.clone(), picked, answered);
                let listen_text = match &item {
                    QuizItem::AudioToWord { audio_text, .. } => Some(audio_text.clone()),
                    _ => None,
                };

                view! {
                    <header class="lesson-head">
                        <button class="icon-btn" aria-label="Salir de la prueba" on:click=go_home>
                            "←"
                        </button>
                        <div class="lesson-progress">
                            <div class="progress-track" aria-hidden="true">
                                <div class="progress-fill" style=format!("width: {percent}%")></div>
                            </div>
                            <span class="progress-label">
                                {format!("Reto {} de {}", position.get() + 1, total)}
                            </span>
                        </div>
                        <span class="score-badge" aria-label="Aciertos al primer intento">
                            {format!("⭐ {}", score.get())}
                        </span>
                    </header>

                    <section class="quiz-body">
                        {if let Some(text) = listen_text {
                            view! {
                                <button
                                    class="btn btn-primary"
                                    on:click=move |_| crate::audio::engine().say_slow(&text)
                                >
                                    "Escuchar de nuevo"
                                </button>
                            }
                            .into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }}
                        {item_view}
                        <p class="feedback" aria-live="polite">
                            {move || {
                                if answered.get() {
                                    "¡Muy bien!"
                                } else if !first_try.get() {
                                    "¡Casi! Prueba otra vez."
                                } else {
                                    ""
                                }
                            }}
                        </p>
                    </section>
                }
                .into_any()
            }}
        </main>
    }
    .into_any()
}

fn render_item(
    item: &QuizItem,
    answer: Arc<dyn Fn(String) + Send + Sync>,
    picked: ReadSignal<Option<String>>,
    answered: ReadSignal<bool>,
) -> AnyView {
    match item {
        QuizItem::InitialVowel { word, options, .. } => {
            let image = word.image.clone();
            let alt = word.image_alt.clone();
            view! {
                <div class="quiz-item">
                    <img class="word-image medium" src=image alt=alt />
                    <p class="prompt">"¿Con qué vocal empieza?"</p>
                    <div class="options text-options">
                        {options
                            .iter()
                            .map(|option| {
                                let value = option.clone();
                                let for_click = value.clone();
                                let for_class = value.clone();
                                let answer = answer.clone();
                                view! {
                                    <button
                                        class="chip chip-vowel"
                                        data-testid="quiz-option"
                                        class:wrong=move || {
                                            !answered.get() && picked.get().as_deref() == Some(for_class.as_str())
                                        }
                                        on:click=move |_| answer(for_click.clone())
                                    >
                                        {value.to_uppercase()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
        QuizItem::VowelToImage { vowel, options, .. } => view! {
            <div class="quiz-item">
                <p class="prompt">"Toca la imagen que empieza con esta vocal"</p>
                <p class="vowel-display" aria-label="Vocal">{vowel.to_uppercase()}</p>
                <div class="image-options">
                    {options
                        .iter()
                        .map(|option| {
                            let id_for_click = option.id.clone();
                            let id_for_class = option.id.clone();
                            let image = option.image.clone();
                            let alt = option.image_alt.clone();
                            let answer = answer.clone();
                            view! {
                                <button
                                    class="image-option"
                                    data-testid="quiz-option"
                                    class:wrong=move || {
                                        !answered.get() && picked.get().as_deref() == Some(id_for_class.as_str())
                                    }
                                    on:click=move |_| answer(id_for_click.clone())
                                >
                                    <img src=image alt=alt />
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        }
        .into_any(),
        QuizItem::WordToImage { word, options, .. } => {
            let text = word.text.clone();
            view! {
                <div class="quiz-item">
                    <p class="prompt">"Lee la palabra y toca su imagen"</p>
                    <p class="word-display" aria-label="Palabra">{text}</p>
                    <div class="image-options">
                        {options
                            .iter()
                            .map(|option| {
                                let id_for_click = option.id.clone();
                                let id_for_class = option.id.clone();
                                let image = option.image.clone();
                                let alt = option.image_alt.clone();
                                let answer = answer.clone();
                                view! {
                                    <button
                                        class="image-option"
                                        data-testid="quiz-option"
                                        class:wrong=move || {
                                            !answered.get() && picked.get().as_deref() == Some(id_for_class.as_str())
                                        }
                                        on:click=move |_| answer(id_for_click.clone())
                                    >
                                        <img src=image alt=alt />
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
        QuizItem::MissingSyllable {
            word,
            missing,
            options,
            ..
        } => {
            let syllables = word.syllables.clone();
            view! {
                <div class="quiz-item">
                    <p class="prompt">"¿Qué sílaba falta?"</p>
                    <div class="syllable-row" aria-label="Palabra con una sílaba oculta">
                        {syllables
                            .iter()
                            .enumerate()
                            .map(|(position, syllable)| {
                                if position == *missing {
                                    view! { <span class="syllable-tile missing">"＿"</span> }.into_any()
                                } else {
                                    view! { <span class="syllable-tile">{syllable.clone()}</span> }.into_any()
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="options text-options">
                        {options
                            .iter()
                            .map(|option| {
                                let value = option.clone();
                                let for_click = value.clone();
                                let for_class = value.clone();
                                let answer = answer.clone();
                                view! {
                                    <button
                                        class="chip"
                                        data-testid="quiz-option"
                                        class:wrong=move || {
                                            !answered.get() && picked.get().as_deref() == Some(for_class.as_str())
                                        }
                                        on:click=move |_| answer(for_click.clone())
                                    >
                                        {value}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
        QuizItem::AudioToWord { options, .. } => {
            let options = options.clone();
            view! {
                <div class="quiz-item">
                    <p class="prompt">"Toca la palabra que escuchaste"</p>
                    <div class="options text-options">
                        {options
                            .iter()
                            .map(|option| {
                                let value = option.clone();
                                let for_click = value.clone();
                                let for_class = value.clone();
                                let answer = answer.clone();
                                view! {
                                    <button
                                        class="chip word-chip"
                                        data-testid="quiz-option"
                                        class:wrong=move || {
                                            !answered.get() && picked.get().as_deref() == Some(for_class.as_str())
                                        }
                                        on:click=move |_| answer(for_click.clone())
                                    >
                                        {value}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
    }
}
