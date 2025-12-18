![Clipper](icon.png)

# clipper

Clip-bot that allows you to clip the last 30 seconds of audio in a voicechat using hotword detection. It automatically joins voicechats and saves clips when you say the hotword. Works on multiple servers.

## Features

- **Hotword Detection**: Say "Ok Garmin, Video speichern" (German) to automatically save a clip
- **Automatic Voice Channel Joining**: Bot automatically joins voice channels with users
- **Multi-Server Support**: Works across multiple Discord servers
- **Customizable Clip Duration**: Configure how many seconds of audio to capture

## Setup

### Prerequisites

- Rust and Cargo installed
- Discord Bot Token
- On Linux: `libopus-dev` package (`sudo apt-get install libopus-dev`)

### Installation

1. Create `.cargo` folder in the project root
2. Create `config.toml` inside `.cargo`
3. Add the following configuration, replacing `DISCORD_BOT_TOKEN` with your actual bot token:

```toml
[env]
TOKEN = "DISCORD_BOT_TOKEN"
```

Optional environment variables:
```toml
DURATION = "30000"  # Clip duration in milliseconds (default: 30 seconds)
WAKEWORD_PATH = "wakewords/ok_garmin_video_speichern.rpw"  # Path to wakeword file
CLIPS_CHANNEL = "clips"  # Discord channel name for posting clips (default: "clips")

# Hotword detection tuning (advanced):
HOTWORD_THRESHOLD = "0.5"  # Detection threshold (0.0-1.0, default: 0.5)
HOTWORD_AVG_THRESHOLD = "0.2"  # Average threshold (0.0-1.0, default: 0.2)
HOTWORD_MIN_SCORES = "5"  # Minimum partial detections required (default: 5)
```


4. Go to https://discord.com/developers/applications and create an application
5. Add the bot to your server with appropriate permissions (Voice: Connect, Speak, Use Voice Activity; Text: Send Messages, Attach Files)
6. Create a "#clips" text channel in your Discord server
7. **Create a wakeword file** (see Wakeword Setup section below)
8. Run `cargo run`

### Wakeword Setup

The bot uses hotword detection to trigger clip saving. You need to create a wakeword reference file:

1. Record 3-8 WAV files of yourself saying "Ok Garmin, Video speichern"
   - Format: 16kHz, mono, 16-bit PCM WAV
   - Duration: 1-3 seconds per recording
   - Use different intonations and volumes

2. Install the rustpotter CLI tool:
   ```bash
   cargo install rustpotter-cli
   ```

3. Generate the wakeword reference:
   ```bash
   rustpotter-cli generate-model \
     --model-type reference \
     --name ok_garmin_video_speichern \
     --output wakewords/ok_garmin_video_speichern.rpw \
     recording1.wav recording2.wav recording3.wav ...
   ```

4. The bot will automatically load the wakeword file on startup

For detailed instructions, see [wakewords/README.md](wakewords/README.md)

## Usage

1. Join a voice channel in your Discord server
2. The bot will automatically join the same channel
3. The bot continuously records the last 30 seconds (or your configured duration) of audio
4. Say "Ok Garmin, Video speichern" (the hotword)
5. The bot will save and post the clip to the #clips channel

## Custom Clip Duration

You can adjust the clip duration by adding `DURATION="MS"` to your `.cargo/config.toml`, where MS is the duration in milliseconds. For example, for 60 seconds:

```toml
[env]
DURATION = "60000"
```

## Configuration

When updating the config.toml, remember to rebuild the project since environment variables are pulled from the file by the compiler:

```bash
cargo clean
cargo run
```

## Troubleshooting

- **Bot doesn't detect hotword**: Ensure your wakeword file is properly generated and located at the correct path
- **No audio recorded**: Check that the bot has proper voice permissions in your Discord server
- **Clips not posting**: Ensure a "#clips" text channel exists and the bot has permission to send messages and attach files

## Technical Details

- Uses Rustpotter for open-source, on-device hotword detection (no cloud API required)
- Processes 48kHz stereo audio from Discord voice channels
- Saves clips as 48kHz stereo WAV files

## License

See LICENSE file for details.

