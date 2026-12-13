mod audio;
mod ctx;
mod quiz_items;
mod screens;
mod storage;

use ctx::{AppCtx, Screen};
use leptos::prelude::*;
use screens::{
    AlbumScreen, HomeScreen, LessonScreen, ParentGateScreen, ParentZoneScreen, ProfilesScreen,
    QuizScreen, StartScreen,
};

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| view! { <App/> });
}

#[component]
fn App() -> impl IntoView {
    let ctx = AppCtx {
        data: RwSignal::new(Default::default()),
        screen: RwSignal::new(Screen::Start),
        loaded: RwSignal::new(false),
        toast: RwSignal::new(None),
    };
    provide_context(ctx);

    // Autoguardado del progreso en IndexedDB.
    Effect::new(move |_| {
        let data = ctx.data.get();
        if ctx.loaded.get() {
            wasm_bindgen_futures::spawn_local(async move {
                storage::save(&data).await;
            });
        }
    });

    // El volumen del perfil activo se aplica al motor de audio.
    Effect::new(move |_| {
        let volume = ctx.settings().volume;
        audio::engine().set_volume(volume);
    });

    view! {
        <div
            class="app"
            class:reduce-motion=move || {
                let settings = ctx.settings();
                settings.reduce_motion || settings.calm_mode
            }
            style=move || format!("--text-scale: {}", ctx.settings().text_scale.clamp(1.0, 1.6))
        >
            {move || match ctx.screen.get() {
                Screen::Start => view! { <StartScreen/> }.into_any(),
                Screen::Profiles => view! { <ProfilesScreen/> }.into_any(),
                Screen::Home => view! { <HomeScreen/> }.into_any(),
                Screen::Lesson(id) => view! { <LessonScreen module_id=id/> }.into_any(),
                Screen::Quiz(id) => view! { <QuizScreen module_id=id/> }.into_any(),
                Screen::Album => view! { <AlbumScreen/> }.into_any(),
                Screen::ParentGate => view! { <ParentGateScreen/> }.into_any(),
                Screen::ParentZone => view! { <ParentZoneScreen/> }.into_any(),
            }}
            <Toast/>
        </div>
    }
}

#[component]
fn Toast() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("contexto de la app");
    Effect::new(move |_| {
        if ctx.toast.get().is_some() {
            let ctx = ctx;
            set_timeout(
                move || ctx.toast.set(None),
                std::time::Duration::from_millis(2800),
            );
        }
    });

    view! {
        <Show when=move || ctx.toast.get().is_some() fallback=|| ()>
            <div class="toast" role="status" aria-live="polite">
                {move || ctx.toast.get().unwrap_or_default()}
            </div>
        </Show>
    }
}
