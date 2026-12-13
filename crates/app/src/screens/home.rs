use crate::ctx::{AppCtx, Screen, avatar_emoji};
use lectura_domain::models::ModuleStatus;
use lectura_domain::mvp_modules;
use leptos::prelude::*;

#[component]
pub fn HomeScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");

    let open_module = {
        move |module_id: String| {
            ctx.begin_lesson(&module_id);
            ctx.go(Screen::Lesson(module_id));
        }
    };

    view! {
        <main class="screen home-screen" data-testid="home-screen">
            {move || {
                let Some(profile) = ctx.active_profile() else {
                    let go_profiles = {
                        move |_| ctx.go(Screen::Profiles)
                    };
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

                let modules = mvp_modules();
                let cards = modules
                    .iter()
                    .enumerate()
                    .map(|(index, module_file)| {
                        let module = &module_file.module;
                        let previous_completed = if index == 0 {
                            false
                        } else {
                            let previous_id = &modules[index - 1].module.id;
                            profile
                                .modules
                                .get(previous_id)
                                .map(|p| p.status == ModuleStatus::Completed)
                                .unwrap_or(false)
                        };
                        let status = profile.module_status(&module.id, module.order, previous_completed);
                        let locked = status == ModuleStatus::Locked;
                        let module_id = module.id.clone();
                        let open = open_module;
                        let graphemes = module
                            .new_graphemes
                            .iter()
                            .map(|g| g.to_uppercase())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let status_label = match status {
                            ModuleStatus::Completed => "Completado",
                            ModuleStatus::InProgress => "En curso",
                            ModuleStatus::Available => "Empezar",
                            ModuleStatus::Locked => "Se abre al terminar el anterior",
                        };
                        let words_done = profile
                            .modules
                            .get(&module.id)
                            .map(|p| p.words_done.len())
                            .unwrap_or(0);
                        let total_words = module.words.len();

                        view! {
                            <button
                                class="module-card"
                                class:completed=status == ModuleStatus::Completed
                                class:in-progress=status == ModuleStatus::InProgress
                                class:locked=locked
                                data-testid="module-card"
                                disabled=locked
                                on:click=move |_| open(module_id.clone())
                            >
                                <span class="module-order" aria-hidden="true">
                                    {module.order}
                                </span>
                                <span class="module-body">
                                    <span class="module-title">{module.title.clone()}</span>
                                    <span class="module-graphemes">{graphemes}</span>
                                    <span class="module-status">
                                        {status_label}
                                        {if status == ModuleStatus::InProgress {
                                            format!(" · {words_done}/{total_words}")
                                        } else {
                                            String::new()
                                        }}
                                    </span>
                                </span>
                                <span class="module-mark" aria-hidden="true">
                                    {match status {
                                        ModuleStatus::Completed => "⭐",
                                        ModuleStatus::InProgress => "▶",
                                        ModuleStatus::Available => "▶",
                                        ModuleStatus::Locked => "🔒",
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
                                on:click={
                                    move |_| ctx.go(Screen::Album)
                                }
                            >
                                "🏅"
                            </button>
                            <button
                                class="icon-btn"
                                aria-label="Cambiar de perfil"
                                title="Perfiles"
                                on:click={
                                    move |_| ctx.go(Screen::Profiles)
                                }
                            >
                                "👥"
                            </button>
                            <button
                                class="icon-btn"
                                aria-label="Zona adulta"
                                title="Zona adulta"
                                data-testid="parent-gate-button"
                                on:click={
                                    move |_| ctx.go(Screen::ParentGate)
                                }
                            >
                                "🔒"
                            </button>
                        </div>
                    </header>

                    <p class="path-label">"El camino de las letras"</p>
                    <section class="module-list" aria-label="Módulos">
                        {cards}
                    </section>

                    <footer class="screen-foot">
                        <p class="fine-print">
                            "Consejo: sesiones cortas de 5 a 8 minutos funcionan mejor."
                        </p>
                    </footer>
                }
                .into_any()
            }}
        </main>
    }
}
