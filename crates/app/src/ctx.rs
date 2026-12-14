//! Contexto global de la aplicación y navegación entre pantallas.

use lectura_domain::models::{ModuleStatus, PersistedData, Profile, Settings, Word};
use lectura_domain::path::Level;
use lectura_domain::record_syllable;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Start,
    Profiles,
    Home,
    /// Juego continuo, empezando por el nivel indicado (0-based).
    Play(usize),
    Album,
    ParentGate,
    ParentZone,
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub data: RwSignal<PersistedData>,
    pub screen: RwSignal<Screen>,
    pub loaded: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
}

impl AppCtx {
    pub fn go(&self, screen: Screen) {
        self.screen.set(screen);
    }

    pub fn notify(&self, message: impl Into<String>) {
        let message = message.into();
        self.toast.set(Some(message));
    }

    pub fn active_profile(&self) -> Option<Profile> {
        self.data.get().active().cloned()
    }

    pub fn update_profile(&self, f: impl FnOnce(&mut Profile)) {
        self.data.update(|data| {
            if let Some(profile) = data.active_mut() {
                f(profile);
            }
        });
    }

    pub fn settings(&self) -> Settings {
        self.active_profile()
            .map(|p| p.settings)
            .unwrap_or_default()
    }

    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) {
        self.update_profile(|profile| f(&mut profile.settings));
    }

    pub fn begin_lesson(&self, module_id: &str) {
        self.data.update(|data| {
            if let Some(profile) = data.active_mut() {
                profile.lesson_counter = profile.lesson_counter.saturating_add(1);
                let progress = profile.modules.entry(module_id.to_string()).or_default();
                if progress.status != ModuleStatus::Completed {
                    progress.status = ModuleStatus::InProgress;
                }
            }
        });
    }

    /// Primera palabra de la ruta que el perfil todavía no ha completado.
    /// Si ya completó todo, se vuelve al principio para repasar.
    pub fn current_level_index(&self) -> usize {
        let Some(profile) = self.active_profile() else {
            return 0;
        };
        lectura_domain::learning_path()
            .iter()
            .position(|level| !Self::level_done_in(&profile, level))
            .unwrap_or(0)
    }

    /// Hay niveles completados, para decidir si mostrar "Continuar" o "Jugar".
    pub fn has_progress(&self) -> bool {
        self.active_profile()
            .map(|profile| {
                lectura_domain::learning_path()
                    .iter()
                    .any(|level| Self::level_done_in(&profile, level))
            })
            .unwrap_or(false)
    }

    pub fn level_done(&self, level: &Level) -> bool {
        self.active_profile()
            .map(|profile| Self::level_done_in(&profile, level))
            .unwrap_or(false)
    }

    fn level_done_in(profile: &Profile, level: &Level) -> bool {
        profile
            .modules
            .get(&level.module_id)
            .map(|progress| {
                progress
                    .words_done
                    .iter()
                    .any(|word_id| word_id == &level.word.id)
            })
            .unwrap_or(false)
    }

    pub fn mark_word_learned(&self, module_id: &str, word: &Word, correct: bool) {
        let syllables: Vec<String> = if word.decodable {
            word.syllables.clone()
        } else {
            word.initial_sound.iter().cloned().collect()
        };

        self.data.update(|data| {
            if let Some(profile) = data.active_mut() {
                let lesson = profile.lesson_counter;
                profile.add_sticker(&word.id);
                for syllable in &syllables {
                    record_syllable(profile, syllable, correct, lesson);
                }
                let progress = profile.modules.entry(module_id.to_string()).or_default();
                if progress.status != ModuleStatus::Completed {
                    progress.status = ModuleStatus::InProgress;
                }
                if !progress.words_done.iter().any(|w| w == &word.id) {
                    progress.words_done.push(word.id.clone());
                }
                // Un módulo se considera dominado cuando ya están todas sus
                // palabras. La ruta visual no depende de esto, pero la zona
                // adulta y el mapa de progreso sí lo leen.
                if let Some(module) = lectura_domain::module_by_id(module_id)
                    && progress.words_done.len() >= module.module.words.len()
                {
                    progress.status = ModuleStatus::Completed;
                    progress.badge = true;
                }
            }
        });
    }

    /// Cierra un nivel de la ruta continua y actualiza el progreso.
    pub fn complete_level(&self, level: &Level) {
        self.mark_word_learned(&level.module_id, &level.word, true);
    }

    pub fn unlock_module(&self, module_id: &str) {
        self.update_profile(|profile| {
            let progress = profile.modules.entry(module_id.to_string()).or_default();
            progress.unlocked = true;
            if progress.status == ModuleStatus::Locked {
                progress.status = ModuleStatus::Available;
            }
        });
    }

    pub fn reset_profile(&self) {
        self.update_profile(|profile| {
            profile.modules.clear();
            profile.syllables.clear();
            profile.stickers.clear();
            profile.lesson_counter = 0;
        });
    }

    pub fn delete_profile(&self, profile_id: &str) {
        self.data.update(|data| {
            data.profiles.retain(|p| p.id != profile_id);
            if data.active_profile.as_deref() == Some(profile_id) {
                data.active_profile = data.profiles.first().map(|p| p.id.clone());
            }
        });
    }
}

pub fn avatar_emoji(avatar: &str) -> &'static str {
    match avatar {
        "leon" => "🦁",
        "buho" => "🦉",
        "rana" => "🐸",
        "zorro" => "🦊",
        _ => "🐱",
    }
}

pub const AVATARS: &[(&str, &str)] = &[
    ("gato", "🐱"),
    ("leon", "🦁"),
    ("buho", "🦉"),
    ("rana", "🐸"),
    ("zorro", "🦊"),
];

pub fn now_iso() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default()
}

pub fn new_profile_id() -> String {
    format!("p_{}", js_sys::Date::now() as u64)
}
