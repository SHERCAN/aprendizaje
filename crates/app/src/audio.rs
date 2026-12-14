//! Motor de audio: clips estáticos, voz del sistema y efectos breves.
//!
//! El juego trae los audios de sílabas, palabras y avisos empaquetados en
//! `assets/audio` (WAV generados con Piper). Así suena igual en Windows,
//! Android o iPad aunque el sistema no tenga una voz en español.
//!
//! `SpeechSynthesis` queda solo como respaldo para contenido nuevo que aún no
//! tenga clip. La voz se elige siempre en español y nunca se deja que una voz
//! inglesa lea palabras en español. En Chromium la lista de voces llega de
//! forma asíncrona, así que si aún está vacía se espera al evento
//! `voiceschanged` y se repite la pronunciación pendiente.
//!
//! Además de la lectura de una palabra completa, el motor sabe reproducir una
//! secuencia de sílabas y avisar por cada una: así la app puede resaltar la
//! sílaba que suena. Ese resaltado es la pista didáctica principal.
//!
//! El motor vive en un `thread_local` porque los objetos de audio del navegador
//! no son `Send`/`Sync`; el contexto de Leptos sí debe serlo.

use serde::Deserialize;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AudioContext, HtmlAudioElement, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice,
};

/// Manifiesto generado por `scripts/generate-audio.py`.
#[derive(Debug, Deserialize)]
struct AudioManifest {
    #[serde(default)]
    syllables: HashMap<String, String>,
    #[serde(default)]
    words: HashMap<String, String>,
    #[serde(default)]
    prompts: HashMap<String, String>,
}

static MANIFEST: OnceLock<AudioManifest> = OnceLock::new();

fn manifest() -> &'static AudioManifest {
    MANIFEST.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/audio/es-419/manifest.json"))
            .expect("manifiesto de audio embebido y válido")
    })
}

fn audio_key(text: &str) -> String {
    lectura_domain::text::normalize(text.trim())
}

fn syllable_path(text: &str) -> Option<&'static str> {
    manifest()
        .syllables
        .get(&audio_key(text))
        .map(String::as_str)
}

fn word_path(text: &str) -> Option<&'static str> {
    manifest().words.get(&audio_key(text)).map(String::as_str)
}

/// Un fragmento del modelado: primero se busca como palabra y luego como
/// sílaba. Así «mamá» usa el clip de palabra y «ma» el de sílaba.
fn part_path(text: &str) -> Option<&'static str> {
    word_path(text).or_else(|| syllable_path(text))
}

fn noop_part() -> Rc<dyn Fn(usize)> {
    Rc::new(|_| {})
}

thread_local! {
    static ENGINE: AudioEngine = AudioEngine::new();
}

/// Acceso al motor de audio de la pestaña actual.
pub fn engine() -> AudioEngine {
    ENGINE.with(|engine| engine.clone())
}

/// Estado de la voz de modelado, para mostrarlo a las personas adultas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceStatus {
    /// El navegador todavía no publicó la lista de voces.
    Pending,
    /// Hay una voz en español disponible; se incluye su nombre.
    Ready(String),
    /// El navegador no ofrece síntesis de voz.
    Unsupported,
    /// Hay voces instaladas, pero ninguna en español.
    NoSpanish,
}

#[derive(Clone)]
pub struct AudioEngine {
    inner: Rc<Inner>,
}

struct Inner {
    ctx: RefCell<Option<AudioContext>>,
    volume: Cell<f32>,
    voice: RefCell<Option<SpeechSynthesisVoice>>,
    pending: RefCell<Option<(String, f32)>>,
    waiting_for_voices: Cell<bool>,
    /// Cambia al interrumpir: las secuencias viejas dejan de avanzar.
    generation: Cell<u32>,
    /// Clip que está sonando, para poder detenerlo al cambiar de paso.
    clip_audio: RefCell<Option<HtmlAudioElement>>,
}

