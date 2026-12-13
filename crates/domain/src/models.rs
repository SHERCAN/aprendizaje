//! Modelo de dominio compartido por la app, el validador y las pruebas nativas.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Versión actual del esquema del currículo.
pub const CURRICULUM_SCHEMA_VERSION: u32 = 1;
/// Versión actual del esquema de progreso exportable.
pub const PROGRESS_SCHEMA_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// Currículo
// ---------------------------------------------------------------------------

/// Un archivo de módulo tal como vive en `assets/curriculum/<locale>/mXX.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleFile {
    pub schema_version: u32,
    pub locale: String,
    pub module: Module,
    /// Licencia aplicada por defecto a las ilustraciones del módulo.
    #[serde(default)]
    pub illustration_license: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub id: String,
    #[serde(default)]
    pub order: u32,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// Grafemas nuevos que introduce el módulo (máximo 3 consonantes).
    #[serde(default)]
    pub new_graphemes: Vec<String>,
    /// Inventario de sílabas que el módulo pone a disposición.
    #[serde(default)]
    pub syllables: Vec<String>,
    /// Palabras de vista que se muestran enteras (sin desglose silábico).
    #[serde(default)]
    pub sight_words: Vec<String>,
    #[serde(default)]
    pub words: Vec<Word>,
    #[serde(default)]
    pub pseudowords: Vec<Pseudoword>,
    #[serde(default)]
    pub sentences: Vec<Sentence>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub syllables: Vec<String>,
    #[serde(default)]
    pub decodable: bool,
    /// Palabra de repaso que puede repetirse en módulos posteriores.
    #[serde(default)]
    pub review: bool,
    /// Voz inicial para el Módulo 0 (palabras no decodificables).
    #[serde(default)]
    pub initial_sound: Option<String>,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub image_alt: String,
    #[serde(default)]
    pub image_license: Option<String>,
    #[serde(default)]
    pub audio: Option<AudioClip>,
    #[serde(default)]
    pub syllable_distractors: Vec<String>,
    #[serde(default)]
    pub image_distractors: Vec<ImageDistractor>,
}

