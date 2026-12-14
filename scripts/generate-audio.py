#!/usr/bin/env python3
"""Genera los audios estáticos del juego con Piper (TTS neuronal libre).

No se ejecuta en tiempo de build de la PWA: se corre una vez y los WAV
resultantes se versionan en `assets/audio/`. Así el juego suena igual en
Windows, Android o iPad, sin depender de la voz instalada en el sistema.

Voz: es_MX-claude-high (Piper, modelo Apache-2.0).
Requisitos: `pip install piper-tts` (o el wheel de piper1-gpl) y el modelo.

Uso:
    python scripts/generate-audio.py --piper C:/ruta/piper.exe
    python scripts/generate-audio.py --piper ... --download
"""

from __future__ import annotations

import argparse
import array
import json
import math
import subprocess
import sys
import tempfile
import urllib.request
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CURRICULUM = ROOT / "assets" / "curriculum" / "es-419"
OUT = ROOT / "assets" / "audio" / "es-419"
VOICE_NAME = "es_MX-claude-high"
VOICE_BASE = "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/es/es_MX/claude/high"
DEFAULT_MODEL_DIR = ROOT / ".tools" / "piper"

PROMPTS = {
    "build_initial": "Arrastra la vocal con la que empieza la palabra.",
    "build_syllables": "Arrastra las sílabas en orden para armar la palabra.",
    "finished": "¡Terminaste el camino! ¡Muy bien!",
}

ACCENTS = str.maketrans(
    "áàäâãéèëêíìïîóòöôõúùüû", "aaaaaeeeeiiiiooooouuuu"
)


def normalize(text: str) -> str:
    """Igual que `lectura_domain::text::normalize`: minúsculas y sin tildes."""
    return text.strip().lower().translate(ACCENTS)


def slug(text: str) -> str:
    cleaned = normalize(text).replace("ñ", "n")
    out = "".join(ch if ch.isalnum() else "-" for ch in cleaned)
    while "--" in out:
        out = out.replace("--", "-")
    return out.strip("-")


def collect() -> tuple[dict[str, str], dict[str, str], dict[str, str]]:
    words: dict[str, str] = {}
    syllables: dict[str, str] = {}

    for path in sorted(CURRICULUM.glob("m*.json")):
        module = json.loads(path.read_text(encoding="utf-8"))["module"]
        for word in module.get("words", []):
            key = normalize(word["text"])
            if key and key not in words:
                words[key] = word["text"]

            pieces = list(word.get("syllables", []))
            pieces += list(word.get("syllable_distractors", []))
            if word.get("initial_sound"):
                pieces.append(word["initial_sound"])
            pieces += ["a", "e", "i", "o", "u"]
            for piece in pieces:
                piece_key = normalize(piece)
                if piece_key and piece_key not in syllables:
                    syllables[piece_key] = piece

    return words, syllables, dict(PROMPTS)


def ensure_voice(model_dir: Path, download: bool) -> Path:
    model = model_dir / f"{VOICE_NAME}.onnx"
    config = model_dir / f"{VOICE_NAME}.onnx.json"
    card = model_dir / "MODEL_CARD"
    if model.exists() and config.exists():
        return model
    if not download:
        sys.exit(
            f"Falta {model}. Pásalo con --model o ejecuta con --download."
        )

    model_dir.mkdir(parents=True, exist_ok=True)
    for name, target in (
        (f"{VOICE_NAME}.onnx", model),
        (f"{VOICE_NAME}.onnx.json", config),
        ("MODEL_CARD", card),
    ):
        print(f"descargando {name}…")
        urllib.request.urlretrieve(f"{VOICE_BASE}/{name}", target)
    return model