impl AudioEngine {
    fn new() -> Self {
        Self {
            inner: Rc::new(Inner {
                ctx: RefCell::new(None),
                volume: Cell::new(0.8),
                voice: RefCell::new(None),
                pending: RefCell::new(None),
                waiting_for_voices: Cell::new(false),
                generation: Cell::new(0),
                clip_audio: RefCell::new(None),
            }),
        }
    }

    /// Debe llamarse desde un gesto del usuario (primer toque).
    pub fn unlock(&self) {
        if self.inner.ctx.borrow().is_none() {
            if let Ok(ctx) = AudioContext::new() {
                let _ = ctx.resume();
                self.inner.ctx.replace(Some(ctx));
            }
        } else if let Some(ctx) = self.inner.ctx.borrow().as_ref() {
            let _ = ctx.resume();
        }

        if let Some(synth) = self.synth() {
            // Fuerza la carga de voces y aprovecha para elegir la española
            // antes de que el niño toque la primera palabra.
            if synth.get_voices().length() == 0 {
                self.watch_voices(&synth);
            } else {
                self.voice();
            }
        }
    }

    pub fn set_volume(&self, volume: f32) {
        self.inner.volume.set(volume.clamp(0.0, 1.0));
    }

    pub fn say(&self, text: &str) {
        self.speak(text, 0.95);
    }

    /// Pronuncia una palabra: clip estático si existe, voz como respaldo.
    pub fn say_slow(&self, text: &str) {
        match word_path(text) {
            Some(path) => self.play_clip_sequence(vec![path.to_string()], noop_part()),
            None => self.speak(text, 0.7),
        }
    }

    /// Pronuncia una sílaba: clip estático si existe, voz como respaldo.
    pub fn say_syllable(&self, text: &str) {
        match syllable_path(text) {
            Some(path) => self.play_clip_sequence(vec![path.to_string()], noop_part()),
            None => self.speak(text, 0.78),
        }
    }

    /// Reproduce un aviso del juego (`build_initial`, `build_syllables`,
    /// `finished`). Si no hay clip, usa la voz del sistema.
    pub fn say_prompt(&self, id: &str, fallback: &str) {
        match manifest().prompts.get(id) {
            Some(path) => self.play_clip_sequence(vec![path.clone()], noop_part()),
            None => self.say(fallback),
        }
    }

    /// Detiene cualquier audio en curso (clips y voz).
    pub fn stop(&self) {
        self.bump_generation();
        if let Some(audio) = self.inner.clip_audio.borrow().as_ref() {
            let _ = audio.pause();
        }
        if let Some(synth) = self.synth() {
            synth.cancel();
        }
    }

    fn bump_generation(&self) -> u32 {
        let next = self.inner.generation.get().wrapping_add(1);
        self.inner.generation.set(next);
        next
    }

    fn synth(&self) -> Option<SpeechSynthesis> {
        web_sys::window()?.speech_synthesis().ok()
    }

    /// Voz española ya elegida (o la mejor disponible en este momento).
    fn voice(&self) -> Option<SpeechSynthesisVoice> {
        if let Some(voice) = self.inner.voice.borrow().as_ref() {
            return Some(voice.clone());
        }
        let voice = pick_spanish_voice(&self.synth()?)?;
        self.inner.voice.replace(Some(voice.clone()));
        Some(voice)
    }

    /// Escucha la llegada de voces y repite lo que quedó pendiente.
    fn watch_voices(&self, synth: &SpeechSynthesis) {
        if self.inner.waiting_for_voices.replace(true) {
            return;
        }
        let engine = self.clone();
        let callback = Closure::<dyn FnMut()>::new(move || {
            engine.inner.waiting_for_voices.set(false);
            let pending = engine.inner.pending.borrow_mut().take();
            match pending {
                Some((text, rate)) => engine.speak(&text, rate),
                None => {
                    engine.voice();
                }
            }
        });
        synth.set_onvoiceschanged(Some(callback.as_ref().unchecked_ref()));
        // El motor dura toda la vida de la pestaña; el callback también.
        callback.forget();
    }

