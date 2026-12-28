// Raises the patch version on every commit; called by .githooks/pre-commit. To raise minor or major, change the version
// in package.json yourself (`npm version minor --no-git-tag-version`) and stage it: a higher version is kept as it is.
// Changes only the version lines, both in the files and in the index, so other unstaged edits do not get into the commit.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const FILES = {
	"package.json": /("version": ")([\d.]+)/,
	"Cargo.toml": /(\[workspace\.package\]\r?\nversion = ")([\d.]+)/,
	"Cargo.lock": /(name = "stt-\w+"\r?\nversion = ")([\d.]+)/g,
};

const git = (args, input) => execFileSync("git", args, { input, encoding: "utf8" });

function versionIn(file, text) {
	const found = new RegExp(FILES[file].source).exec(text);
	if (!found) throw new Error(`no version in ${file}`);
	return found[2].split(".").map(Number);
}

const committed = versionIn("Cargo.toml", git(["show", "HEAD:Cargo.toml"]));
const staged = versionIn("package.json", git(["show", ":package.json"]));
const [major, minor, patch] = committed;
const raisedByHand = (staged[0] - major || staged[1] - minor || staged[2] - patch) > 0;
const version = (raisedByHand ? staged : [major, minor, patch + 1]).join(".");

for (const file of Object.keys(FILES)) {
	const update = (text) => {
		versionIn(file, text);
		return text.replace(FILES[file], (_, before) => before + version);
	};
	const blob = git(["hash-object", "-w", "--stdin"], update(git(["show", `:${file}`]))).trim();
	git(["update-index", "--cacheinfo", `100644,${blob},${file}`]);
	writeFileSync(file, update(readFileSync(file, "utf8")));
}
console.log(`version ${version}`);
