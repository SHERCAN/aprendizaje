//! `curriculum-lint`: valida la progresión pedagógica del currículo.
//!
//! Uso:
//! ```text
//! cargo run -p curriculum-lint -- assets/curriculum/es-419
//! ```
//!
//! Un error bloquea la publicación en CI; un aviso se muestra pero no bloquea.

use lectura_domain::models::{ModuleFile, Word};
use lectura_domain::text::{letters, normalize, syllables_match, words};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Default)]
struct Report {
    errors: Vec<String>,
    warnings: Vec<String>,
    checked_files: usize,
    checked_words: usize,
}

impl Report {
    fn error(&mut self, msg: impl Into<String>) {
        self.errors.push(msg.into());
    }

    fn warn(&mut self, msg: impl Into<String>) {
        self.warnings.push(msg.into());
    }

    fn print(&self) {
        for warning in &self.warnings {
            println!("AVISO  {warning}");
        }
        for error in &self.errors {
            println!("ERROR  {error}");
        }
        println!();
        println!(
            "{} archivos, {} palabras revisadas: {} error(es), {} aviso(s).",
            self.checked_files,
            self.checked_words,
            self.errors.len(),
            self.warnings.len()
        );
    }
}

struct Ctx {
    assets_root: PathBuf,
    available_graphemes: BTreeSet<char>,
    available_syllables: BTreeSet<String>,
    sight_words: BTreeSet<String>,
    seen_words: BTreeSet<String>,
    previous_new: BTreeSet<char>,
    locale: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(dir) = args.get(1) else {
        eprintln!("Uso: curriculum-lint <ruta-al-paquete-de-contenido>");
        eprintln!("Ejemplo: curriculum-lint assets/curriculum/es-419");
        return ExitCode::from(2);
    };

