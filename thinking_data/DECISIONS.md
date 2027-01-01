# Decisions

What has been decided and why, and what is known from measurements. How the code works is in [CLAUDE.md](../CLAUDE.md), open questions are in [TASKS.md](TASKS.md).

This file describes the present: when a decision changes, correct it here instead of adding a new entry below. The history is in git.

## Purpose and platforms

- **Dictation into any program, not an editor of transcripts.** The button stays above all windows and never takes focus; the text goes straight into the active field, through the clipboard or past it, or only to the clipboard. Check every interface decision against this scenario.
- **Windows, Linux and Android are equally important.** Android has two modes, voice input (IME) and the floating button, in native code in `android/`.
- **Android 12 is the oldest supported version** (`minSdk` 31). The floating button uses functions that appeared only in Android 11, without a replacement for older versions.
- **The hotkey has two modes:** press to start and press again to stop, or hold while speaking.
- **The clipboard can be left alone,** but using it is the default: every program understands `Ctrl+V`, while some ignore typed characters. Past the clipboard, the text is typed (`SendInput` with Unicode on Windows, XTest on Linux, the input connection of the accessibility service on Android), not pasted with the old contents put back afterwards: nobody reports when the program has read the clipboard, and not every kind of contents can be restored.
- **If inserting past the clipboard fails, the text goes to the clipboard** with a message: losing what was said is worse than a changed clipboard.
- **Typed text is one line on the computer.** The model splits long speech into paragraphs, and a typed line break is Enter, which sends the message in a chat. On Android line breaks stay: there the text is inserted, not typed.
- **On Android 12 the floating button always uses the clipboard,** and the setting is hidden. The only other way there, `ACTION_SET_TEXT`, replaces the whole field and would spoil passwords and formatting.
- **The space at the end is off by default,** so the text is exactly what was said.
- **The models are built into the programs** on all platforms, so a single file works from any folder. The cost is about 72 MB in each program, including `stt`: every model with its languages is about 32 MB.
- **Opus is decoded by `symphonia-opus`,** because symphonia itself has no Opus decoder, and voice messages and browser recordings are in Opus. It is pure Rust: `symphonia-adapter-libopus` would need cmake and a C compiler on all three platforms. The crate is young, so its output was compared with an independent decoder, `opus-pure`, on a real recording of 155 s: the difference is at most 3e-5 (SNR 128 dB). If symphonia gets its own decoder, use that one.
- **Every commit raises the patch version**, the same for all platforms, as in the author's project `lang-cards`. No husky: the project has no npm dependencies, so the hook is turned on with `core.hooksPath`.
- **`npm run release` builds first and commits afterwards,** so a failed build leaves neither a commit nor a tag. The version is raised before the build: otherwise the hook would raise it in the commit, and the files would be one version behind. The built files are not committed: the Linux archive is over the 100 MB that GitHub allows, and every release would add about 400 MB to the history.
- **Android releases are signed with the author's key.** Losing it means users have to uninstall the app to get an update, so a copy of it has to be kept outside the project folder. Version 0.1.1 went out signed with the debug key.
- **License:** Apache-2.0, the same as tinyasr and its models. Up to version 0.1.5 it was GPL-3.0-or-later, because tinyasr required it. Do not add dependencies under GPL.
- **Licenses of third parties are one generated file,** `THIRD-PARTY-LICENSES.txt`, given out with every build. It is in git, because Gradle and the Linux build do not need Node.js, and `npm run lint` checks that it is up to date. Texts that crates do not include are in `scripts/licenses/`.
- **Name:** Voice Dictation, program `voice-dictation`. The identifier is `io.github.pixmaster.voicedictation` on all platforms, from the author's GitHub account, as in `lang-cards`. Do not change it: for Android that is a different app, and on the computer it is the name of the settings folder. Up to version 0.1.3 it was `local.voicedictation` on Android and `local.voice-dictation` on the computer, from where the widget moves the settings. The crate is still called `stt-app`, and the project was once called `transcript_audio`.

## Languages

- **Speech:** on first launch the system language, or English if the model does not know it. After that only the user changes it. Not auto-detection, which confuses Russian and Ukrainian. Measurements are in [README.md](../README.md#quality-and-speed): for Russian, WER is 8.9% with the language set and 12.2% with auto-detection.
- **Slovak needs a second model,** `pl-cs-sk`. It also knows Polish and Czech, but they are not offered: nobody asked for them, and auto-detection would have to tell them from Slovak. Adding Slovak did not change the accuracy of the other languages, with auto-detection either.
- **Interface:** Russian, English and Slovak for now. The system language by default, English if there is no translation into it; can be changed in the settings.
- **"System language" on Windows** means the display language, not the regional format: they often differ.
- **Texts are Rust structs, not a library with translation files.** There are few of them, and this way a missing translation or a wrong parameter does not compile.
- **Android has its own language switch** instead of the system per-app one, which appeared only in Android 13.

## Testing

- **Tests do not touch the mouse, focus or clipboard of whoever is at the computer** without asking first. A test once moved the cursor while the author was working: the author moved it back, and the test failed too. Use the scripts in `scripts/`; ask the author to check a real click and real pasting.
