// Checks the Android app in the emulator: language by the system one, switching it in the app, the services that
// keep running meanwhile, and inserting through the clipboard and past it. Takes 2 to 3 minutes, 40 seconds of them
// to start the emulator. Speech is downloaded by measure-accuracy.mjs, without it that part is skipped.
//   cd android && .\gradlew assembleDebug
//   node thinking_data/scripts/check-android.mjs [AVD name] [--inserting]
// With --inserting only the last part runs, about a minute and a half.
// Starts its own emulator without a window and with -read-only: nothing is left in the AVD, and a connected phone is
// not touched. Needs an AVD with Android 13 or newer (`cmd locale`) and a 1080x2400 screen.
// Screenshots: target/check/android-*.png; the services are not read by the script, so look at them.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const root = join(import.meta.dirname, "../..");
const out = join(root, "target/check");
const apk = join(root, "android/app/build/outputs/apk/debug/app-debug.apk");
const APP = "io.github.pixmaster.voicedictation";
const PREFS = "shared_prefs/settings.xml";
const PORT = 5584; // not the usual 5554, so as not to meet an emulator that is already open
const SERIAL = `emulator-${PORT}`;

function sdkFolder() {
	if (process.env.ANDROID_HOME) return process.env.ANDROID_HOME;
	const line = readFileSync(join(root, "android/local.properties"), "utf8").match(/^sdk\.dir=(.*)$/m)[1];
	return line.trim().replace(/\\(.)/g, "$1");
}

const sdk = sdkFolder();
const adb = (...args) =>
	execFileSync(join(sdk, "platform-tools/adb"), ["-s", SERIAL, ...args], {
		stdio: ["ignore", "pipe", "pipe"],
		timeout: 60_000,
		maxBuffer: 1 << 26,
	});
const sh = (command) => adb("shell", `${command} 2>&1 || true`).toString().trim();

let failed = 0;
const seconds = () => `${Math.round(performance.now() / 1000)} s`.padStart(5);
function check(name, ok, got) {
	if (!ok) failed++;
	console.log(seconds(), ok ? "ok  " : "FAIL", name, JSON.stringify(got));
}

/** What is on the screen. */
function nodes() {
	const xml = sh("uiautomator dump /sdcard/w.xml >/dev/null; cat /sdcard/w.xml");
	return [...xml.matchAll(/<node [^>]*>/g)].map(([node]) => {
		const get = (name) => node.match(` ${name}="([^"]*)"`)[1];
		const [left, top, right, bottom] = get("bounds").match(/\d+/g).map(Number);
		return {
			text: get("text"),
			description: get("content-desc"),
			id: get("resource-id").split("/").pop(),
			at: [Math.round((left + right) / 2), Math.round((top + bottom) / 2)],
		};
	});
}
const texts = (list) => list.map((n) => n.text).filter(Boolean);
const tap = ([x, y]) => sh(`input tap ${x} ${y}`);
const screenshot = (name) => writeFileSync(join(out, name), adb("exec-out", "screencap", "-p"));
const back = () => sh("input keyevent BACK");

async function until(what, condition) {
	for (const end = performance.now() + 20_000; performance.now() < end; await sleep(100)) if (condition()) return;
	throw new Error(`waited 20 s for: ${what}`);
}

async function open() {
	sh(`am start -W -n ${APP}/.MainActivity`);
	await sleep(500);
}

async function startEmulator() {
	const emulator = join(sdk, "emulator/emulator");
	const avd = process.argv.slice(2).find((a) => !a.startsWith("--")) ?? execFileSync(emulator, ["-list-avds"]).toString().trim().split(/\s+/)[0];
	const flags = ["-port", PORT, "-no-window", "-no-audio", "-no-boot-anim", "-read-only", "-no-snapshot-save"];
	const child = spawn(emulator, ["-avd", avd, ...flags.map(String)], { stdio: "ignore" });
	for (let i = 0; i < 120; i++) {
		if (child.exitCode !== null) break;
		try {
			if (adb("shell", "getprop sys.boot_completed").toString().trim() === "1") return child;
		} catch {} // not connected yet
		await sleep(1000);
	}
	child.kill();
	throw new Error(`the emulator did not start: ${avd}`);
}

/** A string or a yes/no value. */
const saved = (name) => sh(`run-as ${APP} cat ${PREFS}`).match(`name="${name}"(?:>| value=")(\\w*)`)?.[1];

