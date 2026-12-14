use crate::ctx::{AVATARS, AppCtx, Screen, avatar_emoji, new_profile_id, now_iso};
use crate::storage;
use lectura_domain::models::{ModuleStatus, Profile};
use lectura_domain::{mastered_syllables, mvp_modules, weak_syllables};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

#[component]
pub fn ParentGateScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let (holding, set_holding) = signal(false);
    let (challenge, set_challenge) = signal(false);
    let (answer, set_answer) = signal(String::new());
    let (attempts, set_attempts) = signal(0u32);

    let now = js_sys::Date::now() as u32;
    let left = now % 7 + 2;
    let right = (now / 7) % 5 + 2;
    let expected = left + right;

    let start_hold = move |_| {
        set_holding.set(true);
        let holding_after = holding;
        set_timeout(
            move || {
                if holding_after.get_untracked() {
                    set_holding.set(false);
                    set_challenge.set(true);
                }
            },
            Duration::from_millis(3000),
        );
    };
    let cancel_hold = move |_| set_holding.set(false);

    let submit = Callback::new(move |_: ()| {
        let parsed = answer
            .get_untracked()
            .trim()
            .parse::<u32>()
            .unwrap_or(u32::MAX);
        if parsed == expected {
            ctx.go(Screen::ParentZone);
        } else {
            set_attempts.update(|n| *n = n.saturating_add(1));
            set_answer.set(String::new());
            ctx.notify("Casi. Prueba otra vez.");
        }
    });

    view! {
        <main class="screen gate-screen">
            <header class="lesson-head">
                <button class="icon-btn" aria-label="Volver" on:click=move |_| ctx.go(Screen::Home)>
                    "←"
                </button>
                <h1 class="inline-title">"Zona adulta"</h1>
                <span class="album-icon" aria-hidden="true">"🔒"</span>
            </header>

            <section class="gate-card card">
                {move || if challenge.get() {
                    view! {
                        <div class="gate-challenge">
                            <p class="prompt">"Para continuar, resuelve:"</p>
                            <p class="math-question" aria-label=format!("{} más {}", left, right)>
                                {format!("{left} + {right} =")}
                            </p>
                            <input
                                type="number"
                                inputmode="numeric"
                                autocomplete="off"
                                aria-label="Respuesta"
                                prop:value=move || answer.get()
                                on:input=move |ev| set_answer.set(event_target_value(&ev))
                                on:keydown=move |ev: web_sys::KeyboardEvent| {
                                    if ev.key() == "Enter" {
                                        submit.run(());
                                    }
                                }
                            />
                            <button class="btn btn-primary" on:click=move |_| submit.run(())>
                                "Entrar"
                            </button>
                            {move || {
                                if attempts.get() > 0 {
                                    view! { <p class="fine-print">"Pista: cuenta con los dedos si hace falta."</p> }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }
                            }}
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="gate-hold">
                            <p class="prompt">"Mantén pulsado el botón durante 3 segundos."</p>
                            <button
                                class="hold-button"
                                class:holding=move || holding.get()
                                data-testid="parent-hold-button"
                                on:pointerdown=start_hold
                                on:pointerup=cancel_hold
                                on:pointerleave=cancel_hold
                                on:pointercancel=cancel_hold
                            >
                                <span class="hold-fill" aria-hidden="true"></span>
                                <span class="hold-label">"Mantener pulsado"</span>
                            </button>
                            <p class="fine-print">
                                "Esta compuerta evita toques accidentales; no es una contraseña."
                            </p>
                        </div>
                    }
                    .into_any()
                }}
            </section>
        </main>
    }
}

