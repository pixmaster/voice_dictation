// Release: npm run release, from Windows. Builds all platforms into release/, commits and adds the tag v<version>.
// The files, the commit and the tag have the same version:
// - With changes in the folder, all of them go into the commit "release <version>", except what .gitignore names.
//   The version is raised before the build, by the rules of bump-version.mjs; the commit hook then keeps it.
// - Without changes, the last commit is released as it is, unless its version already has a tag.
// A commit never goes straight to master: there the script creates the branch chore/release-<version>.
// Nothing is pushed. After a failure, fix the cause and run it again: the version is not raised twice.
import { execFileSync, execSync } from "node:child_process";
import { readFileSync, rmSync } from "node:fs";

process.chdir(`${import.meta.dirname}/..`);
const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trimEnd();
const run = (command) => execSync(command, { stdio: "inherit" });

function stop(message) {
	console.error(`\nNot released: ${message}`);
	process.exit(1);
}

const changes = git("status", "--short");
if (changes) {
	console.log(`These changes go into the release commit:\n${changes}\n`);
	git("add", "--all");
	run("node scripts/bump-version.mjs");
}
const { version } = JSON.parse(readFileSync("package.json", "utf8"));
const tag = `v${version}`;
if (git("tag", "--list", tag)) stop(`the tag ${tag} already exists, and there is nothing newer to release.`);

const head = git("rev-parse", "HEAD");
rmSync("release", { recursive: true, force: true });
for (const build of ["build", "build:linux", "build:android"]) {
	try {
		run(`npm run ${build}`);
	} catch {
		stop(`npm run ${build} failed. There is no commit and no tag.`);
	}
}

// The second column is what has changed since `git add`, that is, during the build.
const edited = git("status", "--short").split("\n").filter((line) => line && line[1] !== " ");
if (edited.length) stop(`these files changed during the build, so it may differ from the commit:\n${edited.join("\n")}`);
if (git("rev-parse", "HEAD") !== head) stop("there is a new commit, made during the build.");

if (changes) {
	if (["", "master"].includes(git("branch", "--show-current"))) git("switch", "--create", `chore/release-${version}`);
	run(`git commit -m "release ${version}"`);
}
git("tag", "--annotate", tag, "--message", `Voice Dictation ${version}`);

console.log(`\nReleased ${version}: the files are in release/, the tag is ${tag}. To publish:`);
if (changes) {
	console.log(`  git push -u origin ${git("branch", "--show-current")} ${tag}`);
	console.log("Merge the pull request with a merge commit: after a squash the tag would not be in master.");
} else {
	console.log(`  git push origin ${tag}`);
}