/** Replaces the microphone. [sound]: 16 kHz, mono, f32. */
function setSound(sound) {
	const file = join(out, "fake_mic.f32");
	writeFileSync(file, sound);
	adb("push", file, "/data/local/tmp/fake_mic.f32");
	sh(`run-as ${APP} mkdir -p files; run-as ${APP} cp /data/local/tmp/fake_mic.f32 files/fake_mic.f32`);
}
const SILENCE = Buffer.alloc(64_000); // one second

/** Returns false if the recording has not been downloaded. */
function setSpeech(lang, name) {
	const recording = join(out, `fleurs/${lang}/test/${name}.wav`);
	if (!existsSync(recording)) {
		console.log(`     no recording, run measure-accuracy.mjs ${lang}: this speech is skipped`);
		return false;
	}
	const wav = readFileSync(recording);
	setSound(wav.subarray(wav.indexOf("data") + 8));
	return true;
}

/** Slovak needs the second model. */
async function checkSlovakSpeech(list) {
	if (!setSpeech("sk", "10051555811813730705")) return;
	tap(list.find((n) => n.id === "mic").at);
	let heard = "";
	for (let i = 0; i < 10 && !heard.includes("Madagaskar"); i++) {
		await sleep(1000);
		heard = nodes().find((n) => n.id === "text")?.text ?? "";
	}
	check("Slovak speech", heard.startsWith("Madagaskar je zďaleka"), heard);
	setSound(SILENCE);
}

async function checkScreen() {
	let list;
	for (const [tag, label, speech] of [
		["en-US", "Interface language", "en"],
		["ru-RU", "Язык интерфейса", "ru"],
		["uk-UA", "Interface language", "uk"],
		["sk-SK", "Jazyk rozhrania", "sk"],
		["de-DE", "Interface language", "en"],
	]) {
		sh(`am force-stop ${APP}; run-as ${APP} rm -f ${PREFS}`); // as on first launch
		sh(`cmd locale set-app-locales ${APP} --user 0 --locales ${tag}`);
		await open();
		list = nodes();
		check(`system language ${tag}`, texts(list).includes(label), texts(list));
		check("language of speech", saved("lang") === speech, saved("lang"));
		if (speech === "sk") await checkSlovakSpeech(list);
	}
	tap(list.find((n) => n.text === "Same as the system").at);
	await sleep(700);
	tap(nodes().find((n) => n.text === "Русский").at);
	await sleep(1200);
	list = nodes();
	check("switched to Russian", texts(list).includes("Язык интерфейса"), texts(list));
	const described = list.filter((n) => n.description).map((n) => n.description);
	check("button description", described.includes("Нажмите и говорите"), described);
	sh(`am force-stop ${APP}`);
	await open();
	list = nodes();
	check("survives a restart", texts(list).includes("Язык интерфейса"), texts(list));
	return list;
}

/** The floating button and voice input stay alive while the language changes from Russian to English. */
async function checkServices(list) {
	const at = (id) => list.find((n) => n.id === id).at;
	tap(at("ui_language"));
	await sleep(700);
	const english = nodes().filter((n) => n.text === "English").pop().at;
	back();

	// No nodes() from here on: uiautomator suspends accessibility services.
	sh(`settings put secure enabled_accessibility_services ${APP}/${APP}.FloatingButton`);
	sh("settings put secure accessibility_enabled 1");
	sh(`ime enable ${APP}/.VoiceInput; ime set ${APP}/.VoiceInput`);
	await sleep(2000);
	const pid = sh(`pidof ${APP}`);
	const density = Number(sh("wm density").match(/\d+/g).pop()) / 160;
	const floating = [1080 - 32 * density, 2400 / 3 + 32 * density].map(Math.round); // its place on first launch

	tap(floating);
	await sleep(3000); // the first recognition also loads the model
	screenshot("android-1-floating-ru.png");
	await sleep(3000); // the message goes away
	tap(at("text"));
	await sleep(2500);
	screenshot("android-2-voice-ru.png");
	back();
	await sleep(500);
	tap(at("ui_language"));
	await sleep(700);
	tap(english);
	await sleep(1200);
	tap(at("text"));
	await sleep(1500);
	screenshot("android-3-voice-en.png");
	back();
	await sleep(500);
	tap(floating);
	await sleep(2000);
	screenshot("android-4-floating-en.png");
	check("the process is the same", pid !== "" && sh(`pidof ${APP}`) === pid, pid);
	check("saved", saved("ui_lang") === "en", saved("ui_lang"));
	check("the language of speech is the same", saved("lang") === "en", saved("lang"));
}

