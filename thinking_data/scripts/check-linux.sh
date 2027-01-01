#!/usr/bin/env bash
# Checks the widget on Linux in a virtual display: language by locale, native menu, switching the interface language,
# inserting speech into another program through the clipboard and past it. Takes about 30 seconds after the build.
# On Linux itself: bash thinking_data/scripts/check-linux.sh; from Windows: wsl bash thinking_data/scripts/check-linux.sh
# Needs, besides the build packages: sudo apt install xvfb openbox xdotool imagemagick python3-gi
# The speech is downloaded by measure-accuracy.mjs ru.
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
import -window "$settings" "$out/linux-settings.png"

# The interface language list; after a change of the layout, find its new place in a screenshot. Next item: Russian.
xdotool windowactivate --sync "$settings" mousemove --window "$settings" 315 317 click 1
sleep 0.7
xdotool key Down
sleep 0.2
xdotool key Return
sleep 1.5
check "window title, switched" "$(xdotool getwindowname "$settings")" "Voice Dictation: настройки"
check "saved" "$(grep -ho '"ui_lang": "[a-z]*"' "$XDG_CONFIG_HOME"/*/settings.json)" '"ui_lang": "ru"'
check "language of speech, de_DE" "$(grep -ho '"lang": "[a-z]*"' "$XDG_CONFIG_HOME"/*/settings.json)" '"lang": "en"'
menu linux-menu-ru.png

# A long Russian text, with paragraphs, goes into a field of another program.
field() { # writes what is in the field and in the clipboard to files
  # Without GDK_BACKEND, GTK finds the Wayland of WSLg: the window and the clipboard would be those of Windows.
  GDK_BACKEND=x11 python3 - "$stage" <<'PY'
import sys
import gi
gi.require_version("Gdk", "3.0")
gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk

field, clipboard = Gtk.TextView(), Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD)
clipboard.set_text("before", -1)
def save():
    for name, text in [("field", field.get_buffer().props.text), ("clipboard", clipboard.wait_for_text())]:
        with open(f"{sys.argv[1]}/{name}", "w") as f:
            f.write(text or "")
    return True
GLib.timeout_add(200, save)
window = Gtk.Window(title="other program")
window.add(field)
window.show_all()
Gtk.main()
PY
}
dictate() { # "clipboard" setting; what was inserted ends up in $stage/field
  echo "{\"lang\": \"ru\", \"clipboard\": $1, \"trailing_space\": true}" >"$config"
  STT_FAKE_MIC="$stage/speech.wav" "$stage/voice-dictation" >"$stage/log" 2>&1 &
  window '^Voice Dictation$' >/dev/null || exit 1
  sleep 2
  rm -f "$stage/field"
  field 2>/dev/null &
  local job=$!
  other=$(window '^other program$') || exit 1
  xdotool windowactivate --sync "$other"
  xdotool key 37+64+40 # Ctrl+Alt+D by key codes: the layout is Russian
  sleep 0.5
  xdotool key 37+64+40
  local before="" same=0
  for _ in $(seq 60); do
    sleep 0.5
    if [ -s "$stage/field" ] && [ "$(cat "$stage/field")" = "$before" ]; then same=$((same + 1)); else same=0; fi
    [ $same = 4 ] && break
    before=$(cat "$stage/field" 2>/dev/null)
  done
  pkill -f "python3 - $stage"
  wait $job 2>/dev/null
  close
}
close() { # the next copy can start only after this one is gone
  pkill -f "$stage/voice-dictation"
  while pgrep -f "$stage/voice-dictation" >/dev/null; do sleep 0.1; done
}
same() { cmp "$1" "$2" >&2 && echo yes; }
free_keys() { xmodmap -pke | grep -c '= *$'; }
recordings=(target/check/fleurs/ru/test/*.wav)
if [ -f "${recordings[0]}" ]; then
  close
  config=$(echo "$XDG_CONFIG_HOME"/*/settings.json)
  python3 - "$stage/speech.wav" "${recordings[@]:0:6}" <<'PY'
import array, sys, wave
sound = array.array("f")
for name in sys.argv[2:]:
    data = open(name, "rb").read()
    sound.frombytes(data[data.index(b"data") + 8:])
with wave.open(sys.argv[1], "wb") as out:
    out.setnchannels(1)
    out.setsampwidth(2)
    out.setframerate(16000)
    out.writeframes(array.array("h", (int(max(-1, min(1, x)) * 32767) for x in sound)).tobytes())
PY
  setxkbmap -layout ru,us
  free=$(free_keys)
  dictate true
  cp "$stage/field" "$stage/pasted"
  echo "     $(wc -m <"$stage/pasted") characters, $(wc -l <"$stage/pasted") line breaks: $(head -c 150 "$stage/pasted")…"
  check "the pasted text stays in the clipboard" "$(same "$stage/clipboard" "$stage/pasted")" yes
  check "ends with a space" "$(tail -c 2 "$stage/pasted")" ". "
  xdotool key Caps_Lock
  dictate false
  tr -s '[:space:]' ' ' <"$stage/pasted" >"$stage/one-line"
  check "the same text is typed, in one line" "$(same "$stage/field" "$stage/one-line")" yes
  check "the clipboard is not touched" "$(cat "$stage/clipboard")" "before"
  check "Caps Lock is still on" "$(xset q | grep -o 'Caps Lock: *on' | tr -s ' ')" "Caps Lock: on"
  check "the borrowed keys are free again" "$(free_keys)" "$free"
else
  echo "     no recordings, run measure-accuracy.mjs ru: inserting is skipped"
fi

[ $failed = 0 ] && echo "ALL OK" || echo "FAILED"
exit $failed
