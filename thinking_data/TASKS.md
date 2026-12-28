# Tasks

Only what is open: remove a task when it is done. Decisions and their reasons are in [DECISIONS.md](DECISIONS.md).

## Waiting for the author

- **Language of speech on first launch.** It is always Russian, even when the interface is English. Should it follow the system language too?
- **A real phone.** The Android app has only been tested in an emulator.
- **The menu on Windows.** Look at it in both languages: the scripts do not open it, because it takes focus. On Linux the same menu is translated correctly.

## Can be done without asking

- **Repeatable accuracy measurements.** README has WER and CER for 30 FLEURS recordings per language, but the repository has no script that measures them, so a new version of tinyasr cannot be compared with the current one.

## Decided not to do

- Support for Android 10 and 11.
- A document for every stage of work: the history is in git. A separate file is only for a large study with its own data.