/**
 * The floating button: A goes through the clipboard, B past it. Then "paste" has to bring A again, because the
 * clipboard was not touched. Without a field, B still goes to the clipboard, so the last "paste" brings B.
 */
async function checkInserting() {
	const [A, B] = ["10233995782544396174", "10969774925516121312"];
	sh("settings put secure accessibility_enabled 0; settings delete secure enabled_accessibility_services; ime reset");
	sh(`am force-stop ${APP}; run-as ${APP} rm -f ${PREFS}`);
	sh(`cmd locale set-app-locales ${APP} --user 0 --locales en-US`);
	if (!setSpeech("en", A)) return;
	await open();
	const list = nodes();
	const at = (id) => list.find((n) => n.id === id).at;
	tap(at("trailing_space"));
	sh(`settings put secure enabled_accessibility_services ${APP}/${APP}.FloatingButton`);
	sh("settings put secure accessibility_enabled 1");
	const density = Number(sh("wm density").match(/\d+/g).pop()) / 160;
	const [x, y] = [1080 - 32 * density, 2400 / 3 + 32 * density].map(Math.round);
	const ready = () => {
		const pixel = 16 + ((y + Math.round(22 * density)) * 1080 + x) * 4; // below the icon
		return adb("exec-out", "screencap").subarray(pixel, pixel + 3).toString("hex") === "d92d2d"; // R.color.idle
	};
	const keyboard = () => /mImeWindowVis=(0x)?[1-9]/.test(sh("dumpsys input_method"));
	/** The cursor stays in the field. Before the keyboard is fully visible, "back" would close the app. */
	const hideKeyboard = async () => {
		await sleep(1000);
		back();
		await until("no keyboard", () => !keyboard());
	};
	const dictate = async () => {
		await until("the button is ready", ready);
		tap([x, y]);
		await until("the recording starts", () => !ready());
		await until("the text is inserted", ready);
	};
	await until("the button appears", ready); // the service gets a field only if it is running when the field is opened
	tap(at("text"));
	await until("keyboard", keyboard);
	await hideKeyboard();
	const front = sh("dumpsys activity activities | grep -m1 ResumedActivity");
	if (!front.includes(APP)) throw new Error(`the app is not on the screen: ${front}`);
	const paste = () => sh("input keyevent PASTE");
	await dictate();
	tap(at("clipboard"));
	await sleep(500);
	check("saved", saved("clipboard") === "false" && saved("trailing_space") === "true", [saved("clipboard"), saved("trailing_space")]);
	setSpeech("en", B);
	await dictate();
	paste();
	sh("input keyevent HOME");
	await sleep(1000);
	await dictate();
	screenshot("android-5-no-field.png");
	await open();
	await sleep(1500);
	if (keyboard()) await hideKeyboard(); // it covers the field
	const field = () => nodes().find((n) => n.id === "text");
	await until("the field", field); // at first Android shows what was copied above the app
	paste();
	await sleep(500);
	const { text } = field();
	check("A, B, A, B, with spaces", /^(Many people .*\.) (This is .*\.) \1 \2 $/.test(text), text);
}

if (!existsSync(apk)) {
	console.log("No APK. The command is at the top of this script.");
	process.exit(2);
}
mkdirSync(out, { recursive: true });
const emulator = await startEmulator();
try {
	console.log(seconds(), "the emulator has started");
	for (const scale of ["window_animation", "transition_animation", "animator_duration"]) {
		sh(`settings put global ${scale}_scale 0`); // uiautomator waits until everything stops moving
	}
	adb("install", "-r", "-g", apk);
	console.log(seconds(), "the app is installed");
	setSound(SILENCE);
	if (!process.argv.includes("--inserting")) await checkServices(await checkScreen());
	await checkInserting();
	const crashes = sh(`logcat -d -b crash | grep -A8 ${APP}`);
	check("no crashes", crashes === "", crashes);
} catch (e) {
	failed++;
	console.log("FAIL", e.message);
	screenshot("android-failed.png");
} finally {
	const exited = new Promise((r) => emulator.once("exit", r));
	adb("emu", "kill");
	await Promise.race([exited, sleep(20_000)]);
}
console.log(failed ? `FAILED: ${failed}` : "ALL OK");
process.exit(failed ? 1 : 0);
