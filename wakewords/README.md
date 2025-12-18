# Wakeword Files

This directory should contain the wakeword reference file for hotword detection.

## Creating a Wakeword Reference

To create a wakeword reference for "Ok Garmin, Video speichern":

1. Record 3-8 WAV files saying "Ok Garmin, Video speichern"
   - Format: 16kHz, mono, 16-bit PCM WAV
   - Duration: 1-3 seconds per recording
   - Use different intonations and volumes

2. Use the rustpotter CLI tool to create a wakeword reference:
   ```bash
   cargo install rustpotter-cli
   rustpotter-cli generate-model \
     --model-type reference \
     --name ok_garmin_video_speichern \
     --output wakewords/ok_garmin_video_speichern.rpw \
     recording1.wav recording2.wav recording3.wav ...
   ```

3. The bot will automatically load the wakeword file from:
   - `wakewords/ok_garmin_video_speichern.rpw` (default)
   - Or set `WAKEWORD_PATH` environment variable to a custom path

## Alternative: Recording with rustpotter

You can also use the rustpotter CLI to record samples directly:

```bash
rustpotter-cli record --output recording1.wav --duration 3
```

## Tips for Better Detection

- Record in a quiet environment
- Use a good quality microphone
- Vary your tone and volume slightly
- Record at least 5 samples for best results
- Test and adjust threshold values if needed

For more information, visit: https://github.com/GiviMAD/rustpotter
