const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const DRAG_PX = 6;
let hints = {};
const button = document.getElementById("b");
let down = null;
let reset = 0;

function show({ kind, message }) {
	clearTimeout(reset);
	button.dataset.state = kind;
	button.title = [message, hints[kind]].filter(Boolean).join("\n");
	button.style.setProperty("--level", 0);
	// Show the outcome briefly, then the button is ready to record again.
	if (kind === "done" || kind === "error") {
		reset = setTimeout(() => show({ kind: "idle", message: kind === "error" ? message : "" }), kind === "done" ? 1200 : 3000);
	}
}

button.addEventListener("pointerdown", (e) => {
	down = e.button === 0 ? { x: e.screenX, y: e.screenY } : null;
});
button.addEventListener("pointermove", (e) => {
	if (down && e.buttons & 1 && Math.hypot(e.screenX - down.x, e.screenY - down.y) > DRAG_PX) {
		down = null; // this is a drag, not a click
		getCurrentWindow().startDragging();
	}
});
button.addEventListener("click", () => {
	if (down) invoke("toggle");
	down = null;
});
window.addEventListener("contextmenu", (e) => {
	e.preventDefault();
	invoke("menu");
});

listen("state", (e) => show(e.payload));
/** Updates the hints after a change of the hotkey or the interface language. */
async function refresh() {
	await translate();
	const { keys, active, hold } = await invoke("hotkey_status");
	const idle = active ? (hold ? t.idle_hold : t.idle_press) : keys ? t.idle_busy : t.idle;
	hints = {
		loading: t.loading,
		idle: idle.replace("{keys}", keys.replace("Super", "Win")),
		recording: t.recording,
		processing: t.processing,
	};
	const hint = hints[button.dataset.state];
	if (hint) button.title = hint;
}

listen("settings", refresh);
listen("level", (e) => button.style.setProperty("--level", e.payload));
refresh().then(() => invoke("current_state")).then(show);
