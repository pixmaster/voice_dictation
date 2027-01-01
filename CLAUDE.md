# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Dictation into any program: record, recognize on the device, insert the text into the active field. Setup, build requirements and limitations are in [README.md](README.md).

`thinking_data/` holds what the code does not show. Read it before changing behavior, and keep it up to date without being reminded: correct entries in place, do not add history.

- [thinking_data/DECISIONS.md](thinking_data/DECISIONS.md): decisions with their reasons, and measurements.
- [thinking_data/TASKS.md](thinking_data/TASKS.md): open tasks, questions for the author, and what was decided against.
- `thinking_data/scripts/`: checks and other working scripts. The purpose and the command are at the top of each one.

Write documentation and comments in English. Everything the user sees is translated, see "Interface language"; what only a developer sees (panics, `eprintln!` about internal failures, tests) is in English.

## Commands

```bash
npm start                # the widget: cargo run --release -p stt-app
npm run build            # Windows: voice-dictation.exe and stt.exe
npm run build:linux      # through WSL, an archive; on Linux itself: bash scripts/build-linux.sh
npm run build:android    # signed APK; needs ANDROID_HOME or android/local.properties, and the key password there
npm run release          # empties release/, all three in turn, from Windows, then a commit and the tag v<version>
npm run set:app          # Windows: installs the latest exe from release/ for the current user and adds it to startup
npm test
npm run lint             # clippy with -D warnings, cargo fmt --check and licenses -- --check
npm run licenses         # rebuilds THIRD-PARTY-LICENSES.txt; run after changing dependencies or updating tinyasr
cargo test --release -p stt-app hotkey::tests::accepts_only_safe_combinations   # a single test
cargo test --release -p stt-app -- --ignored                                    # the test that needs a microphone
cargo run --release -p stt-cli -- -l ru recording.wav                           # check recognition without the UI
```

- The three builds put their results in `release/`, with the version in the file name. `target/release/` is cargo's own folder: `npm start` and the test build use it.
- The version is in `package.json`. `.githooks/pre-commit` runs `scripts/bump-version.mjs`, which raises the patch number on every commit and copies the version to `Cargo.toml` and `Cargo.lock`; Gradle reads `package.json` itself. Do not raise it by hand, except for minor and major. `scripts/release.mjs` raises it the same way before the build, and the hook keeps it.
- A running `voice-dictation.exe` blocks its own rebuild: close the program first.
- Builds do not show warnings (`.cargo/config.toml`), because tinyasr has its own; check our code with `npm run lint`.
- The `ui/` folder is embedded into the exe, so changes to HTML, CSS or JS need a rebuild.
- Code under `cfg(target_os = "linux")` and `cfg(target_os = "android")` is not compiled on Windows, so `npm run lint` does not see it. After changing it, run clippy in WSL (with its own `CARGO_TARGET_DIR`, as in `scripts/build-linux.sh`) or `npm run build:android`.

## Architecture

`tinyasr/` is a third-party repository with its own history: it is listed in `.gitignore`, excluded from the workspace and used as a path dependency. Do not edit it; update it with `git -C tinyasr pull`.

Crates in `crates/`:

- `stt-core`: shared by all platforms. `audio` decodes sound and converts it to 16 kHz mono; `Engine` detects the language and recognizes speech; `embedded` holds the model files, built into every program through `include_bytes!`, and the list of languages for each model.
- `stt-cli`: the `stt` program for files.
- `stt-app`: the Tauri 2 widget for Windows and Linux; the program it builds is called `voice-dictation`.
- `stt-android`: a JNI wrapper around `stt-core`. The Kotlin app itself is in `android/`; Gradle calls cargo through the `CargoBuild` task.

tinyasr recognizes exactly one language at a time. Russian, English and Ukrainian share one model, Slovak has another. `Engine` loads each model on first use and keeps it; `Engine::prepare` loads it in advance, while the person is speaking. Auto-detection confuses Russian and Ukrainian, so the default is the system language (English if the model does not know it), not `auto`. Only the `stt` program defaults to `auto`.

To add a language of speech: `embedded::MODELS` (and `embedded::file` for a new model), `langs()` in `stt-app/src/main.rs`, `Prefs.LANGS` on Android. Measure it, and the others with auto-detection, with `measure-accuracy.mjs`.

### Interface language

`stt_core::i18n` holds the current language, one per process: `Lang::system()` finds the system one and falls back to English. Do not confuse it with the language of speech (`Settings::lang`).

