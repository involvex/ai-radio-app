# AI Radio

A cross-platform desktop/mobile application that generates short, conversational radio-style audio content from topics or web links. Features both cloud LLM providers and fully offline on-device AI via llama.cpp.

![Terminal aesthetic with green text on black background](app-icon.svg)

## Features

- **Radio Script Generation** - Transform any topic or URL into a natural-sounding radio script
- **On-Device AI** - Desktop uses llama.cpp GGUF models; Android uses MediaPipe `.task` models (fully offline, no API key required)
- **Cloud LLM Providers** - Kilo Gateway, OpenCode AI, Google Gemini (optional)
- **Text-to-Speech** - Microsoft Edge TTS with high-quality neural voices
- **Multiple Styles** - Tech, casual, academic, entertaining, news, podcast modes
- **Quality Settings** - Short (30s), normal (90s), long (3min), chill (4min)
- **Episode History** - Persistent storage via IndexedDB
- **System Tray** - Minimize to tray on desktop
- **Cross-Platform** - Windows, Android (via Tauri v2)

## Quick Start

### Prerequisites

- [Bun](https://bun.sh) >= 1.3.0
- [Rust](https://rustup.rs) (for Tauri build)
- [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/)

### Development

```bash
# Install dependencies
bun install

# Start Vite dev server (frontend only)
bun run dev

# Start Tauri development mode (full app with hot reload)
bun run tauri dev
```

### Building

```bash
# Build frontend for production
bun run build

# Build Tauri app for release
bun run tauri build

# Pre-release check (format + lint + typecheck)
bun run check
```

### Platform-Specific Builds

```bash
# Windows
bun run tauri build --target x86_64-pc-windows-msvc

# Android (requires Android SDK)
bun run tauri build --target arm64-v8a-linux-android
```

## On-Device AI (Local LLM)

AI Radio can generate radio scripts fully offline. Desktop and Android use different local runtimes.

### Desktop (Windows): llama.cpp

1. The Windows build packages `llama-server` and its DLLs under `binaries/`
2. GGUF models are downloaded to the app data directory
3. Select a model in **Settings**, then press **START** so the local server listens on port 8080
4. Script generation uses the running sidecar; no API key is required

### Android: MediaPipe

1. Local inference runs in the WebView through MediaPipe and WebGPU
2. Download a `.task` model in **Settings**, or import a custom `.task` file/URL
3. Models are cached in the WebView Cache API after the first download
4. If WebGPU or the model is unavailable, generation falls back to the offline template script

### Getting Started with Local AI

1. Open AI Radio and go to **Settings**
2. Select **"Local LLM (Offline)"** as the AI provider
3. Desktop: download or pick a `.gguf` file, then press **START**
4. Android: download or pick a `.task` file and wait until status is **READY**

### Recommended Desktop Models

| Model        | Size | RAM Required | Quality                    |
| ------------ | ---- | ------------ | -------------------------- |
| Gemma 3 1B   | 1B   | ~2 GB        | Recommended, good German   |
| Qwen3 1.7B   | 1.7B | ~2 GB        | Strong multilingual        |
| Llama 3.2 3B | 3B   | ~4 GB        | Highest quality of the set |

### Recommended Android Models

| Model           | Format  | Size    | Quality                  |
| --------------- | ------- | ------- | ------------------------ |
| Gemma 3 270M    | `.task` | ~350 MB | Smallest, weaker devices |
| Gemma 3 1B int4 | `.task` | ~700 MB | Recommended              |
| Gemma 3 1B int8 | `.task` | ~1 GB   | Higher quality           |

Desktop models are stored in:

- **Windows**: `%APPDATA%\com.airoadio.desktop\models\`
- **Linux**: `~/.local/share/com.airoadio.desktop/models/`

### Model Sources

- Desktop GGUF: [Hugging Face - GGUF](https://huggingface.co/models?sort=trending&search=gguf)
- Android `.task`: [litert-community/Gemma3-1B-IT](https://huggingface.co/litert-community/Gemma3-1B-IT) (`*-web.task`)

## Cloud LLM Setup (Optional)

Cloud providers enhance script quality but require API keys. The app works fully offline without them.

### Supported Providers

| Provider          | Registration                             | Free Tier |
| ----------------- | ---------------------------------------- | --------- |
| **Kilo Gateway**  | [kilo.sh](https://kilo.sh)               | Yes       |
| **OpenCode AI**   | [opencode.ai](https://opencode.ai)       | Yes       |
| **Google Gemini** | [AI Studio](https://aistudio.google.com) | Yes       |

### Configuration

1. Get an API key from your chosen provider
2. Open AI Radio **Settings**
3. Select the provider and enter your API key
4. Or set it via environment variable (see below)

## Environment Variables

Copy `.env.example` to `.env` and configure:

```env
# LLM API Keys (optional - app works without these)
VITE_KILO_API_KEY=your_kilo_key
VITE_OPENCODE_API_KEY=your_opencode_key
VITE_GEMINI_API_KEY=your_gemini_key

# Default TTS voice (optional)
# German: de-DE-KillianNeural, de-DE-ConradNeural, de-DE-FreyaNeural, de-DE-KatjaNeural
# English: en-US-GuyNeural, en-US-JennyNeural
VITE_DEFAULT_VOICE=de-DE-KillianNeural

# Edge TTS token (optional, public token included by default)
VITE_EDGE_TTS_TOKEN=6A5AA1D4EAFF4E9FB37E23D68491D6F4
```

## Technologies

### Frontend

| Technology | Version | Purpose                               |
| ---------- | ------- | ------------------------------------- |
| Svelte     | ^5.0.0  | UI framework (runes syntax)           |
| TypeScript | ^5.5.0  | Type safety                           |
| Vite       | ^6.0.0  | Build tool and dev server             |
| Dexie      | ^4.0.10 | IndexedDB wrapper for episode storage |
| cheerio    | ^1.0.0  | HTML parsing                          |

### Desktop/Mobile

| Technology   | Version      | Purpose                      |
| ------------ | ------------ | ---------------------------- |
| Tauri        | ^2.0.0       | Cross-platform app framework |
| Rust         | 2021 edition | Native backend, system tray  |
| llama-server | bundled      | Local LLM inference          |

### LLM/TTS Providers

| Provider      | Endpoint                            | Model/Service            |
| ------------- | ----------------------------------- | ------------------------ |
| Kilo Gateway  | `api.kilo.ai`                       | kilo-auto/free           |
| OpenCode AI   | `opencode.ai`                       | mimo-v2.5-free           |
| Google Gemini | `generativelanguage.googleapis.com` | gemini-flash-lite-latest |
| Edge TTS      | `speech.platform.bing.com`          | Neural voices            |

## Project Structure

```
ai-radio/
├── src/
│   ├── App.svelte              # Main app component
│   ├── main.ts                 # Entry point
│   └── lib/
│       ├── db.ts               # Dexie IndexedDB wrapper
│       ├── edge-tts-client.ts  # Edge TTS WebSocket client
│       ├── local-llm.ts        # Desktop GGUF / Android MediaPipe routing
│       ├── litert-lm.ts        # Android MediaPipe LLM wrapper
│       └── settings.ts         # Settings management + LLM integration
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs              # Tauri commands, cloud LLM integration
│   │   ├── main.rs             # Desktop entry point
│   │   ├── local_llm.rs        # Local LLM server management
│   │   └── model_manager.rs    # GGUF model download/management
│   ├── binaries/               # Bundled llama-server sidecar
│   ├── Cargo.toml              # Rust dependencies
│   └── tauri.conf.json         # Tauri configuration
├── package.json
├── vite.config.ts
├── svelte.config.js
├── .env.example                # Environment variables template
└── README.md
```

## Development Commands

```bash
# Development
bun run dev              # Vite dev server
bun run tauri dev        # Full Tauri dev mode

# Quality
bun run lint             # Run ESLint
bun run lint:fix         # Auto-fix lint issues
bun run typecheck        # TypeScript checking
bun run format           # Prettier formatting
bun run check            # Format + lint:fix + typecheck

# Build
bun run build            # Build frontend
bun run tauri build      # Build Tauri app
bun run prebuild         # Prebuild check
```

## App States

- **OFFLINE** - No API key configured, uses fallback text generator
- **READY** - API configured, waiting for user input
- **GENERATING** - Script being generated via LLM
- **STREAMING** - Audio playback active

## License

MIT
