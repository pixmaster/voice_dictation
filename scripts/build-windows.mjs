// Windows build: npm run build.
// Output: release/voice-dictation_v<version>.exe and release/stt_v<version>.exe
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";

process.chdir(`${import.meta.dirname}/..`);
execFileSync("cargo", ["build", "--release"], { stdio: "inherit" });

const { version } = JSON.parse(readFileSync("package.json", "utf8"));
mkdirSync("release", { recursive: true });
for (const name of ["voice-dictation", "stt"]) {
	const file = `release/${name}_v${version}.exe`;
	copyFileSync(`target/release/${name}.exe`, file);
	console.log(file);
}
