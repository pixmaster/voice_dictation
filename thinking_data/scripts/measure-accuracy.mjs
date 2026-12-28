// Measures recognition accuracy (WER and CER) on FLEURS, 30 recordings per language, with the language set and with
// auto-detection. The results are the table in README.md. Takes about a minute, plus the first download (100 MB).
//   cargo build --release -p stt-cli
//   node thinking_data/scripts/measure-accuracy.mjs [language ...]
// STT=path/to/stt measures another build, to compare with. The recordings stay in target/check/fleurs.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const COUNT = 30;
const LANGS = { ru: "ru_ru", en: "en_us", uk: "uk_ua", sk: "sk_sk" };
const SOURCE = "https://huggingface.co/datasets/google/fleurs/resolve/main/data";

const root = join(import.meta.dirname, "../..");
const stt = process.env.STT ?? join(root, "target/release/stt");
const chosen = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(LANGS);

async function download(url, file, bytes) {
	if (existsSync(file)) return;
	const response = await fetch(url, bytes ? { headers: { Range: `bytes=0-${bytes}` } } : {});
	if (!response.ok) throw new Error(`${response.status} ${url}`);
	writeFileSync(file, Buffer.from(await response.arrayBuffer()));
}

/** The first recordings of the test set and their texts. Only the beginning of the archive is downloaded. */
async function recordings(lang) {
	const dir = join(root, "target/check/fleurs", lang);
	mkdirSync(dir, { recursive: true });
	await Promise.all([
		download(`${SOURCE}/${LANGS[lang]}/test.tsv`, join(dir, "test.tsv")),
		download(`${SOURCE}/${LANGS[lang]}/audio/test.tar.gz`, join(dir, "test.tar.gz"), 25_000_000),
	]);
	// tar complains about the cut end of the archive, but unpacks everything before it.
	const unpacked = spawnSync("tar", ["-xvzf", "test.tar.gz"], { cwd: dir, encoding: "utf8" });
	const names = `${unpacked.stdout}${unpacked.stderr}`.match(/[^\s/]+\.wav/g).slice(0, COUNT);
	if (names.length < COUNT) throw new Error(`${lang}: only ${names.length} recordings`);
	const rows = readFileSync(join(dir, "test.tsv"), "utf8").split("\n").map((row) => row.split("\t"));
	return names.map((name) => ({ file: join(dir, "test", name), text: rows.find((row) => row[1] === name)[2] }));
}

const normal = (text) =>
	text.normalize("NFC").toLowerCase().replace(/ё/g, "е").replace(/[’ʼ]/g, "'").replace(/[^\p{L}\p{N}']+/gu, " ").trim();

/** Edit distance. */
function distance(a, b) {
	let row = Array.from({ length: b.length + 1 }, (_, i) => i);
	for (let i = 1; i <= a.length; i++) {
		const next = [i];
		for (let j = 1; j <= b.length; j++)
			next[j] = Math.min(row[j] + 1, next[j - 1] + 1, row[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
		row = next;
	}
	return row[b.length];
}

function measure(items, lang) {
	const output = execFileSync(stt, ["-l", lang, ...items.map((i) => i.file)], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "ignore"],
		maxBuffer: 1 << 26,
	});
	const heard = output.split(/^# .*\r?\n/m).slice(1);
	const sum = { words: 0, wrongWords: 0, chars: 0, wrongChars: 0 };
	items.forEach(({ text }, i) => {
		const [want, got] = [normal(text), normal(heard[i])];
		sum.words += want.split(" ").length;
		sum.wrongWords += distance(want.split(" "), got.split(" "));
		sum.chars += want.length;
		sum.wrongChars += distance([...want], [...got]);
	});
	const percent = (wrong, all) => `${((wrong / all) * 100).toFixed(1)}%`;
	return `WER ${percent(sum.wrongWords, sum.words)}  CER ${percent(sum.wrongChars, sum.chars)}`;
}

const sets = await Promise.all(chosen.map(recordings));
chosen.forEach((lang, i) => {
	console.log(`${lang}  language set    ${measure(sets[i], lang)}`);
	console.log(`${lang}  auto-detection  ${measure(sets[i], "auto")}`);
});