impl Word {
    /// Texto completo de la palabra, tal como se muestra al niño.
    pub fn display(&self) -> &str {
        &self.text
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioClip {
    /// Ruta relativa a `assets/` (por ejemplo `audio/es-419/m02/mesa.ogg`).
    pub file: String,
    /// Un segmento por sílaba y, al final, la palabra completa.
    #[serde(default)]
    pub segments_ms: Vec<(u64, u64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageDistractor {
    /// `id` de otra palabra del módulo usada como distractor visual.
    pub word: String,
    /// Indica si es gráficamente parecida a la palabra objetivo.
    #[serde(default)]
    pub similar: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pseudoword {
    pub text: String,
    #[serde(default)]
    pub syllables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sentence {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub words: Vec<String>,
}

// ---------------------------------------------------------------------------
// Progreso
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModuleStatus {
    #[default]
    Locked,
    Available,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleProgress {
    #[serde(default)]
    pub status: ModuleStatus,
    #[serde(default)]
    pub badge: bool,
    /// Desbloqueado manualmente por el adulto.
    #[serde(default)]
    pub unlocked: bool,
    #[serde(default)]
    pub words_done: Vec<String>,
    #[serde(default)]
    pub best_score: Option<u8>,
}

impl Default for ModuleProgress {
    fn default() -> Self {
        Self {
            status: ModuleStatus::Available,
            badge: false,
            unlocked: false,
            words_done: Vec::new(),
            best_score: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyllableMastery {
    /// Caja Leitner: 1 (débil) a 5 (consolidada).
    #[serde(default = "default_box")]
    pub box_level: u8,
    #[serde(default)]
    pub seen: u32,
    #[serde(default)]
    pub correct: u32,
    #[serde(default)]
    pub last_lesson: u32,
}

fn default_box() -> u8 {
    1
}

impl Default for SyllableMastery {
    fn default() -> Self {
        Self {
            box_level: 1,
            seen: 0,
            correct: 0,
            last_lesson: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub calm_mode: bool,
    #[serde(default = "default_text_scale")]
    pub text_scale: f32,
}

fn default_volume() -> f32 {
    0.8
}

fn default_text_scale() -> f32 {
    1.0
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: default_volume(),
            reduce_motion: false,
            calm_mode: false,
            text_scale: default_text_scale(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub lesson_counter: u32,
    #[serde(default)]
    pub modules: BTreeMap<String, ModuleProgress>,
    #[serde(default)]
    pub syllables: BTreeMap<String, SyllableMastery>,
    #[serde(default)]
    pub stickers: Vec<String>,
    #[serde(default)]
    pub last_export_at: Option<String>,
}

impl Profile {
    pub fn new(
        id: impl Into<String>,
        display_name: impl Into<String>,
        avatar: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            avatar: avatar.into(),
            settings: Settings::default(),
            lesson_counter: 0,
            modules: BTreeMap::new(),
            syllables: BTreeMap::new(),
            stickers: Vec::new(),
            last_export_at: None,
        }
    }

    /// Estado efectivo de un módulo según el progreso y los desbloqueos manuales.
    pub fn module_status(
        &self,
        module_id: &str,
        order: u32,
        previous_completed: bool,
    ) -> ModuleStatus {
        if let Some(progress) = self.modules.get(module_id)
            && (progress.status == ModuleStatus::Completed || progress.unlocked)
        {
            return progress.status;
        }
        if order == 0 || previous_completed {
            self.modules
                .get(module_id)
                .map(|p| p.status)
                .unwrap_or(ModuleStatus::Available)
        } else {
            ModuleStatus::Locked
        }
    }

    pub fn add_sticker(&mut self, word_id: &str) {
        if !self.stickers.iter().any(|s| s == word_id) {
            self.stickers.push(word_id.to_string());
        }
    }
}

/// Datos completos que se persisten en IndexedDB y se exportan como JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistedData {
    pub schema_version: u32,
    pub app_version: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub active_profile: Option<String>,
    #[serde(default)]
    pub profiles: Vec<Profile>,
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            schema_version: PROGRESS_SCHEMA_VERSION,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            updated_at: String::new(),
            active_profile: None,
            profiles: Vec::new(),
        }
    }
}

impl PersistedData {
    pub fn active(&self) -> Option<&Profile> {
        self.active_profile
            .as_ref()
            .and_then(|id| self.profiles.iter().find(|p| &p.id == id))
    }

    pub fn active_mut(&mut self) -> Option<&mut Profile> {
        let id = self.active_profile.clone()?;
        self.profiles.iter_mut().find(|p| p.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_sane() {
        let s = Settings::default();
        assert!((s.volume - 0.8).abs() < f32::EPSILON);
        assert!((s.text_scale - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn module_locking_respects_previous_module() {
        let profile = Profile::new("p1", "Sofía", "gato");
        assert_eq!(
            profile.module_status("m00", 0, false),
            ModuleStatus::Available
        );
        assert_eq!(profile.module_status("m01", 1, false), ModuleStatus::Locked);
        assert_eq!(
            profile.module_status("m01", 1, true),
            ModuleStatus::Available
        );
    }

    #[test]
    fn manual_unlock_opens_a_module() {
        let mut profile = Profile::new("p1", "Mateo", "leon");
        profile.modules.insert(
            "m02".into(),
            ModuleProgress {
                unlocked: true,
                ..Default::default()
            },
        );
        assert_eq!(
            profile.module_status("m02", 2, false),
            ModuleStatus::Available
        );
    }

    #[test]
    fn stickers_are_not_duplicated() {
        let mut profile = Profile::new("p1", "Sofía", "gato");
        profile.add_sticker("mesa");
        profile.add_sticker("mesa");
        assert_eq!(profile.stickers, vec!["mesa"]);
    }
}
