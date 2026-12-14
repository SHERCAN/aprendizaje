//! Inicio: un solo botón para seguir jugando y el mapa del camino.
//!
//! No se navega por módulos: el niño ve una ruta numerada de palabras. El botón
//! grande lo lleva directo al siguiente nivel pendiente.

use crate::ctx::{AppCtx, Screen, avatar_emoji};
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn HomeScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let (voice_warning, set_voice_warning) = signal(false);

    // Aviso para la persona adulta si el equipo no puede pronunciar en
    // español. Se comprueba tras un momento para dar tiempo a que el
    // navegador publique su lista de voces.
    Effect::new(move |_| {
        set_timeout(
            move || {
                let status = crate::audio::voice_status();
                set_voice_warning.set(matches!(
                    status,
                    crate::audio::VoiceStatus::NoSpanish | crate::audio::VoiceStatus::Unsupported
                ));
            },
            Duration::from_millis(1500),
        );
    });

    view! {
        <main class="screen home-screen" data-testid="home-screen">
            {move || {
                let Some(profile) = ctx.active_profile() else {
                    let go_profiles = { move |_| ctx.go(Screen::Profiles) };
                    return view! {
                        <div class="empty-state">
                            <p>"Todavía no hay un perfil activo."</p>
                            <button class="btn btn-primary" on:click=go_profiles>
                                "Elegir perfil"
                            </button>
                        </div>
                    }
                    .into_any();
                };

                let path = lectura_domain::learning_path();
                let current = ctx.current_level_index();
                let has_progress = ctx.has_progress();
                let level = &path[current.min(path.len().saturating_sub(1))];
                let next_label = if has_progress {
                    "Seguir leyendo"
                } else {
                    "Empezar a leer"
                };
                let image = level.word.image.clone();
                let image_alt = level.word.image_alt.clone();
                let word = level.word.text.clone();

                let open = {
                    move |index: usize| {
                        if let Some(level) = lectura_domain::learning_path().get(index) {
                            ctx.begin_lesson(&level.module_id);
                        }
                        ctx.go(Screen::Play(index));
                    }
                };

                let dots = path
                    .iter()
                    .enumerate()
                    .map(|(index, level)| {
                        let done = ctx.level_done(level);
                        let is_current = index == current;
                        let future = !done && !is_current;
                        let title = if done {
                            format!("{} · completado", level.word.text)
                        } else if is_current {
                            format!("{} · ahora", level.word.text)
                        } else {
                            format!("Nivel {} · por descubrir", level.number)
                        };
                        view! {
                            <button
                                type="button"
                                class="path-node"
                                class:done=done
                                class:current=is_current
                                class:future=future
                                disabled=future
                                title=title.clone()
                                aria-label=title
                                on:click=move |_| open(index)
                            >
                                <span class="path-node-number" aria-hidden="true">
                                    {if done {
                                        "⭐".to_string()
                                    } else {
                                        level.number.to_string()
                                    }}
                                </span>
                                <span class="path-node-word">
                                    {if done || is_current {
                                        level.label().to_string()
                                    } else {
                                        String::new()
                                    }}
                                </span>
                            </button>
                        }
                    })
                    .collect_view();

                view! {
                    <header class="home-head">
                        <div class="who">
                            <span class="avatar big" aria-hidden="true">
                                {avatar_emoji(&profile.avatar)}
                            </span>
                            <div>
                                <p class="hello">"Hola,"</p>
                                <h1>{profile.display_name.clone()}</h1>
                            </div>
                        </div>
                        <div class="home-actions">
                            <button
                                class="icon-btn"
                                aria-label="Álbum de pegatinas"
                                title="Álbum"
                                on:click=move |_| ctx.go(Screen::Album)
                            >
                                "🏅"
                            </button>
                            <button
                                class="icon-btn"
                                aria-label="Cambiar de perfil"
                                title="Perfiles"
                                on:click=move |_| ctx.go(Screen::Profiles)
                            >
                                "👥"
                            </button>
                            <button
                                class="icon-btn"
                                aria-label="Zona adulta"
                                title="Zona adulta"
                                data-testid="parent-gate-button"
                                on:click=move |_| ctx.go(Screen::ParentGate)
                            >
                                "🔒"
                            </button>
                        </div>
                    </header>

                    <section class="continue-card" aria-label="Siguiente nivel">
                        <div class="continue-text">
                            <p class="continue-kicker">
                                {if has_progress {
                                    format!("Siguiente · nivel {} de {}", level.number, path.len())
                                } else {
                                    format!("Nivel 1 de {}", path.len())
                                }}
                            </p>
                            <p class="continue-word">{word.clone()}</p>
                            <p class="continue-module">{level.module_title.clone()}</p>
                        </div>
                        <img class="continue-image" src=image alt=image_alt />
                        <button
                            class="btn btn-primary btn-huge"
                            data-testid="continue-button"
                            on:click=move |_| open(current)
                        >
                            {next_label}
                        </button>
                    </section>

                    <Show when=move || voice_warning.get() fallback=|| ()>
                        <p class="voice-warning" role="status">
                            "🔈 Para que las palabras suenen, activa una voz en español en los ajustes del dispositivo."
                        </p>
                    </Show>

                    <p class="path-label">"Tu camino de palabras"</p>
                    <section class="path-map" aria-label="Niveles del camino">
                        <div class="path-grid">{dots}</div>
                    </section>

                    <footer class="screen-foot">
                        <p class="fine-print">
                            "Sesiones cortas de 5 a 8 minutos funcionan mejor. Puedes repetir un nivel ya completado tocándolo."
                        </p>
                    </footer>
                }
                .into_any()
            }}
        </main>
    }
}