    fn speak(&self, text: &str, rate: f32) {
        self.bump_generation();
        let Some(synth) = self.synth() else {
            return;
        };

        let voice = self.voice();

        // La lista de voces puede llegar después del primer toque.
        if voice.is_none() && synth.get_voices().length() == 0 {
            self.inner.pending.replace(Some((text.to_string(), rate)));
            self.watch_voices(&synth);
            return;
        }

        // Con voces instaladas pero sin ninguna española no se usa la voz
        // inglesa del sistema: sonaría como inglés leyendo español.
        let Some(voice) = voice else {
            return;
        };

        synth.cancel();
        let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(text) else {
            return;
        };
        // Se usa el idioma real de la voz elegida; `es-419` no existe en todos
        // los motores del sistema y hacía que se eligiera la voz por defecto.
        utterance.set_lang(&voice.lang());
        utterance.set_voice(Some(&voice));
        utterance.set_rate(rate);
        utterance.set_pitch(1.02);
        utterance.set_volume(self.inner.volume.get());

        synth.speak(&utterance);
    }

    /// Reproduce una lista de clips en orden. Avisa con `on_part(0)`,
    /// `on_part(1)`… al empezar cada uno y `on_part(len)` al terminar.
    pub fn play_clip_sequence(&self, paths: Vec<String>, on_part: Rc<dyn Fn(usize)>) {
        let generation = self.bump_generation();
        self.stop_current_audio();
        if let Some(synth) = self.synth() {
            synth.cancel();
        }
        if paths.is_empty() {
            on_part(0);
            return;
        }
        self.play_clip_at(Rc::new(paths), 0, generation, on_part);
    }

    fn stop_current_audio(&self) {
        if let Some(audio) = self.inner.clip_audio.borrow().as_ref() {
            let _ = audio.pause();
        }
        self.inner.clip_audio.replace(None);
    }

    fn play_clip_at(
        &self,
        paths: Rc<Vec<String>>,
        index: usize,
        generation: u32,
        on_part: Rc<dyn Fn(usize)>,
    ) {
        if self.inner.generation.get() != generation {
            return;
        }
        if index >= paths.len() {
            on_part(paths.len());
            self.inner.clip_audio.replace(None);
            return;
        }

        on_part(index);
        let Ok(audio) = HtmlAudioElement::new_with_src(&paths[index]) else {
            self.play_clip_at(paths, index + 1, generation, on_part);
            return;
        };
        audio.set_volume(self.inner.volume.get() as f64);

        let advance = {
            let engine = self.clone();
            let paths_next = paths.clone();
            let on_part_next = on_part.clone();
            Closure::<dyn FnMut()>::new(move || {
                if engine.inner.generation.get() != generation {
                    return;
                }
                // Pausa breve para que las sílabas no se peguen al escuchar.
                let engine_next = engine.clone();
                let paths_next = paths_next.clone();
                let on_part_next = on_part_next.clone();
                leptos::prelude::set_timeout(
                    move || {
                        if engine_next.inner.generation.get() != generation {
                            return;
                        }
                        engine_next.play_clip_at(paths_next, index + 1, generation, on_part_next);
                    },
                    Duration::from_millis(120),
                );
            })
        };
        audio.set_onended(Some(advance.as_ref().unchecked_ref()));
        audio.set_onerror(Some(advance.as_ref().unchecked_ref()));
        advance.forget();

        self.inner.clip_audio.replace(Some(audio.clone()));
        if audio.play().is_err() {
            self.play_clip_at(paths, index + 1, generation, on_part);
        }
    }

