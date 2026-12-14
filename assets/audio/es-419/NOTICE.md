# Audio del juego

Los archivos WAV de `assets/audio/es-419/` se generaron con
[Piper](https://github.com/OHF-Voice/piper1-gpl) (código MIT) usando la voz
**es_MX-claude-high** (español de México, 22 050 Hz).

- Modelo de voz: `es_MX-claude-high`
- Licencia del modelo según su MODEL_CARD: **Apache-2.0**
- Conjunto de datos de entrenamiento:
  <https://huggingface.co/spaces/HirCoir/Piper-TTS-Spanish>
- Piper: <https://github.com/OHF-Voice/piper1-gpl> (MIT)

Los clips se generan una vez y se versionan con el proyecto para que la PWA
funcione sin conexión y sin depender de la voz instalada en el dispositivo.
No se distribuye el modelo `.onnx` (63 MB): solo los WAV resultantes.

Para regenerarlos:

```bash
# requiere piper-tts y descargar la voz una vez
python scripts/generate-audio.py --piper /ruta/a/piper --download
```

El manifiesto `manifest.json` lo escribe ese mismo script.
