const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const DRAG_PX = 6;
const hints = {
	loading: "Загрузка модели…",
	idle: "Нажмите и говорите. Правая кнопка: настройки",
	recording: "Идёт запись. Нажмите, чтобы получить текст",
	processing: "Распознаю…",
};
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
async function refreshHotkey() {
	const { keys, active, hold } = await invoke("hotkey_status");
	const shown = keys.replace("Super", "Win");
	hints.idle = "Нажмите и говорите. Правая кнопка: настройки";
	const how = hold ? `Нажмите или держите ${shown} и говорите` : `Нажмите и говорите (${shown})`;
	if (active) hints.idle = `${how}. Правая кнопка: настройки`;
	else if (keys) hints.idle = `Сочетание ${shown} занято другой программой, выберите другое в настройках`;
	if (button.dataset.state === "idle") button.title = hints.idle;
}

listen("settings", refreshHotkey);
listen("level", (e) => button.style.setProperty("--level", e.payload));
refreshHotkey().then(() => invoke("current_state")).then(show);
