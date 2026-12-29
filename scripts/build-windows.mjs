// Windows build: npm run build.
// Output: release/voice-dictation_v<version>.exe, release/stt_v<version>.exe and the licenses of what is inside them,
// release/THIRD-PARTY-LICENSES_v<version>.txt
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";

process.chdir(`${import.meta.dirname}/..`);
execFileSync("cargo", ["build", "--release"], { stdio: "inherit" });

const { version } = JSON.parse(readFileSync("package.json", "utf8"));
mkdirSync("release", { recursive: true });
for (const [from, name, ext] of [
	["target/release/voice-dictation.exe", "voice-dictation", "exe"],
	["target/release/stt.exe", "stt", "exe"],
	["THIRD-PARTY-LICENSES.txt", "THIRD-PARTY-LICENSES", "txt"],
]) {
	const file = `release/${name}_v${version}.${ext}`;
	copyFileSync(from, file);
	console.log(file);
}
