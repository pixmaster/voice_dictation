#!/usr/bin/env bash
# Checks the widget on Linux in a virtual display: language by locale, native menu, switching the interface language.
# On Linux itself: bash thinking_data/scripts/check-linux.sh; from Windows: wsl bash thinking_data/scripts/check-linux.sh
# Needs, besides the build packages: sudo apt install xvfb openbox xdotool imagemagick
# The menu is not read by the script: look at target/check/linux-menu-*.png
set -uo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/voice-dictation/target}" # as in scripts/build-linux.sh
out="$PWD/target/check"
mkdir -p "$out"
failed=0
check() { # name, got, wanted
  if [ "$2" = "$3" ]; then echo "ok   $1: $2"; else echo "FAIL $1: $2 (wanted: $3)"; failed=1; fi
}
in_locale() { env -u LANGUAGE -u LC_ALL -u LC_MESSAGES LANG="$1" "${@:2}"; }

TAURI_CONFIG='{"identifier":"io.github.pixmaster.voicedictation.test"}' \
  cargo build -q --release -p stt-app -p stt-cli --features stt-app/fake-mic || exit 1

en="Transcribes audio files into text, entirely on this computer"
ru="Расшифровка аудиофайлов в текст, полностью на этом компьютере"
sk="Prepisuje zvukové súbory na text, úplne na tomto počítači"
for l in ru_RU.UTF-8 sk_SK.UTF-8 en_US.UTF-8 de_DE.UTF-8 uk_UA.UTF-8 C; do
  case $l in ru*) want=$ru ;; sk*) want=$sk ;; *) want=$en ;; esac
  check "stt --help, $l" "$(in_locale "$l" "$CARGO_TARGET_DIR/release/stt" --help | head -1)" "$want"
done

stage="$(mktemp -d)"
trap 'kill $(jobs -p) 2>/dev/null; wait 2>/dev/null; rm -rf "$stage"' EXIT
export XDG_CONFIG_HOME="$stage/config" DISPLAY=:97
unset WAYLAND_DISPLAY
cp "$CARGO_TARGET_DIR/release/voice-dictation" "$stage/"
# one second of silence: 16 kHz, mono, 16 bit
{ printf 'RIFF\x24\x7d\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\0\x7d\0\0'; head -c 32000 /dev/zero; } >"$stage/silence.wav"

Xvfb "$DISPLAY" -screen 0 1200x900x24 >/dev/null 2>&1 &
sleep 1
openbox >/dev/null 2>&1 &
STT_OPEN_SETTINGS=1 STT_FAKE_MIC="$stage/silence.wav" in_locale de_DE.UTF-8 "$stage/voice-dictation" >"$stage/log" 2>&1 &

window() {
  for _ in $(seq 100); do
    xdotool search --onlyvisible --name "$1" 2>/dev/null | head -1 | grep . && return
    sleep 0.1
  done
  echo "FAIL no window: $1" >&2
  cat "$stage/log" >&2
  exit 1
}
menu() {
  xdotool mousemove --window "$button" 36 36 click 3
  sleep 1
  import -window root "$out/$1"
  xdotool key Escape
  sleep 0.3
}
settings=$(window "Voice Dictation: ") || exit 1
button=$(window '^Voice Dictation$') || exit 1
sleep 2
check "window title, de_DE" "$(xdotool getwindowname "$settings")" "Voice Dictation: settings"
menu linux-menu-en.png

# The interface language list; after a change of the layout, find its new place in a screenshot. Next item: Russian.
xdotool windowactivate --sync "$settings" mousemove --window "$settings" 315 278 click 1
sleep 0.7
xdotool key Down
sleep 0.2
xdotool key Return
sleep 1.5
check "window title, switched" "$(xdotool getwindowname "$settings")" "Voice Dictation: настройки"
check "saved" "$(grep -ho '"ui_lang": "[a-z]*"' "$XDG_CONFIG_HOME"/*/settings.json)" '"ui_lang": "ru"'
check "language of speech, de_DE" "$(grep -ho '"lang": "[a-z]*"' "$XDG_CONFIG_HOME"/*/settings.json)" '"lang": "en"'
menu linux-menu-ru.png

[ $failed = 0 ] && echo "ALL OK" || echo "FAILED"
exit $failed
