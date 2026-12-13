//! Contexto global de la aplicación y navegación entre pantallas.

use lectura_domain::models::{ModuleStatus, PersistedData, Profile, Settings, Word};
use lectura_domain::record_syllable;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Start,
    Profiles,
    Home,
    Lesson(String),
    Quiz(String),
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
            }
        });
    }

    pub fn record_syllables(&self, syllables: &[String], correct: bool) {
        self.data.update(|data| {
            if let Some(profile) = data.active_mut() {
                let lesson = profile.lesson_counter;
                for syllable in syllables {
                    record_syllable(profile, syllable, correct, lesson);
                }
            }
        });
    }

    pub fn finish_quiz(&self, module_id: &str, score: u8, total: u8) {
        self.data.update(|data| {
            if let Some(profile) = data.active_mut() {
                let passed = u16::from(score) * 5 >= u16::from(total) * 4;
                let progress = profile.modules.entry(module_id.to_string()).or_default();
                progress.best_score =
                    Some(progress.best_score.map_or(score, |best| best.max(score)));
                if passed {
                    progress.status = ModuleStatus::Completed;
                    progress.badge = true;
                } else {
                    progress.status = ModuleStatus::InProgress;
                }
            }
        });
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