    /// Pronuncia una secuencia (sílabas y, opcionalmente, la palabra completa)
    /// avisando al principio de cada pieza: `on_part(0)`, `on_part(1)`… y
    /// `on_part(len)` al terminar, para que la app limpie el resaltado.
    ///
    /// Si hay clips estáticos para todas las piezas, se usan; si no, se cae a
    /// la voz del sistema (o a silencio con la misma cadencia, para no perder
    /// el resaltado cuando el equipo no tiene voz en español).
    pub fn speak_parts(&self, parts: Vec<String>, rate: f32, on_part: Rc<dyn Fn(usize)>) {
        if parts.is_empty() {
            on_part(0);
            return;
        }

        let clip_paths = parts
            .iter()
            .map(|part| part_path(part))
            .collect::<Option<Vec<&'static str>>>();
        if let Some(paths) = clip_paths {
            let paths = paths.into_iter().map(str::to_string).collect();
            self.play_clip_sequence(paths, on_part);
            return;
        }

        let generation = self.bump_generation();
        let Some(synth) = self.synth() else {
            self.silent_parts(parts, generation, on_part);
            return;
        };
        synth.cancel();

        let Some(voice) = self.voice() else {
            self.silent_parts(parts, generation, on_part);
            return;
        };

        self.speak_part_at(synth, voice, Rc::new(parts), rate, on_part, generation, 0);
    }

