use crate::ctx::{AVATARS, AppCtx, Screen, avatar_emoji, new_profile_id, now_iso};
use lectura_domain::models::Profile;
use leptos::prelude::*;

#[component]
pub fn ProfilesScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let (name, set_name) = signal(String::new());
    let (avatar, set_avatar) = signal("gato".to_string());

    let create = {
        move |_| {
            let display_name = name.get().trim().to_string();
            if display_name.is_empty() {
                ctx.notify("Escribe un apodo para empezar");
                return;
            }
            let profile = Profile::new(new_profile_id(), display_name, avatar.get());
            ctx.data.update(|data| {
                data.profiles.push(profile.clone());
                data.active_profile = Some(profile.id.clone());
                data.updated_at = now_iso();
            });
            ctx.go(Screen::Home);
        }
    };

    let select = {
        move |id: String| {
            ctx.data.update(|data| {
                data.active_profile = Some(id);
                data.updated_at = now_iso();
            });
            ctx.go(Screen::Home);
        }
    };

    view! {
        <main class="screen" data-testid="profiles-screen">
            <header class="screen-head">
                <h1>"¿Quién va a leer hoy?"</h1>
                <p class="lede">"Elige un perfil o crea uno nuevo. Todo queda en este dispositivo."</p>
            </header>

            <section class="profile-grid" aria-label="Perfiles disponibles">
                {move || {
                    let active = ctx
                        .data
                        .get()
                        .active_profile
                        .clone();
                    ctx.data
                        .get()
                        .profiles
                        .iter()
                        .map(|profile| {
                            let id = profile.id.clone();
                            let is_active = active.as_deref() == Some(id.as_str());
                            let id_for_click = id.clone();
                            view! {
                                <button
                                    class="profile-card"
                                    class:active=is_active
                                    data-testid="select-profile"
                                    on:click=move |_| select(id_for_click.clone())
                                >
                                    <span class="avatar" aria-hidden="true">
                                        {avatar_emoji(&profile.avatar)}
                                    </span>
                                    <span class="profile-name">{profile.display_name.clone()}</span>
                                    <span class="profile-hint">
                                        {if is_active { "Continuar" } else { "Elegir" }}
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </section>

            <section class="card create-card">
                <h2>"Nuevo perfil"</h2>
                <label class="field">
                    <span>"Apodo"</span>
                    <input
                        type="text"
                        maxlength="24"
                        autocomplete="off"
                        placeholder="Por ejemplo: Sofía"
                        data-testid="profile-name-input"
                        prop:value=move || name.get()
                        on:input=move |ev| set_name.set(event_target_value(&ev))
                    />
                </label>

                <fieldset class="avatar-picker">
                    <legend>"Elige un avatar"</legend>
                    {AVATARS
                        .iter()
                        .map(|(key, emoji)| {
                            let key = *key;
                            let emoji = *emoji;
                            view! {
                                <button
                                    type="button"
                                    class="avatar-option"
                                    class:selected=move || avatar.get() == key
                                    aria-label=format!("Avatar {key}")
                                    aria-pressed=move || avatar.get() == key
                                    on:click=move |_| set_avatar.set(key.to_string())
                                >
                                    <span aria-hidden="true">{emoji}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </fieldset>

                <button
                    class="btn btn-primary"
                    data-testid="create-profile-button"
                    on:click=create
                >
                    "Empezar"
                </button>
            </section>

            <footer class="screen-foot">
                <button class="link-button" on:click=move |_| ctx.go(Screen::ParentGate)>
                    "Zona adulta"
                </button>
            </footer>
        </main>
    }
}
