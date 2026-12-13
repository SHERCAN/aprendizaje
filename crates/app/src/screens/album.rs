use crate::ctx::{AppCtx, Screen};
use lectura_domain::mvp_modules;
use leptos::prelude::*;

#[component]
pub fn AlbumScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");

    view! {
        <main class="screen album-screen" data-testid="album-screen">
            <header class="lesson-head">
                <button class="icon-btn" aria-label="Volver al inicio" on:click=move |_| ctx.go(Screen::Home)>
                    "←"
                </button>
                <div>
                    <h1 class="inline-title">"Mi álbum de pegatinas"</h1>
                    <p class="progress-label">
                        {move || {
                            let profile = ctx.active_profile();
                            let owned = profile.map(|p| p.stickers.len()).unwrap_or(0);
                            let total: usize = mvp_modules()
                                .iter()
                                .map(|m| m.module.words.len())
                                .sum();
                            format!("{owned} de {total} pegatinas")
                        }}
                    </p>
                </div>
                <span class="album-icon" aria-hidden="true">"🏅"</span>
            </header>

            <section class="album-grid" aria-label="Pegatinas">
                {move || {
                    let owned: Vec<String> = ctx
                        .active_profile()
                        .map(|p| p.stickers)
                        .unwrap_or_default();

                    mvp_modules()
                        .iter()
                        .flat_map(|module| {
                            let module_title = module.module.title.clone();
                            let owned = &owned;
                            module.module.words.iter().map(move |word| {
                                let unlocked = owned.iter().any(|id| id == &word.id);
                                let title = if unlocked {
                                    format!("{} — {module_title}", word.text)
                                } else {
                                    "Pegatina por descubrir".to_string()
                                };
                                view! {
                                    <figure
                                        class="sticker"
                                        class:locked=!unlocked
                                        title=title
                                    >
                                        <img
                                            src=word.image.clone()
                                            alt=if unlocked {
                                                word.image_alt.clone()
                                            } else {
                                                "Pegatina por descubrir".to_string()
                                            }
                                        />
                                        <figcaption>
                                            {if unlocked {
                                                word.text.clone()
                                            } else {
                                                "?".to_string()
                                            }}
                                        </figcaption>
                                    </figure>
                                }
                            })
                        })
                        .collect_view()
                }}
            </section>

            <footer class="screen-foot">
                <p class="fine-print">
                    "Cada palabra completada desbloquea una pegatina."
                </p>
            </footer>
        </main>
    }
}