#[component]
pub fn ParentZoneScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let (new_name, set_new_name) = signal(String::new());
    let (new_avatar, set_new_avatar) = signal("gato".to_string());
    // Las voces del navegador pueden llegar después del primer render.
    let (voice_hint, set_voice_hint) = signal(crate::audio::voice_hint());
    set_timeout(
        move || set_voice_hint.set(crate::audio::voice_hint()),
        Duration::from_millis(800),
    );

    let export = {
        move |_| {
            let now = now_iso();
            ctx.update_profile(|profile| profile.last_export_at = Some(now.clone()));
            let mut data = ctx.data.get_untracked();
            data.updated_at = now;
            let json = serde_json::to_string_pretty(&data).unwrap_or_default();
            download_json("aprendo-a-leer-progreso.json", &json);
            ctx.notify("Progreso exportado");
        }
    };

    let import = {
        move |ev: web_sys::Event| {
            let Some(input) = ev
                .target()
                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                return;
            };
            let Some(files) = input.files() else {
                return;
            };
            let Some(file) = files.get(0) else {
                return;
            };
            let Ok(reader_kind) = web_sys::FileReader::new() else {
                return;
            };
            let reader = reader_kind.clone();
            let reader_for_load = reader.clone();
            let ctx_loaded = ctx;
            let onload = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
                let Some(result) = reader_for_load.result().ok() else {
                    return;
                };
                let Some(text) = result.as_string() else {
                    return;
                };
                match lectura_domain::parse_progress(&text) {
                    Ok(data) => {
                        let Some(win) = web_sys::window() else {
                            return;
                        };
                        if win
                            .confirm_with_message(
                                "¿Reemplazar el progreso actual con este archivo?",
                            )
                            .unwrap_or(false)
                        {
                            ctx_loaded.data.set(data);
                            ctx_loaded.go(Screen::Profiles);
                            ctx_loaded.notify("Progreso importado");
                        }
                    }
                    Err(error) => ctx_loaded.notify(format!("No se pudo importar: {error}")),
                }
            });
            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
            onload.forget();
            let _ = reader.read_as_text(&file);
            input.set_value("");
        }
    };

    let delete_all = {
        move |_| {
            let Some(win) = web_sys::window() else {
                return;
            };
            if win
                .confirm_with_message(
                    "Se borrarán todos los perfiles y el progreso de este dispositivo. ¿Continuar?",
                )
                .unwrap_or(false)
            {
                wasm_bindgen_futures::spawn_local(async move {
                    storage::clear().await;
                    ctx.data.set(Default::default());
                    ctx.loaded.set(true);
                    ctx.go(Screen::Profiles);
                    ctx.notify("Datos borrados");
                });
            }
        }
    };

    let reset_profile = {
        move |_| {
            let Some(win) = web_sys::window() else {
                return;
            };
            if win
                .confirm_with_message(
                    "¿Reiniciar el progreso de este perfil? Esta acción no se puede deshacer.",
                )
                .unwrap_or(false)
            {
                ctx.reset_profile();
                ctx.notify("Progreso del perfil reiniciado");
            }
        }
    };

    let apply_update = {
        move |_| {
            let Some(win) = web_sys::window() else {
                return;
            };
            let container = win.navigator().service_worker();
            wasm_bindgen_futures::spawn_local(async move {
                let promise = container.get_registration();
                let registration = wasm_bindgen_futures::JsFuture::from(promise).await.ok();
                let registration = registration
                    .and_then(|value| value.dyn_into::<web_sys::ServiceWorkerRegistration>().ok());
                if let Some(worker) = registration.as_ref().and_then(|reg| reg.waiting()) {
                    let _ = worker.post_message(&JsValue::from_str("SKIP_WAITING"));
                    set_timeout(
                        || {
                            if let Some(win) = web_sys::window() {
                                let _ = win.location().reload();
                            }
                        },
                        Duration::from_millis(450),
                    );
                } else {
                    ctx.notify("No hay actualizaciones pendientes");
                }
            });
        }
    };

    let select_profile = {
        move |id: String| {
            ctx.data.update(|data| {
                data.active_profile = Some(id);
                data.updated_at = now_iso();
            });
        }
    };

    let delete_profile = {
        move |id: String| {
            let Some(win) = web_sys::window() else {
                return;
            };
            if win
                .confirm_with_message("¿Eliminar este perfil y todo su progreso?")
                .unwrap_or(false)
            {
                ctx.delete_profile(&id);
                ctx.notify("Perfil eliminado");
            }
        }
    };

    let create_profile = {
        move |_| {
            let name = new_name.get().trim().to_string();
            if name.is_empty() {
                ctx.notify("Escribe un apodo");
                return;
            }
            let profile = Profile::new(new_profile_id(), name, new_avatar.get());
            ctx.data.update(|data| {
                data.profiles.push(profile.clone());
                data.active_profile = Some(profile.id.clone());
                data.updated_at = now_iso();
            });
            set_new_name.set(String::new());
            ctx.notify("Perfil creado");
        }
    };

    let unlock = {
        move |id: String| {
            ctx.unlock_module(&id);
            ctx.notify("Módulo desbloqueado");
        }
    };

    view! {
        <main class="screen parent-screen" data-testid="parent-zone">
            <header class="lesson-head">
                <button class="icon-btn" aria-label="Volver al inicio" on:click=move |_| ctx.go(Screen::Home)>
                    "←"
                </button>
                <div>
                    <h1 class="inline-title">"Zona adulta"</h1>
                    <p class="progress-label">"Progreso, perfiles y ajustes"</p>
                </div>
                <span class="album-icon" aria-hidden="true">"🛠️"</span>
            </header>

            <section class="card">
                <h2>"Perfil activo"</h2>
                {move || {
                    let Some(profile) = ctx.active_profile() else {
                        return view! { <p>"No hay un perfil activo."</p> }.into_any();
                    };
                    view! {
                        <div class="active-profile">
                            <span class="avatar" aria-hidden="true">{avatar_emoji(&profile.avatar)}</span>
                            <div>
                                <p class="profile-name">{profile.display_name.clone()}</p>
                                <p class="fine-print">
                                    {format!(
                                        "{} lecciones · {} sílabas dominadas",
                                        profile.lesson_counter,
                                        mastered_syllables(&profile).len()
                                    )}
                                </p>
                            </div>
                        </div>
                    }
                    .into_any()
                }}
                <div class="button-row">
                    <button class="btn btn-ghost" on:click=reset_profile>
                        "Reiniciar progreso del perfil"
                    </button>
                </div>
            </section>

            <section class="card">
                <h2>"Progreso por módulo"</h2>
                <div class="progress-modules">
                    {move || {
                        let Some(profile) = ctx.active_profile() else {
                            return view! { <p>"Sin datos."</p> }.into_any();
                        };
                        mvp_modules()
                            .iter()
                            .map(|module_file| {
                                let module = &module_file.module;
                                let progress = profile.modules.get(&module.id);
                                let status = progress.map(|p| p.status).unwrap_or(ModuleStatus::Locked);
                                let words_done = progress.map(|p| p.words_done.len()).unwrap_or(0);
                                let status_label = match status {
                                    ModuleStatus::Locked => "Bloqueado",
                                    ModuleStatus::Available => "Disponible",
                                    ModuleStatus::InProgress => "En curso",
                                    ModuleStatus::Completed => "Completado",
                                };
                                view! {
                                    <div class="module-progress-row">
                                        <span class="module-order small" aria-hidden="true">
                                            {module.order}
                                        </span>
                                        <div>
                                            <p>{module.title.clone()}</p>
                                            <p class="fine-print">
                                                {format!(
                                                    "{status_label} · {words_done} de {} palabras",
                                                    module.words.len(),
                                                )}
                                            </p>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </div>

                {move || {
                    let Some(profile) = ctx.active_profile() else {
                        return view! { <span></span> }.into_any();
                    };
                    let weak = weak_syllables(&profile);
                    if weak.is_empty() {
                        view! { <p class="fine-print">"Sin sílabas pendientes. ¡Buen trabajo!"</p> }.into_any()
                    } else {
                        view! {
                            <div class="weak-block">
                                <p class="fine-print">"Sílabas para practicar:"</p>
                                <div class="chips small">
                                    {weak
                                        .iter()
                                        .map(|syllable| {
                                            view! { <span class="chip passive">{syllable.clone()}</span> }
                                        })
                                        .collect_view()}
                                </div>
                            </div>
                        }
                        .into_any()
                    }
                }}
            </section>

            <section class="card">
                <h2>"Ajustes"</h2>
                <label class="field range-field">
                    <span>{move || format!("Volumen: {}%", (ctx.settings().volume * 100.0).round() as i32)}</span>
                    <input
                        type="range"
                        min="0"
                        max="100"
                        step="5"
                        prop:value=move || (ctx.settings().volume * 100.0).round().to_string()
                        on:input=move |ev| {
                            if let Ok(value) = event_target_value(&ev).parse::<f32>() {
                                ctx.update_settings(|settings| settings.volume = value / 100.0);
                            }
                        }
                    />
                </label>
                <p class="fine-print">{move || voice_hint.get()}</p>

                <label class="check-field">
                    <input
                        type="checkbox"
                        prop:checked=move || ctx.settings().reduce_motion
                        on:change=move |ev| {
                            let checked = ev
                                .target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .map(|input| input.checked())
                                .unwrap_or(false);
                            ctx.update_settings(|settings| settings.reduce_motion = checked);
                        }
                    />
                    <span>"Reducir animaciones"</span>
                </label>

                <label class="check-field">
                    <input
                        type="checkbox"
                        prop:checked=move || ctx.settings().calm_mode
                        on:change=move |ev| {
                            let checked = ev
                                .target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .map(|input| input.checked())
                                .unwrap_or(false);
                            ctx.update_settings(|settings| settings.calm_mode = checked);
                        }
                    />
                    <span>"Modo tranquilo (menos estímulos)"</span>
                </label>

                <label class="field range-field">
                    <span>"Tamaño del texto de lectura"</span>
                    <input
                        type="range"
                        min="100"
                        max="160"
                        step="10"
                        prop:value=move || (ctx.settings().text_scale * 100.0).round().to_string()
                        on:input=move |ev| {
                            if let Ok(value) = event_target_value(&ev).parse::<f32>() {
                                ctx.update_settings(|settings| settings.text_scale = value / 100.0);
                            }
                        }
                    />
                </label>
            </section>

            <section class="card">
                <h2>"Exportar e importar"</h2>
                <p class="fine-print">
                    {move || {
                        ctx.active_profile()
                            .and_then(|profile| profile.last_export_at)
                            .map(|date| format!("Última exportación: {date}"))
                            .unwrap_or_else(|| "Todavía no exportaste el progreso.".to_string())
                    }}
                </p>
                <div class="button-row">
                    <button class="btn btn-primary" data-testid="export-button" on:click=export>
                        "Exportar progreso"
                    </button>
                    <label class="btn btn-ghost file-button">
                        "Importar progreso"
                        <input
                            type="file"
                            accept="application/json,.json"
                            data-testid="import-input"
                            on:change=import
                        />
                    </label>
                </div>
                <p class="fine-print">
                    "El archivo JSON puede moverse a otro dispositivo. Nunca se envía a un servidor."
                </p>
            </section>

            <section class="card">
                <h2>"Perfiles"</h2>
                <div class="profile-admin-list">
                    {move || {
                        let active = ctx.data.get().active_profile.clone();
                        ctx.data
                            .get()
                            .profiles
                            .iter()
                            .map(|profile| {
                                let id = profile.id.clone();
                                let id_select = id.clone();
                                let id_delete = id.clone();
                                let is_active = active.as_deref() == Some(id.as_str());
                                let select = select_profile;
                                let delete = delete_profile;
                                view! {
                                    <div class="profile-admin-row" class:active=is_active>
                                        <span aria-hidden="true">{avatar_emoji(&profile.avatar)}</span>
                                        <span class="profile-name">{profile.display_name.clone()}</span>
                                        <button class="btn btn-ghost small" on:click=move |_| select(id_select.clone())>
                                            {if is_active { "Activo" } else { "Elegir" }}
                                        </button>
                                        <button
                                            class="btn btn-danger small"
                                            aria-label=format!("Eliminar perfil {}", profile.display_name)
                                            on:click=move |_| delete(id_delete.clone())
                                        >
                                            "Eliminar"
                                        </button>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="create-profile-inline">
                    <input
                        type="text"
                        maxlength="24"
                        placeholder="Nuevo apodo"
                        prop:value=move || new_name.get()
                        on:input=move |ev| set_new_name.set(event_target_value(&ev))
                    />
                    <div class="avatar-picker small">
                        {AVATARS
                            .iter()
                            .map(|(key, emoji)| {
                                let key = *key;
                                let emoji = *emoji;
                                view! {
                                    <button
                                        type="button"
                                        class="avatar-option"
                                        class:selected=move || new_avatar.get() == key
                                        aria-label=format!("Avatar {key}")
                                        aria-pressed=move || new_avatar.get() == key
                                        on:click=move |_| set_new_avatar.set(key.to_string())
                                    >
                                        <span aria-hidden="true">{emoji}</span>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <button class="btn btn-primary small" on:click=create_profile>
                        "Crear perfil"
                    </button>
                </div>
            </section>

            <section class="card">
                <h2>"Módulos bloqueados"</h2>
                <p class="fine-print">
                    "El adulto puede abrir un módulo sin completar el anterior."
                </p>
                <div class="button-row">
                    {mvp_modules()
                        .iter()
                        .filter(|module| module.module.order > 0)
                        .map(|module| {
                            let id = module.module.id.clone();
                            let id_click = id.clone();
                            view! {
                                <button class="btn btn-ghost small" on:click=move |_| unlock(id_click.clone())>
                                    {format!("Desbloquear {}", module.module.title)}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

            <section class="card danger-zone">
                <h2>"Aplicación y datos"</h2>
                <div class="button-row">
                    <button class="btn btn-ghost" on:click=apply_update>
                        "Buscar actualización"
                    </button>
                    <button class="btn btn-danger" on:click=delete_all>
                        "Borrar todos los datos"
                    </button>
                </div>
                <p class="fine-print">
                    "Si instalaste la app, las actualizaciones se aplican aquí. Nunca se recarga una lección en curso."
                </p>
            </section>

            <p class="fine-print" style="text-align: center">
                {format!(
                    "Aprendo a leer · versión {} · audio es_MX-claude-high",
                    env!("CARGO_PKG_VERSION")
                )}
            </p>
        </main>
    }
}

fn download_json(filename: &str, content: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(document) = win.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(content));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Ok(element) = document.create_element("a") else {
        return;
    };
    let Ok(anchor) = element.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    if let Some(win) = web_sys::window() {
        let _ = win.location().href();
    }
    web_sys::Url::revoke_object_url(&url).ok();
}
