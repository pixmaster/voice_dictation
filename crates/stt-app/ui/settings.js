const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (id) => document.getElementById(id);
const MODIFIERS = ["Control", "Alt", "Shift", "Meta"];
let settings;
let mics = [];
let capturing = false;

const label = (keys) => keys.replace("Super", "Win") || t.hotkey_none;

function options(select, items, selected) {
	select.replaceChildren(...items.map(([value, text]) => new Option(text, value, false, value === selected)));
}

function note(text, bad = false) {
	$("note").textContent = text;
	$("note").classList.toggle("bad", bad);
}

async function load() {
	await translate();
	const view = await invoke("settings_view");
	({ settings, mics } = view);
	const mic = settings.mic;
	const list = [["", t.mic_default], ...mics.map((m) => [m.id, m.name])];
	if (mic && !mics.some((m) => m.id === mic.id)) {
		list.push([mic.id, `${mic.name} (${t.mic_missing})`]);
		mics.push(mic);
	}
	options($("mic"), list, mic?.id ?? "");
	options($("lang"), view.langs, settings.lang);
	options($("ui_lang"), view.ui_langs, settings.ui_lang);
	$("paste").checked = settings.paste;
	// Without pasting, the clipboard is the only way to get the text.
	$("clipboard").checked = settings.clipboard || !settings.paste;
	$("clipboard").disabled = !settings.paste;
	$("trailing_space").checked = settings.trailing_space;
	$("mode").value = settings.hotkey_hold ? "hold" : "";
	$("mode").disabled = !settings.hotkey;
	if (capturing) return;
	$("hotkey").textContent = label(settings.hotkey);
	$("off").disabled = !settings.hotkey;
	if (settings.hotkey && !view.hotkey_active) note(t.hotkey_busy, true);
}

/** Saves a change; if it is rejected, shows the reason and restores the previous values. */
async function save(patch) {
	try {
		await invoke("save_settings", { settings: { ...settings, ...patch } });
		note("");
	} catch (e) {
		await load();
		note(String(e), true);
	}
}

$("mic").addEventListener("change", (e) => save({ mic: mics.find((m) => m.id === e.target.value) ?? null }));
$("lang").addEventListener("change", (e) => save({ lang: e.target.value }));
$("ui_lang").addEventListener("change", (e) => save({ ui_lang: e.target.value }));
for (const id of ["paste", "clipboard", "trailing_space"])
	$(id).addEventListener("change", (e) => save({ [id]: e.target.checked }));
$("mode").addEventListener("change", (e) => save({ hotkey_hold: e.target.value === "hold" }));
$("off").addEventListener("click", () => save({ hotkey: "" }));

async function capture(on) {
	if (capturing === on) return;
	capturing = on;
	$("hotkey").classList.toggle("capturing", on);
	$("hotkey").textContent = on ? t.hotkey_capture : label(settings.hotkey);
	if (on) note("");
	await invoke("pause_hotkey", { paused: on });
}

$("hotkey").addEventListener("click", () => capture(true));
$("hotkey").addEventListener("blur", () => capture(false));
$("hotkey").addEventListener("keydown", async (e) => {
	if (!capturing) return;
	e.preventDefault();
	const held = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
	if (MODIFIERS.includes(e.key)) {
		$("hotkey").textContent = `${label(held.join("+"))}+…`;
		return;
	}
	if (e.key === "Escape" && !held.length) return capture(false);
	// e.code does not depend on the layout: the Russian "В" is also KeyD
	const keys = [...held, e.code.replace(/^(Key|Digit)/, "")].join("+");
	await capture(false);
	await save({ hotkey: keys });
});
// While choosing a combination, Space and Enter on the button must not count as clicking it.
$("hotkey").addEventListener("keyup", (e) => e.preventDefault());

listen("settings", load);
window.addEventListener("focus", load); // a microphone may have been connected
load();
