/** Texts in the interface language: struct Ui in src/text.rs. */
let t = {};

/** Loads the texts and fills in the elements that name them in data-i18n or, for aria-label, in data-i18n-label. */
async function translate() {
	t = await window.__TAURI__.core.invoke("ui_text");
	document.documentElement.lang = t.lang;
	for (const e of document.querySelectorAll("[data-i18n]")) e.textContent = t[e.dataset.i18n];
	for (const e of document.querySelectorAll("[data-i18n-label]")) e.ariaLabel = t[e.dataset.i18nLabel];
}
