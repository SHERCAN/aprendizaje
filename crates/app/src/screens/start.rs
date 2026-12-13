use crate::ctx::{AppCtx, Screen};
use crate::storage;
use leptos::prelude::*;

#[component]
pub fn StartScreen() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    let (loading, set_loading) = signal(false);

    let start = move |_| {
        if loading.get_untracked() {
            return;
        }
        set_loading.set(true);

        // El audio solo puede desbloquearse dentro de un gesto del usuario.
        crate::audio::engine().unlock();
        storage::request_persistent_storage();

        wasm_bindgen_futures::spawn_local(async move {
            let data = storage::load().await.unwrap_or_default();
            let screen = if data.active().is_some() {
                Screen::Home
            } else {
                Screen::Profiles
            };
            ctx.data.set(data);
            ctx.loaded.set(true);
            ctx.screen.set(screen);
        });
    };

    view! {
        <main class="screen start-screen">
            <div class="start-art" aria-hidden="true">
                <span class="start-letter a">"A"</span>
                <span class="start-letter e">"E"</span>
                <span class="start-letter i">"I"</span>
                <span class="start-letter o">"O"</span>
                <span class="start-letter u">"U"</span>
            </div>

            <h1 class="brand">"Aprendo a leer"</h1>
            <p class="lede">
                "Un juego tranquilo para dar los primeros pasos con las letras."
            </p>

            <button
                class="btn btn-primary btn-huge"
                data-testid="start-button"
                on:click=start
                disabled=move || loading.get()
            >
                {move || if loading.get() { "Preparando…" } else { "Toca para empezar" }}
            </button>

            <p class="fine-print">
                "Funciona sin conexión · Sin cuentas · Sin anuncios"
            </p>
        </main>
    }
}
