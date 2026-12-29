// Installs the built Windows program for the current user: npm run set:app.
// Copies the latest release/voice-dictation*.exe to %LOCALAPPDATA%\Programs\voice-dictation\voice-dictation.exe and adds
// a shortcut to the Startup folder if there is none. The name has no version, so the shortcut survives updates.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";

function fail(message) {
	console.error(message);
	process.exit(1);
}

if (process.platform !== "win32") fail("set:app works only on Windows");

const release = join(import.meta.dirname, "..", "release");
const builds = existsSync(release) ? readdirSync(release).filter((name) => /^voice-dictation.*\.exe$/i.test(name)) : [];
if (!builds.length) fail("no release/voice-dictation*.exe: run npm run build first");
// `npm run build` keeps earlier versions; numeric comparison puts 0.1.10 after 0.1.9.
const latest = builds.sort((a, b) => a.localeCompare(b, "en", { numeric: true })).at(-1);

const dir = join(process.env.LOCALAPPDATA, "Programs", "voice-dictation");
const exe = join(dir, "voice-dictation.exe");
mkdirSync(dir, { recursive: true });
try {
	copyFileSync(join(release, latest), exe);
} catch (error) {
	if (error.code !== "EBUSY" && error.code !== "EPERM") throw error;
	fail(`cannot replace ${exe}: close the program and run the command again`);
}
console.log(`${latest} -> ${exe}`);

const shortcut = join(process.env.APPDATA, "Microsoft/Windows/Start Menu/Programs/Startup", "Voice Dictation.lnk");
if (existsSync(shortcut)) {
	console.log(`shortcut already exists: ${shortcut}`);
} else {
	// The paths go through the environment, so they need no quoting.
	const script = `$ErrorActionPreference = "Stop"
		$link = (New-Object -ComObject WScript.Shell).CreateShortcut($env:LINK_PATH)
		$link.TargetPath = $env:LINK_TARGET
		$link.WorkingDirectory = $env:LINK_DIR
		$link.Save()`;
	execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", script], {
		stdio: "inherit",
		env: { ...process.env, LINK_PATH: shortcut, LINK_TARGET: exe, LINK_DIR: dir },
	});
	console.log(`shortcut created: ${shortcut}`);
}