    let curriculum_dir = Path::new(dir);
    match run(curriculum_dir) {
        Ok(report) => {
            report.print();
            if report.errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("No se pudo validar el currículo: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(curriculum_dir: &Path) -> Result<Report, String> {
    let assets_root = curriculum_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| format!("ruta inesperada: {}", curriculum_dir.display()))?
        .to_path_buf();

    let mut report = Report::default();
    let module_files = load_modules(curriculum_dir, &mut report)?;

    let locale = module_files
        .first()
        .map(|m| m.locale.clone())
        .unwrap_or_default();

    let mut ctx = Ctx {
        assets_root,
        available_graphemes: BTreeSet::new(),
        available_syllables: BTreeSet::new(),
        sight_words: BTreeSet::new(),
        seen_words: BTreeSet::new(),
        previous_new: BTreeSet::new(),
        locale,
    };

    let mut expected_order = 0u32;
    let mut ids = BTreeSet::new();

    for module_file in &module_files {
        let module = &module_file.module;
        report.checked_files += 1;

        if !ids.insert(module.id.clone()) {
            report.error(format!("R0: id de módulo duplicado '{}'", module.id));
        }
        if module.order != expected_order {
            report.warn(format!(
                "R0: '{}' tiene order {} y se esperaba {} (¿falta un módulo?)",
                module.id, module.order, expected_order
            ));
        }
        expected_order = module.order + 1;

        if module_file.schema_version != lectura_domain::models::CURRICULUM_SCHEMA_VERSION {
            report.error(format!(
                "R0: '{}' usa schema_version {} (esperado {})",
                module.id,
                module_file.schema_version,
                lectura_domain::models::CURRICULUM_SCHEMA_VERSION
            ));
        }
        if module_file.locale != ctx.locale {
            report.warn(format!(
                "R0: '{}' declara locale '{}' distinto de '{}'",
                module.id, module_file.locale, ctx.locale
            ));
        }

        // R2: máximo tres consonantes nuevas por módulo.
        let new_set: BTreeSet<char> = module
            .new_graphemes
            .iter()
            .flat_map(|g| letters(g))
            .collect();
        let new_consonants: Vec<&str> = module
            .new_graphemes
            .iter()
            .filter(|g| {
                let normalized = normalize(g);
                normalized
                    .chars()
                    .next()
                    .map(|c| !is_vowel(c))
                    .unwrap_or(false)
            })
            .map(String::as_str)
            .collect();
        if new_consonants.len() > 3 {
            report.error(format!(
                "R2: '{}' introduce {} consonantes nuevas (máximo 3): {:?}",
                module.id,
                new_consonants.len(),
                new_consonants
            ));
        }

        // R10: pares visualmente confundibles en módulos consecutivos.
        for (a, b) in [('b', 'd'), ('p', 'q'), ('b', 'p'), ('q', 'd')] {
            let in_current = new_set.contains(&a) && new_set.contains(&b);
            let across = (ctx.previous_new.contains(&a) && new_set.contains(&b))
                || (ctx.previous_new.contains(&b) && new_set.contains(&a));
            if in_current || across {
                report.warn(format!(
                    "R10: '{}' introduce '{a}' y '{b}' en módulos consecutivos; separarlos si es posible",
                    module.id
                ));
            }
        }

        for grapheme in &module.new_graphemes {
            for c in letters(grapheme) {
                ctx.available_graphemes.insert(c);
            }
        }
        for syllable in &module.syllables {
            ctx.available_syllables.insert(normalize(syllable));
        }

        let mut module_word_ids = BTreeSet::new();

        for word in &module.words {
            report.checked_words += 1;
            module_word_ids.insert(word.id.clone());

            validate_word(word, module_file, &module.id, &ctx, &mut report);
        }

        for pseudoword in &module.pseudowords {
            if !syllables_match(&pseudoword.text, &pseudoword.syllables) {
                report.error(format!(
                    "R5: '{}' pseudopalabra '{}' no coincide con sus sílabas",
                    module.id, pseudoword.text
                ));
            }
            for syllable in &pseudoword.syllables {
                if !ctx.available_syllables.contains(&normalize(syllable)) {
                    report.error(format!(
                        "R3: '{}' pseudopalabra '{}' usa sílaba no enseñada '{}'",
                        module.id, pseudoword.text, syllable
                    ));
                }
            }
        }

        for distractor in module.words.iter().flat_map(|w| w.image_distractors.iter()) {
            if !module_word_ids.contains(&distractor.word) {
                report.error(format!(
                    "R6: '{}' referencia un distractor visual inexistente en el módulo: '{}'",
                    module.id, distractor.word
                ));
            }
        }

        // R4 + palabras de vista.
        for sight in &module.sight_words {
            let key = normalize(sight);
            if module
                .words
                .iter()
                .any(|w| normalize(&w.text) == key && w.decodable)
            {
                report.error(format!(
                    "R4: '{}' declara '{}' como palabra de vista y también como palabra decodificable",
                    module.id, sight
                ));
            }
            ctx.sight_words.insert(key);
        }

        // R8: frases decodificables.
        for sentence in &module.sentences {
            for raw_word in words(&sentence.text) {
                let normalized = normalize(&raw_word);
                let allowed = ctx.sight_words.contains(&normalized)
                    || normalized
                        .chars()
                        .all(|c| is_vowel(c) || ctx.available_graphemes.contains(&c));
                if !allowed {
                    report.error(format!(
                        "R8: '{}' usa '{}' en '{}' antes de enseñar sus grafemas",
                        module.id, raw_word, sentence.text
                    ));
                }
            }

            let declared: Vec<String> = sentence.words.iter().map(|w| normalize(w)).collect();
            let found: Vec<String> = words(&sentence.text).iter().map(|w| normalize(w)).collect();
            if declared != found {
                report.warn(format!(
                    "R8: '{}' la lista de palabras de '{}' no coincide con el texto",
                    module.id, sentence.id
                ));
            }
        }

        // R9: palabras repetidas entre módulos.
        for word in &module.words {
            let key = normalize(&word.text);
            if ctx.seen_words.contains(&key) && !word.review {
                report.warn(format!(
                    "R9: '{}' repite la palabra '{}' sin marcarla como review",
                    module.id, word.text
                ));
            }
            ctx.seen_words.insert(key);
        }

        // R12: vocabulario compatible con la variante declarada.
        if ctx.locale.starts_with("es-419") {
            const SPAIN_REGIONALISMS: &[&str] = &[
                "ordenador",
                "coche",
                "balon",
                "zumo",
                "patata",
                "movil",
                "boligrafo",
                "nevera",
                "autobus",
                "camarero",
            ];
            for word in &module.words {
                let key = normalize(&word.text);
                if SPAIN_REGIONALISMS.contains(&key.as_str()) {
                    report.warn(format!(
                        "R12: '{}' usa '{}', regionalismo de es-ES para un paquete es-419",
                        module.id, word.text
                    ));
                }
            }
        }

        for syllable in &module.syllables {
            ctx.available_syllables.insert(normalize(syllable));
        }
        ctx.previous_new = new_set;
    }

    Ok(report)
}

fn validate_word(
    word: &Word,
    module_file: &ModuleFile,
    module_id: &str,
    ctx: &Ctx,
    report: &mut Report,
) {
    // R5: las sílabas concatenadas reproducen el texto.
    if !syllables_match(&word.text, &word.syllables) {
        report.error(format!(
            "R5: '{}' la palabra '{}' no coincide con sus sílabas {:?}",
            module_id, word.text, word.syllables
        ));
    }

    // R6 + R11: recursos existentes, texto alternativo y licencia.
    if word.image.is_empty() {
        report.error(format!(
            "R6: '{}' la palabra '{}' no declara ilustración",
            module_id, word.text
        ));
    } else if !ctx.assets_root.join(&word.image).is_file() {
        report.error(format!(
            "R6: '{}' falta la ilustración '{}' de '{}'",
            module_id, word.image, word.text
        ));
    }

    if word.image_alt.trim().is_empty() {
        report.error(format!(
            "R11: '{}' la ilustración de '{}' no tiene texto alternativo",
            module_id, word.text
        ));
    }

    let has_license = word.image_license.is_some() || module_file.illustration_license.is_some();
    if !has_license {
        report.error(format!(
            "R11: '{}' la ilustración de '{}' no declara licencia",
            module_id, word.text
        ));
    }

    if let Some(audio) = &word.audio
        && !ctx.assets_root.join(&audio.file).is_file()
    {
        report.error(format!(
            "R6: '{}' falta el audio '{}' de '{}'",
            module_id, audio.file, word.text
        ));
    }

    if !word.decodable {
        return;
    }

    // R1: solo grafemas ya introducidos.
    let unknown: Vec<char> = letters(&word.text)
        .into_iter()
        .filter(|c| !is_vowel(*c) && !ctx.available_graphemes.contains(c))
        .collect();
    if !unknown.is_empty() {
        report.error(format!(
            "R1: '{}' la palabra '{}' usa grafemas no enseñados: {:?}",
            module_id,
            word.text,
            unknown.iter().collect::<String>()
        ));
    }

    // R3: solo sílabas del inventario acumulado.
    for syllable in &word.syllables {
        if !ctx.available_syllables.contains(&normalize(syllable)) {
            report.error(format!(
                "R3: '{}' la palabra '{}' usa la sílaba no enseñada '{}'",
                module_id, word.text, syllable
            ));
        }
    }

    // R7: distractores suficientes.
    if word.syllable_distractors.is_empty() {
        report.error(format!(
            "R7: '{}' la palabra '{}' no tiene distractores silábicos",
            module_id, word.text
        ));
    }
    if word.image_distractors.is_empty() {
        report.error(format!(
            "R7: '{}' la palabra '{}' no tiene distractores visuales",
            module_id, word.text
        ));
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn load_modules(dir: &Path, report: &mut Report) -> Result<Vec<ModuleFile>, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("no se pudo leer '{}': {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    files.sort();

    if files.is_empty() {
        return Err(format!("no hay archivos JSON en '{}'", dir.display()));
    }

    let mut modules = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(&file)
            .map_err(|e| format!("no se pudo leer '{}': {e}", file.display()))?;
        match serde_json::from_str::<ModuleFile>(&source) {
            Ok(module) => modules.push(module),
            Err(e) => report.error(format!(
                "R0: '{}' no es un módulo válido: {e}",
                file.display()
            )),
        }
    }

    modules.sort_by_key(|m| m.module.order);
    Ok(modules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_curriculum_passes_without_errors() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/curriculum/es-419");
        let report = run(&dir).expect("se pudo validar el currículo");
        assert!(
            report.errors.is_empty(),
            "errores de currículo:\n{}",
            report.errors.join("\n")
        );
        assert_eq!(report.checked_files, 3);
    }
}
