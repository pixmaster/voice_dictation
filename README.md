# Voice Dictation

Dictation into any program. Click the red button that floats above your windows, or press a hotkey, and speak: the text appears where your cursor is. Speech is recognized on the device itself, and recordings are never sent anywhere.

Runs on Windows 11, Linux (X11) and Android 12+. Languages: Russian, English, Ukrainian, Slovak. The interface is in English, Russian or Slovak. Recognition is done by the [tinyasr](https://github.com/dkaraush/tinyasr) library.

## Usage

### Windows and Linux

| Action | Result |
| --- | --- |
| Click the button | Start recording; click again to stop and insert the text |
| `Ctrl+Alt+D` | The same from the keyboard, in any program |
| Drag the button | Move it; the position is remembered |
| Right-click the button, or use the tray icon | Language, pasting, settings, exit |

The hotkey has two modes, which you switch in the settings:

- **Press to start, press again to stop**, the default.
- **Hold while speaking**: recording lasts as long as the keys are held. Clicking the button works as usual.

The settings window also lets you choose the microphone, the key combination and the language, and how the text is inserted:

- **Paste into the active field**, on by default. If it is off, the text is only copied to the clipboard.
- **Use the clipboard**, on by default. The text is pasted with `Ctrl+V` and stays in the clipboard. If it is off, the program types the text instead, and the clipboard keeps what you had in it. Paragraphs are then joined into one line, because a typed line break is the Enter key, which sends the message in many chats. If typing fails, the text goes to the clipboard after all, so that it is not lost.
- **Add a space at the end**, off by default. Useful when you dictate in several pieces.

On first launch, the language of speech is the system language, or English if the program cannot recognize it. Automatic detection is also available, but it sometimes confuses Russian and Ukrainian, so it is better to choose the language explicitly.

A single recording lasts at most 10 minutes, after which it stops and is recognized automatically.

The interface uses the system language, or English if there is no translation into it. You can choose another language in the settings, separately from the language of speech.

Settings are stored in `%APPDATA%\io.github.pixmaster.voicedictation\settings.json`, on Linux in `~/.config/io.github.pixmaster.voicedictation/settings.json`.

### Android

There are two modes, both enabled on the app's main screen:

- **Voice input**. A separate keyboard with a single red button. Open it with the keyboard switch key: it starts recording right away, inserts the text and returns to the previous keyboard. The microphone key in Gboard opens Google's voice typing, not this one.
- **Floating button**. Stays above all apps and inserts text into the active field. It needs the accessibility service for that. If Android 13 or newer refuses to enable it, open the app info page for Voice Dictation in the phone settings and allow restricted settings in the ⋮ menu.

On the same screen you can turn on a space at the end of the text. Voice input never uses the clipboard. The floating button does, but on Android 13 and newer you can turn this off; without an input field, the text still goes to the clipboard.

The interface language is chosen on the same screen. The names of both modes in the phone settings always follow the system language.

## Building

Run the commands from the repository root. All builds end up in the `release` folder, with the version in the file name:

| Platform | Command | Output |
| --- | --- | --- |
| Windows | `npm run build` | `voice-dictation_v0.1.0.exe`, the command-line `stt_v0.1.0.exe` and `THIRD-PARTY-LICENSES_v0.1.0.txt` |
| Linux | `npm run build:linux` | `voice-dictation-linux-x86_64_v0.1.0.tar.gz` |
| Android | `npm run build:android` | `voice-dictation-android_v0.1.0.apk` |
| All of them, from Windows | `npm run release` | everything above, a commit and a tag, see [Release](#release) |

npm is only used to store the commands, so `npm install` is not needed. The commands themselves are in [package.json](package.json).

### Version

All platforms share the version from `package.json`. A git hook raises its last number on every commit; turn the hook on once after cloning (it needs Node.js):

```bash
git config core.hooksPath .githooks
```

To raise another number, run `npm version minor --no-git-tag-version` (or `major`) and add `package.json` to the commit: the hook keeps a version that is already higher. The commands for a single platform leave earlier versions in the `release` folder.

### Release

`npm run release` empties the `release` folder, builds all platforms, commits and adds the tag `v<version>`, so that the files, the commit and the tag have the same version:

- If there are changes in the folder, including new files, all of them go into the commit, and the version is raised before the build. On `master` the commit goes to a new branch, `chore/release-<version>`, for a pull request. Merge it with a merge commit: after a squash the tag would not be in `master`.
- If everything is already committed, there is no new commit: the last one is built and tagged.

If a build fails, or files change while it runs, there is no commit and no tag: fix the cause and run the command again. Nothing is pushed; at the end the command shows what to push. The built files are not in git, attach them to the release on GitHub.

### First step: tinyasr and the models

The library lives in the `tinyasr` folder as a separate repository. A full clone is about 2 GB, so download only what is needed, about 110 MB:

```powershell
git clone --filter=blob:none --no-checkout https://github.com/dkaraush/tinyasr.git
git -C tinyasr sparse-checkout set --no-cone '*' '!models/*' '!web/*' models/en-ru-uk.tzf.gz models/pl-cs-sk.tzf.gz models/silero_vad.onnx.gz models/tinylid.bin.gz models/tinypar.tpar.gz
git -C tinyasr checkout main
```

To update it: `git -C tinyasr pull`.

### Windows

You need [Rust](https://rustup.rs) and Visual Studio Build Tools with the "Desktop development with C++" workload.

```powershell
npm start        # build and run
npm run build    # build only
npm run set:app  # install the build for yourself and start it with Windows
```

`npm run set:app` copies the latest `release/voice-dictation*.exe` to `%LOCALAPPDATA%\Programs\voice-dictation\voice-dictation.exe` and, if there is no shortcut yet, adds one to the Startup folder. To update, close the program and run it again after a build. To stop it from starting with Windows, turn it off in Settings → Apps → Startup.

The models are inside the program, so to move it to another computer, copy the `voice-dictation` file alone. `stt` can be copied the same way, but it also needs the Microsoft Visual C++ runtime (`VCRUNTIME140.dll`), which many computers already have.

### Linux

You need Rust and these packages (Ubuntu and Debian names):

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev build-essential pkg-config
```

On Linux itself run `bash scripts/build-linux.sh`; from Windows, `npm run build:linux` does the same through WSL. The archive contains both programs with the models inside them: unpack it and run `voice-dictation`.

The archive works on systems whose glibc is at least as new as the one it was built with. A build made on Ubuntu 26.04 needs glibc 2.43 or newer.

### Android

You need Android SDK 36, NDK `30.0.16248370`, JDK 17 or newer (the one bundled with Android Studio works; point `JAVA_HOME` to it) and the Rust targets:

```bash
rustup target add aarch64-linux-android x86_64-linux-android
```

The SDK path comes from `ANDROID_HOME` or from the file `android/local.properties`. Android Studio creates this file itself; written by hand it looks like this:

```properties
sdk.dir=C\:\\Users\\<name>\\AppData\\Local\\Android\\Sdk
```

`npm run build:android` works on Windows. On Linux, use `cd android && sh gradlew assembleRelease`.

The APK is signed with the key `android/app/release-key.p12` (alias `voice_dictation`). The key and its password are not in the repository: put the file in place and add the password to `android/local.properties`, with every `\` in it doubled:

```properties
release.store.password=...
# only if the key itself has a different password
release.key.password=
```

Without the key or the password the build stops with an error. To try the app without the key, build it with `gradlew assembleDebug`: the result is `android/app/build/outputs/apk/debug/app-debug.apk`.

To install on a connected phone: `adb install -r release/voice-dictation-android_v0.1.0.apk`. The models are already inside the APK. It is about 75 MB; the debug APK is about 150 MB because it also includes the emulator version. The two are signed with different keys, so remove one before installing the other.

### Checks

```bash
npm test          # tests
npm run lint      # clippy, formatting and the list of licenses
npm run format    # fix formatting
```

## Transcribing files

The command-line program `stt` transcribes existing recordings: wav, mp3, m4a, mp4, flac, ogg, opus, mkv, webm.

```powershell
release\stt_v0.1.0.exe -l ru recording.mp3
```

`-l auto` detects the language from the recording, `--words` prints words with timestamps, and `--help` shows the rest. The models for Russian, English, Ukrainian and Slovak are built in. For other languages, name another tinyasr model with `--model`: the program looks for it in `tinyasr/models` relative to the current folder, or in the folder given with `--models-dir`.

## Quality and speed

Measured on 30 FLEURS recordings per language with `node thinking_data/scripts/measure-accuracy.mjs`. WER is the word error rate, CER the character error rate.

| Language | Mode | WER | CER |
| --- | --- | --- | --- |
| Russian | language set | 8.9% | 3.0% |
| Ukrainian | language set | 6.1% | 2.1% |
| Slovak | language set | 4.3% | 1.2% |
| English | auto-detection | 7.3% | 3.4% |
| Russian | auto-detection | 12.2% | 4.1% |
| Ukrainian | auto-detection | 7.3% | 2.6% |
| Slovak | auto-detection | 4.3% | 1.2% |

On a Ryzen 7 8745HS with 4 threads, recognition runs about 100 times faster than real time: a minute of audio takes about 0.6 s. The model loads in 0.3 s at startup.

## Limitations

- **Windows:** text cannot be inserted into programs running as administrator. It stays in the clipboard, but if the clipboard is turned off in the settings, the text is lost: Windows does not report the failure.
- **Linux:** in a Wayland session, pasting only reaches programs running through XWayland. In other programs, paste from the clipboard yourself, and do not turn it off in the settings.

## License

Copyright 2026 Egor Shumov. Licensed under the [Apache License 2.0](LICENSE), the same as tinyasr and its models.

The licenses of the libraries and models built into the programs are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt). Pass this file on together with the programs: the Linux archive and the APK already contain it, and for Windows it is next to the `.exe` files. After changing dependencies or updating tinyasr, regenerate it with `npm run licenses`; `npm run lint` fails if it is out of date.