def trim_and_normalize(source: Path, target: Path) -> None:
    with wave.open(str(source), "rb") as source_wav:
        channels = source_wav.getnchannels()
        width = source_wav.getsampwidth()
        rate = source_wav.getframerate()
        frames = source_wav.readframes(source_wav.getnframes())

    if width != 2:
        raise SystemExit("Piper debe entregar WAV de 16 bits")
    samples = array.array("h")
    samples.frombytes(frames)
    if sys.byteorder == "big":
        samples.byteswap()
    if channels > 1:
        samples = array.array(
            "h", samples[::channels]
        )

    peak = max((abs(value) for value in samples), default=0)
    if peak == 0:
        raise SystemExit(f"{source} salió en silencio")
    threshold = max(180, int(peak * 0.02))

    first = 0
    last = len(samples) - 1
    while first < len(samples) and abs(samples[first]) < threshold:
        first += 1
    while last > first and abs(samples[last]) < threshold:
        last -= 1

    padding = int(rate * 0.035)
    first = max(0, first - padding)
    last = min(len(samples) - 1, last + padding)
    samples = samples[first : last + 1]

    target_peak = int(32767 * 0.88)
    factor = target_peak / peak
    fade = max(1, int(rate * 0.012))
    total = len(samples)
    normalized = array.array("h", (0 for _ in range(total)))
    for index, value in enumerate(samples):
        value = int(value * factor)
        if index < fade:
            value = int(value * (index / fade))
        elif index > total - fade:
            value = int(value * ((total - index) / fade))
        normalized[index] = max(-32768, min(32767, value))

    target.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(target), "wb") as target_wav:
        target_wav.setnchannels(1)
        target_wav.setsampwidth(2)
        target_wav.setframerate(rate)
        target_wav.writeframes(normalized.tobytes())


def synthesize(piper: str, model: Path, text: str, target: Path, length_scale: float) -> None:
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as temporary:
        temporary_path = Path(temporary.name)
    try:
        result = subprocess.run(
            [
                piper,
                "-m",
                str(model),
                "-f",
                str(temporary_path),
                "--length-scale",
                str(length_scale),
                "--volume",
                "0.92",
            ],
            input=text,
            text=True,
            capture_output=True,
            check=False,
        )
        if result.returncode != 0 or not temporary_path.exists():
            raise SystemExit(f"Piper falló con «{text}»: {result.stderr}")
        trim_and_normalize(temporary_path, target)
    finally:
        temporary_path.unlink(missing_ok=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--piper", default="piper", help="Ejecutable de Piper")
    parser.add_argument(
        "--model",
        type=Path,
        default=DEFAULT_MODEL_DIR / f"{VOICE_NAME}.onnx",
        help="Ruta al .onnx de la voz",
    )
    parser.add_argument("--download", action="store_true")
    parser.add_argument(
        "--length-scale",
        type=float,
        default=1.04,
        help="1.0 = ritmo natural; >1 habla más despacio (palabras y avisos)",
    )
    parser.add_argument(
        "--syllable-length-scale",
        type=float,
        default=1.14,
        help="Ritmo de las sílabas aisladas (un poco más lento para los niños)",
    )
    args = parser.parse_args()

    model = args.model if args.model.exists() else ensure_voice(args.model.parent, args.download)
    words, syllables, prompts = collect()

    manifest = {
        "voice": VOICE_NAME,
        "license": "Apache-2.0",
        "syllables": {},
        "words": {},
        "prompts": {},
    }

    for key, text in sorted(syllables.items()):
        relative = f"audio/es-419/syllables/{slug(text)}.wav"
        synthesize(
            args.piper,
            model,
            text,
            ROOT / "assets" / relative,
            args.syllable_length_scale,
        )
        manifest["syllables"][key] = relative

    for key, text in sorted(words.items()):
        relative = f"audio/es-419/words/{slug(text)}.wav"
        synthesize(
            args.piper,
            model,
            text,
            ROOT / "assets" / relative,
            args.length_scale,
        )
        manifest["words"][key] = relative

    for prompt_id, text in prompts.items():
        relative = f"audio/es-419/prompts/{prompt_id.replace('_', '-')}.wav"
        synthesize(
            args.piper,
            model,
            text,
            ROOT / "assets" / relative,
            args.length_scale,
        )
        manifest["prompts"][prompt_id] = relative

    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    total = sum(1 for _ in OUT.rglob("*.wav"))
    print(
        f"Listo: {len(manifest['syllables'])} sílabas, "
        f"{len(manifest['words'])} palabras, {len(manifest['prompts'])} avisos "
        f"({total} WAV)."
    )


if __name__ == "__main__":
    main()
