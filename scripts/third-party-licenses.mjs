// Collects the licenses of everything built into the programs into THIRD-PARTY-LICENSES.txt: npm run licenses.
// Run it after any change of dependencies or an update of tinyasr. With --check it changes nothing and fails if the file
// is out of date; npm run lint does this. The builds only copy the file, so they do not need Node.js.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

process.chdir(join(import.meta.dirname, ".."));

const OUTPUT = "THIRD-PARTY-LICENSES.txt";
const TARGETS = {
	"x86_64-pc-windows-msvc": ["stt-app", "stt-cli"],
	"x86_64-unknown-linux-gnu": ["stt-app", "stt-cli"],
	"aarch64-linux-android": ["stt-android"],
};
const APACHE = read("LICENSE");
const LICENSE_FILE = /^(licen[cs]e|copying|notice|unlicense)/i;

/** Crates published without the text of their license: our copy from their repository, or a crate with the same text. */
const NO_TEXT = {
	"alloc-stdlib": { crate: "alloc-no-stdlib" },
	"clipboard-win": { crate: "error-code" },
	dlopen2: { file: "dlopen2.txt" },
	selectors: { crate: "cssparser" },
	"webview2-com": { file: "webview2-com.txt" },
	"webview2-com-sys": { file: "webview2-com.txt" },
};

/** What cargo does not know about. */
const OTHER = [
	{ name: "Rust standard library", license: "Apache-2.0", url: "https://www.rust-lang.org", texts: [APACHE] },
	{ name: "Kotlin standard library (Android)", license: "Apache-2.0", url: "https://kotlinlang.org", texts: [APACHE] },
	{
		name: "Microsoft Edge WebView2 loader (Windows)",
		license: "BSD-3-Clause",
		url: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
		texts: [own("webview2-loader.txt")],
	},
	{
		name: "Speech recognition models of tinyasr",
		license: "Apache-2.0",
		url: "https://github.com/dkaraush/tinyasr",
		note: "Trained primarily on YODAS v3 (ESPnet, https://huggingface.co/datasets/espnet/yodas3), a corpus of Creative Commons-licensed YouTube audio, CC BY 3.0 (https://creativecommons.org/licenses/by/3.0/). The dataset card names the sources.",
		texts: [APACHE],
	},
	{
		name: "Silero VAD (voice activity detection model)",
		license: "MIT",
		url: "https://github.com/snakers4/silero-vad",
		texts: [own("silero-vad.txt")],
	},
	{
		name: "Whisper (its encoder is the base of the language detection model)",
		license: "MIT",
		url: "https://github.com/openai/whisper",
		texts: [own("whisper.txt")],
	},
];

function read(path) {
	const lines = readFileSync(path, "utf8").replace(/^\uFEFF/, "").split(/\r?\n/);
	return lines.map((line) => line.trimEnd()).join("\n").replace(/^\n+|\n+$/g, "");
}

function own(name) {
	return read(join("scripts/licenses", name));
}

/** The crates that get into the programs: without build dependencies, tests and procedural macros. */
function cratesFor(target, roots) {
	const args = ["metadata", "--format-version", "1", "--locked", "--filter-platform", target];
	const metadata = JSON.parse(
		execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["ignore", "pipe", "inherit"] }),
	);
	const packages = new Map(metadata.packages.map((p) => [p.id, p]));
	const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
	const found = new Set();
	const queue = metadata.packages.filter((p) => roots.includes(p.name)).map((p) => p.id);
	while (queue.length) {
		const id = queue.pop();
		if (found.has(id) || packages.get(id).targets.some((t) => t.kind.includes("proc-macro"))) continue;
		found.add(id);
		for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some((k) => k.kind === null)) queue.push(dep.pkg);
	}
	return [...found].map((id) => packages.get(id));
}

const licenseFiles = (crate) => {
	const dir = dirname(crate.manifest_path);
	return readdirSync(dir, { withFileTypes: true })
		.filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
		.map((entry) => join(dir, entry.name))
		.sort();
};

const crates = new Map();
for (const [target, roots] of Object.entries(TARGETS)) {
	for (const crate of cratesFor(target, roots)) {
		// Crates used by path have no `source`: these are our own ones and tinyasr.
		if (crate.source || crate.name === "tinyasr") crates.set(`${crate.name} ${crate.version}`, crate);
	}
}

function describe(crate) {
	const entry = {
		name: `${crate.name} ${crate.version}`,
		license: crate.license,
		url: crate.source ? `https://crates.io/crates/${crate.name}/${crate.version}` : crate.repository,
	};
	const files = licenseFiles(crate);
	// Where there is a choice, Apache-2.0: it needs one common text and the NOTICE files, not a text for each crate.
	if (crate.license?.split(/\s+OR\s+|\s*\/\s*/).includes("Apache-2.0")) {
		const notices = files.filter((path) => /notice|third/i.test(path.slice(dirname(path).length)));
		return { ...entry, texts: [APACHE, ...notices.map(read)] };
	}
	if (files.length) return { ...entry, texts: files.map(read) };
	const { file, crate: same } = NO_TEXT[crate.name] ?? {};
	if (file) return { ...entry, texts: [own(file)] };
	const donor = [...crates.values()].find((c) => c.name === same);
	if (!donor) throw new Error(`${entry.name} (${crate.license}) has no license file: add its text to NO_TEXT`);
	return { ...entry, texts: licenseFiles(donor).map(read) };
}

const byName = (a, b) => (a.name < b.name ? -1 : 1);
const entries = [...OTHER, ...[...crates.values()].map(describe).sort(byName)];

/** Text without line breaks -> the text and who uses it. */
const texts = new Map();
for (const entry of entries) {
	for (const text of entry.texts) {
		const key = text.replace(/\s+/g, " ");
		if (!texts.has(key)) texts.set(key, { text, users: [] });
		texts.get(key).users.push(entry.name);
	}
}

const line = "=".repeat(80);
const result = `Voice Dictation: licenses of third-party components

Voice Dictation itself is licensed under the Apache License, Version 2.0:
https://github.com/pixmaster/voice_dictation

The programs contain the components listed below; not every component is in every
program. The source code of each one is available at its address. Where a component
offers a choice that includes Apache-2.0, it is used under Apache-2.0. The texts of
the licenses follow the list.

${line}
Components
${line}

${entries.map((e) => `${e.name}\n    ${e.license}\n    ${e.url}\n${e.note ? `    ${e.note}\n` : ""}`).join("")}
${[...texts.values()].map(({ text, users }) => `${line}\nUsed by: ${users.join(", ")}\n${line}\n\n${text}\n`).join("\n")}`;

if (!process.argv.includes("--check")) {
	writeFileSync(OUTPUT, result);
	console.log(`${OUTPUT}: ${entries.length} components, ${texts.size} texts`);
} else {
	let current = "";
	try {
		current = readFileSync(OUTPUT, "utf8").replaceAll("\r\n", "\n");
	} catch {}
	if (current !== result) {
		console.error(`${OUTPUT} is out of date: run npm run licenses`);
		process.exit(1);
	}
}
