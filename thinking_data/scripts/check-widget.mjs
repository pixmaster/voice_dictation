// Checks the widget on Windows through CDP, without touching the mouse, focus or clipboard: interface languages and
// the layout in each of them, saving the settings, error messages, a recording of silence. Takes about 5 seconds.
// Needs a test build:
//   TAURI_CONFIG='{"identifier":"io.github.pixmaster.voicedictation.test"}' cargo build --release -p stt-app --features fake-mic
//   node thinking_data/scripts/check-widget.mjs
// Screenshots: target/check/widget-*.png
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "../..");
const exe = join(root, "target/release/voice-dictation.exe");
const out = join(root, "target/check");
const dir = join(process.env.APPDATA, "io.github.pixmaster.voicedictation.test");
const file = join(dir, "settings.json");
const PORT = 9333;

if (!existsSync(exe) || !readFileSync(exe).includes("STT_FAKE_MIC")) {
	console.log("This is not a test build. The command is at the top of this script.");
	process.exit(2);
}
mkdirSync(out, { recursive: true });
let child;
let failed = 0;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function check(name, got, want) {
	const ok = want instanceof RegExp ? want.test(got) : got === want;
	if (!ok) failed++;
	console.log(ok ? "ok  " : "FAIL", name, JSON.stringify(got));
}

async function until(what, condition) {
	for (let i = 0; i < 100; i++) {
		const value = await condition().catch(() => null);
		if (value) return value;
		await sleep(100);
	}
	throw new Error(`waited 10 s for: ${what}`);
}

/** One second of silence: 16 kHz, mono, 16 bit. */
function silence(path) {
	const size = 32000;
	const wav = Buffer.alloc(44 + size);
	wav.write("RIFF", 0);
	wav.writeUInt32LE(36 + size, 4);
	wav.write("WAVEfmt ", 8);
	wav.writeUInt32LE(16, 16);
	wav.writeUInt16LE(1, 20); // PCM
	wav.writeUInt16LE(1, 22); // channels
	wav.writeUInt32LE(16000, 24);
	wav.writeUInt32LE(32000, 28); // bytes per second
	wav.writeUInt16LE(2, 32);
	wav.writeUInt16LE(16, 34);
	wav.write("data", 36);
	wav.writeUInt32LE(size, 40);
	writeFileSync(path, wav);
	return path;
}

async function connect(target) {
	const socket = new WebSocket(target.webSocketDebuggerUrl);
	await new Promise((r) => (socket.onopen = r));
	const waiting = new Map();
	let id = 0;
	socket.onmessage = (m) => {
		const { id, result, error } = JSON.parse(m.data);
		waiting.get(id)?.(result ?? { error });
	};
	const send = (method, params = {}) =>
		new Promise((r) => {
			waiting.set(++id, r);
			socket.send(JSON.stringify({ id, method, params }));
		});
	return {
		send,
		async run(expression) {
			const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
			if (!r.result || r.exceptionDetails) throw new Error(JSON.stringify(r));
			return r.result.value;
		},
		async screenshot(name) {
			writeFileSync(join(out, name), Buffer.from((await send("Page.captureScreenshot")).data, "base64"));
		},
	};
}

async function start() {
	child = spawn(exe, [], {
		stdio: "inherit",
		env: {
			...process.env,
			STT_FAKE_MIC: silence(join(out, "silence.wav")),
			STT_PASTE_HWND: "0",
			STT_OPEN_SETTINGS: "1",
			WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
		},
	});
	const page = (isSettings) =>
		until(isSettings ? "settings window" : "button window", async () => {
			const pages = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
			return pages.find((p) => p.url.includes("localhost") && p.url.includes("settings.html") === isSettings);
		});
	const button = await connect(await page(false));
	const settings = await connect(await page(true));
	await until("settings", () => settings.run(`document.getElementById("ui_lang").options.length > 1`));
	await until("model", () => button.run(`document.getElementById("b").dataset.state === "idle"`));
	return { button, settings };
}

async function stop() {
	const exited = new Promise((r) => child.on("exit", r));
	child.kill();
	await exited;
	await sleep(500); // WebView2 releases the port and the profile
}

const hint = `document.getElementById("b").title`;
const state = (kind) => `document.getElementById("b").dataset.state === "${kind}"`;
const language = "document.documentElement.lang";
const fits = "document.documentElement.scrollHeight <= innerHeight";
/** How far down each control is: the same in every language, or the window jumps when the language is switched. */
const places = `[...document.querySelectorAll("select, button, input, p.hint")].map((e) => Math.round(e.getBoundingClientRect().top)).join(" ")`;
/** The width at which the check boxes and the hotkey modes fit in one line. */
const needed = `(() => {
	const lines = [...document.querySelectorAll(".check"), document.getElementById("mode")];
	lines.forEach((e) => (e.style.cssText = "width: max-content; white-space: nowrap"));
	const right = Math.max(...lines.map((e) => e.getBoundingClientRect().right));
	lines.forEach((e) => (e.style.cssText = ""));
	return Math.ceil(right + parseFloat(getComputedStyle(document.body).paddingRight));
})()`;
const labels = `[...document.querySelectorAll("label, button, option, p.hint")].map((e) => e.textContent.trim()).join(" | ")`;
const saved = (name = "ui_lang") => JSON.parse(readFileSync(file, "utf8"))[name];
const box = (id) => `((e) => (e.checked ? "on" : "off") + (e.disabled ? ", disabled" : ""))(document.getElementById("${id}"))`;
const choose = (code, list = "ui_lang") =>
	`{ const s = document.getElementById("${list}"); s.value = "${code}"; s.dispatchEvent(new Event("change")); }`;