    fn silent_parts(&self, parts: Vec<String>, generation: u32, on_part: Rc<dyn Fn(usize)>) {
        let parts = Rc::new(parts);
        let engine = self.clone();
        for index in 0..=parts.len() {
            let engine = engine.clone();
            let on_part = on_part.clone();
            let total = parts.len();
            let delay = 560 * index as u64;
            leptos::prelude::set_timeout(
                move || {
                    if engine.inner.generation.get() == generation {
                        on_part(index.min(total));
                    }
                },
                Duration::from_millis(delay),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn speak_part_at(
        &self,
        synth: SpeechSynthesis,
        voice: SpeechSynthesisVoice,
        parts: Rc<Vec<String>>,
        rate: f32,
        on_part: Rc<dyn Fn(usize)>,
        generation: u32,
        index: usize,
    ) {
        if self.inner.generation.get() != generation {
            return;
        }
        if index >= parts.len() {
            on_part(parts.len());
            return;
        }

        on_part(index);
        let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(&parts[index]) else {
            return;
        };
        utterance.set_lang(&voice.lang());
        utterance.set_voice(Some(&voice));
        utterance.set_rate(rate);
        utterance.set_pitch(1.02);
        utterance.set_volume(self.inner.volume.get());

        let advance = {
            let engine = self.clone();
            let synth_next = synth.clone();
            let voice_next = voice.clone();
            let parts_next = parts.clone();
            let on_part_next = on_part.clone();
            Closure::<dyn FnMut()>::new(move || {
                if engine.inner.generation.get() != generation {
                    return;
                }
                // Pausa breve entre sílabas: ayuda a separarlas al escuchar.
                let engine_next = engine.clone();
                let synth_next = synth_next.clone();
                let voice_next = voice_next.clone();
                let parts_next = parts_next.clone();
                let on_part_next = on_part_next.clone();
                leptos::prelude::set_timeout(
                    move || {
                        engine_next.speak_part_at(
                            synth_next,
                            voice_next,
                            parts_next,
                            rate,
                            on_part_next,
                            generation,
                            index + 1,
                        );
                    },
                    Duration::from_millis(150),
                );
            })
        };
        utterance.set_onend(Some(advance.as_ref().unchecked_ref()));
        utterance.set_onerror(Some(advance.as_ref().unchecked_ref()));
        advance.forget();

        synth.speak(&utterance);
    }

    /// Efecto breve de acierto o de reintento amable.
    pub fn chime(&self, success: bool) {
        let (first, second) = if success {
            (523.25, 783.99)
        } else {
            (392.0, 329.63)
        };
        self.tone(first, 0.0, 0.12);
        self.tone(second, 0.12, 0.16);
    }

    fn tone(&self, frequency: f32, start: f64, duration: f64) {
        let ctx_ref = self.inner.ctx.borrow();
        let Some(ctx) = ctx_ref.as_ref() else {
            return;
        };
        let now = ctx.current_time() + start;
        let Ok(oscillator) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };

        oscillator.set_type(web_sys::OscillatorType::Sine);
        oscillator.frequency().set_value(frequency);

        let volume = self.inner.volume.get() * 0.22;
        let param = gain.gain();
        let _ = param.set_value_at_time(0.0001, now);
        let _ = param.linear_ramp_to_value_at_time(volume, now + 0.02);
        let _ = param.exponential_ramp_to_value_at_time(0.0001, now + duration);

        let _ = oscillator.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = oscillator.start_with_when(now);
        let _ = oscillator.stop_with_when(now + duration + 0.05);
    }
}

/// Elige la voz más adecuada entre las que ofrece el navegador: española,
/// instalada en el equipo (funciona sin conexión) y de la variante regional
/// más cercana al público. La decisión vive en el dominio y está probada ahí;
/// aquí solo se traduce entre la API del navegador y sus datos.
fn pick_spanish_voice(synth: &SpeechSynthesis) -> Option<SpeechSynthesisVoice> {
    let voices = synth.get_voices();
    let mut available = Vec::with_capacity(voices.length() as usize);
    let mut handles = Vec::with_capacity(voices.length() as usize);

    for index in 0..voices.length() {
        let Some(voice) = voices.get(index).dyn_into::<SpeechSynthesisVoice>().ok() else {
            continue;
        };
        available.push((voice.lang(), voice.local_service()));
        handles.push(voice);
    }

    lectura_domain::best_spanish_voice(&available).map(|index| handles[index].clone())
}

/// Estado actual de la voz en español para la zona adulta.
pub fn voice_status() -> VoiceStatus {
    let Some(synth) = engine().synth() else {
        return VoiceStatus::Unsupported;
    };
    if synth.get_voices().length() == 0 {
        return VoiceStatus::Pending;
    }
    match pick_spanish_voice(&synth) {
        Some(voice) => VoiceStatus::Ready(voice.name()),
        None => VoiceStatus::NoSpanish,
    }
}

/// Texto breve y honesto sobre la voz disponible, para la zona adulta.
pub fn voice_hint() -> String {
    match voice_status() {
        VoiceStatus::Ready(name) => format!(
            "El juego usa sus propios audios. La voz del sistema ({name}) solo se usa \
             como respaldo para contenido sin clip."
        ),
        VoiceStatus::Pending => {
            "El juego usa sus propios audios. La voz del sistema se está cargando y \
             solo se usará como respaldo para contenido sin clip."
                .to_string()
        }
        VoiceStatus::NoSpanish => {
            "El juego usa sus propios audios, así que funciona igual sin voz instalada. \
             Este dispositivo no tiene una voz en español para el contenido nuevo que aún no \
             tenga clip."
                .to_string()
        }
        VoiceStatus::Unsupported => {
            "El juego usa sus propios audios. Este navegador no ofrece voz sintética \
             para contenido nuevo sin clip."
                .to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_curriculum_sound_has_a_clip() {
        let manifest = manifest();
        for module in lectura_domain::mvp_modules() {
            for word in &module.module.words {
                assert!(
                    manifest.words.contains_key(&audio_key(&word.text)),
                    "falta el audio de la palabra {}",
                    word.text
                );
                for syllable in word
                    .syllables
                    .iter()
                    .chain(word.syllable_distractors.iter())
                {
                    assert!(
                        manifest.syllables.contains_key(&audio_key(syllable)),
                        "falta el audio de la sílaba {syllable}"
                    );
                }
            }
        }
        for id in ["build_initial", "build_syllables", "finished"] {
            assert!(manifest.prompts.contains_key(id), "falta el aviso {id}");
        }
    }

    #[test]
    fn every_manifest_file_exists() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("assets");
        let manifest = manifest();
        for path in manifest
            .syllables
            .values()
            .chain(manifest.words.values())
            .chain(manifest.prompts.values())
        {
            assert!(assets.join(path).exists(), "no existe {path}");
        }
    }
}
