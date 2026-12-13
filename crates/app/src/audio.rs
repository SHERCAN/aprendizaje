//! Motor de audio: voz, clips pregrabados y efectos breves.
//!
//! En el MVP no hay grabaciones todavía, así que se usa `SpeechSynthesis` como
//! respaldo. Cuando exista un `audio.file` en el currículo se intenta reproducir
//! el clip; si falla, se vuelve a la voz del sistema. Esto permite integrar el
//! audio humano sin cambiar la app.
//!
//! La voz se elige siempre en español. Nunca se deja que una voz inglesa lea
//! palabras en español: si el dispositivo no tiene ninguna voz española, la app
//! prefiere el silencio y avisa en la zona adulta. En Chromium la lista de voces
//! llega de forma asíncrona, así que si aún está vacía se espera al evento
//! `voiceschanged` y se repite la pronunciación pendiente.
//!
//! El motor vive en un `thread_local` porque los objetos de audio del navegador
//! no son `Send`/`Sync`; el contexto de Leptos sí debe serlo.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AudioContext, HtmlAudioElement, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice,
};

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

    /// Pronunciación más lenta para el modelado inicial.
    pub fn say_slow(&self, text: &str) {
        self.speak(text, 0.72);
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

    /// Intenta reproducir un clip; si no existe o falla, habla el texto.
    pub fn play_clip(&self, file: Option<&str>, text: &str) {
        if let Some(file) = file
            && let Ok(audio) = HtmlAudioElement::new_with_src(file)
        {
            audio.set_volume(self.inner.volume.get() as f64);
            let engine = self.clone();
            let fallback = text.to_string();
            let on_error = Closure::<dyn FnMut()>::new(move || {
                engine.speak(&fallback, 0.9);
            });
            audio.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            on_error.forget();
            if audio.play().is_ok() {
                return;
            }
        }
        self.speak(text, 0.9);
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
            "Voz del sistema: {name}. Se usa como respaldo mientras llegan las grabaciones."
        ),
        VoiceStatus::Pending => {
            "El navegador aún está cargando las voces; la pronunciación puede tardar unos segundos."
                .to_string()
        }
        VoiceStatus::NoSpanish => {
            "Este dispositivo no tiene una voz en español instalada. La app no usará una voz en \
             inglés; puedes añadir una voz española en los ajustes del sistema."
                .to_string()
        }
        VoiceStatus::Unsupported => {
            "Este navegador no ofrece voz sintética; se usarán los sonidos de la app.".to_string()
        }
    }
}