const saveHotkey = (keys) =>
	`window.__TAURI__.core.invoke("save_settings", { settings: { ...settings, hotkey: "${keys}" } }).then(() => "saved", String)`;

async function checkAll() {
	const system = Intl.DateTimeFormat().resolvedOptions().locale; // the regional format, shown only as a reference
	console.log(`# first launch: the system language (regional format: ${system})`);
	let { button, settings } = await start();
	const first = await settings.run(language);
	check("translated", first, /^(ru|en|sk)$/);
	check("selected", await settings.run(`document.getElementById("ui_lang").value`), "");
	const speech = await settings.run(`document.getElementById("lang").value`);
	check("language of speech", speech, first === "en" ? /^(en|uk)$/ : first);

	let same;
	for (const [code, idle, label] of [
		["ru", /^Нажмите и говорите/, "Запись"],
		["sk", /^Kliknite a hovorte/, "Nahrávať"],
		["en", /^Click and speak/, "Record"],
	]) {
		console.log(`# ${code}: switched without a restart`);
		await settings.run(choose(code));
		await until(code, () => settings.run(`${language} === "${code}"`));
		await until(code, () => button.run(`${language} === "${code}"`));
		await sleep(300); // the lists and the hint are filled after the labels
		check("button hint", await button.run(hint), idle);
		check("button label", await button.run(`document.getElementById("b").ariaLabel`), label);
		check("everything has a text", await settings.run(labels), /^(?!.*\| \|)(?!.*undefined)/);
		check("fits without scrolling", await settings.run(fits), true);
		const [width, need] = [await settings.run("innerWidth"), await settings.run(needed)];
		check(`lines are not wrapped, ${need} of ${width} px`, need <= width, true);
		check("nothing moves up or down", await settings.run(places), (same ??= await settings.run(places)));
		check("saved", saved(), code);
		await settings.screenshot(`widget-${code}.png`);
	}

	console.log("# how the text is inserted");
	const click = async (id, shown) => {
		await settings.run(`document.getElementById("${id}").click()`);
		await until(shown, async () => (await settings.run(box("clipboard"))) === shown);
		await until(`${id} is saved`, async () => saved(id) === (await settings.run(`document.getElementById("${id}").checked`)));
	};
	check("clipboard", await settings.run(box("clipboard")), "on");
	check("space at the end", await settings.run(box("trailing_space")), "off");
	await click("trailing_space", "on");
	await click("clipboard", "off");
	await click("paste", "on, disabled"); // nothing else is left to get the text
	check("the choice is remembered", saved("clipboard"), false);
	await click("paste", "off");
	check("saved", `${saved("paste")} ${saved("clipboard")} ${saved("trailing_space")}`, "true false true");

	console.log("# messages from Rust, in English");
	check("hotkey that types", await settings.run(saveHotkey("Shift+D")), /^add Ctrl/);
	check("reserved hotkey", await settings.run(saveHotkey("Ctrl+V")), /needs Ctrl\+V/);
	await settings.run(choose("sk", "lang")); // another model, it loads during the recording
	const [x, y] = await button.run("[innerWidth / 2, innerHeight / 2]");
	const press = async () => {
		for (const type of ["mousePressed", "mouseReleased"])
			await button.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: 1, clickCount: 1 });
	};
	await press();
	await until("recording", () => button.run(state("recording")));
	check("recording", await button.run(hint), /^Recording/);
	await press();
	await until("result", () => button.run(state("error")));
	check("silence", await button.run(hint), "no speech recognized");
	await stop();

	console.log("# the choice survives a restart, then back to the system language");
	({ button, settings } = await start());
	check("language", await settings.run(language), "en");
	await settings.run(choose(""));
	await until("system language", () => settings.run(`${language} === "${first}"`));
	check("saved", saved(), "");
	await stop();
}

const before = existsSync(file) ? readFileSync(file) : null; // settings of the test copy, the main ones are elsewhere
rmSync(file, { force: true });
try {
	await checkAll();
} catch (e) {
	failed++;
	console.log("FAIL", e.message);
	child?.kill();
}
if (before) writeFileSync(file, before);
else rmSync(file, { force: true });
console.log(failed ? `FAILED: ${failed}` : "ALL OK");
process.exit(failed ? 1 : 0);
