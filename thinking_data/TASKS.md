# Tasks

Only what is open: remove a task when it is done. Decisions and their reasons are in [DECISIONS.md](DECISIONS.md).

## Waiting for the author

- **A real phone.** The Android app has only been tested in an emulator.
- **The menu on Windows.** Look at it in every language: the scripts do not open it, because it takes focus. On Linux the same menu is translated correctly.
- **The Slovak texts.** Have someone who speaks Slovak read them: `text/sk.rs` in three crates and `res/values-sk`.

## Decided not to do

- Support for Android 10 and 11.
- A document for every stage of work: the history is in git. A separate file is only for a large study with its own data.