- The texts are in `src/text/<code>.rs` (`en`, `ru`, `sk`) of `stt-core`, `stt-cli` and `stt-app`. They fill the same struct `Text`, so a missing translation does not compile. Messages with values are functions: `(text().hotkey_busy)(keys)`.
- The pages in `ui/` get their texts from `Text::ui` through the command `ui_text`: `i18n.js` puts them into `t` and into elements with `data-i18n`.
- On Android the texts are in `res/values` (English, the default), `res/values-ru` and `res/values-sk`. In code use `text(R.string.x)`, not `getString`: services outlive a change of the language.
- To add a language: a variant in `Lang`, a file in each `text/` folder (the compiler lists the places), `res/values-<code>` and an entry in `UiLang.LANGS`.

### Widget (`stt-app`)

The button (`toggle`) and the hotkey send a `dictation::Command` into a channel. A single worker thread owns the `Engine` and the microphone and takes the command through recording, recognition, clipboard and pasting. Windows receive the events `state`, `level` and `settings`.

- **Focus.** The button window is `focusable: false`: the cursor stays in the user's field, so that is where `Ctrl+V` goes. Any change that makes the window take focus breaks pasting.
- **Inserting.** `paste::deliver` pastes through the clipboard or, with `Settings::clipboard` off, types the text. Both first wait until Ctrl, Alt, Shift and Win are released, otherwise a different combination would be sent.
- **Typing in X11** (`paste/linux.rs`) lends the characters to keys that have no symbol, two per key. Programs look the symbol up late, so it must stay for a while after the key press.
- **Hotkey modes.** Normal: a press sends `Toggle`. Hold (`hotkey_hold`): a press sends `Start`, a release sends `Stop`. On Windows, `hotkey/repeats.rs` installs a keyboard hook during the hold and swallows auto-repeat; without it, the letter of the combination is typed into the field when Ctrl or Alt is released first. X11 does not need this.
- **Settings** are changed only through `prefs::update`, which saves the file and updates the menu and windows. Do not hold the settings mutex while the menu is being updated: that update waits for the main thread.
- **The settings window** is created in a separate thread. Creating it inside a menu handler hangs WebView2.
- **Sizes** in `ui/style.css` are in `vmin`: Windows text scaling changes the pixel size inside the WebView.
- **Linux.** `main` sets `GDK_BACKEND=x11`: staying on top, the hotkey and pasting (XTest) are only available in X11. There is one clipboard object for the whole run, because the program itself serves the text to other programs.

### Android

- `VoiceInput`: an input method (IME). It starts recording on its own, inserts the text and returns to the previous keyboard.
- `FloatingButton`: an accessibility service with a button above other apps. While recording it becomes a foreground service of type `microphone`; it inserts text through the clipboard and `ACTION_PASTE` or, on Android 13 and newer, through the service's own input connection. That connection appears when a field is opened while the service is already running.
- Shared recording and recognition are in `Dictation`, calls into Rust in `Stt`.
- `release/` gets only the release APK, for phones. The debug APK, with x86_64 for the emulator, is built with `gradlew assembleDebug` and stays in `android/app/build/`.
- The internet permission is absent on purpose. AndroidX and Compose are not used.

## Testing the interface

The program uses the mouse, focus, clipboard and microphone of whoever is at the computer, so test it without touching them. There are ready checks in `thinking_data/scripts/`; extend them instead of writing new ones:

- `check-widget.mjs`: the widget on Windows, through CDP. Needs the test build below.
- `check-linux.sh`: the widget on Linux under Xvfb, also through WSL.
- `check-android.mjs`: the app in its own emulator without a window.
- `measure-accuracy.mjs`: WER and CER for every language of speech.

The test build:

```bash
TAURI_CONFIG='{"identifier":"io.github.pixmaster.voicedictation.test"}' cargo build --release -p stt-app --features fake-mic
```

The separate `identifier` gives the copy its own settings and lets it run next to the main program. With `fake-mic`, these variables apply:

- `STT_FAKE_MIC=file.wav`: use this sound instead of the microphone. With silence, the cycle ends with "no speech recognized" and never reaches the clipboard.
- `STT_PASTE_HWND=0`: do not paste into any window (Windows).
- `STT_OPEN_SETTINGS=1`: open the settings window at startup.

On Windows, drive the interface through CDP: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333`. The button listens for `pointerdown`, so click it with `Input.dispatchMouseEvent`: it ignores a scripted `click()`. On Linux, real key presses and pasting can be tested in full under Xvfb with openbox and xdotool.

The test build replaces only the program in `target/release/`; `release/` keeps the normal version, and `npm start` rebuilds it by itself. On Android, the debug build takes its sound from `files/fake_mic.f32` (16 kHz, mono, f32) if that file exists.
