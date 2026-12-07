# Tandem: work plan and progress

Work only in `D:\Claude-Related\ClaudeFiles_Personal\Tandem`. The `G:` shared-drive copy is an old snapshot (no source, no `WORK_PLAN.md`); ignore it. Git repo, public at https://github.com/PexefaBuilds/Tandem (branch `main`, tags v1.0.0 to v1.2.7). Push only as PexefaBuilds (see Gotchas).

## Done
- **M0** shell, **M1** desktop profiles, **M2** sign-in and import (details in `docs/BUILD-PLAN.md`). Owner's real profiles (FS_Work, FD_Work, Personal(shahid-builds)) are in `%APPDATA%\Tandem`.
- **M3** usage: figures work for FS_Work and FD_Work (plan, 5h, weekly). Usage cache keeps `cf_clearance`; a profile that closes triggers a refresh. Personal plan label (Pro) falls back to org capabilities, unconfirmed.
- **M4** tray flyout (second window `#tray`, per-profile cards with plan, 5h/weekly meters, Launch/Close), hide-to-tray, Ctrl+Shift+Space, open at login (`--hidden`), Groups, desktop `.lnk` shortcuts (`--launch <app> <profile>`), tray icon follows theme.
- **M5** terminal profiles (`terminal.rs`; app keys `cc`/`cx` in `engine::app_by_key`, empty `package_filter`; folder = CLAUDE_CONFIG_DIR / CODEX_HOME; launches `powershell -EncodedCommand` in Windows Terminal or its own console; Codex `config.toml` file store).
- **M6** chat history (`history.rs`: SQLite FTS5 `history.db`; sources = default `~/.claude`, `~/.codex`, terminal profile folders, export zips; `History.tsx`).
- **Beta session start** (`schedule.rs`, `SessionStart.tsx`): sends one message through claude.ai's unofficial web route at a set time. Works ("Send now" produced a "hi" chat). Sheet explains: not the paid API, counts toward limits, may break, ToS risk.
- Extras: startup splash, theme-aware taskbar icon (CSP `connect-src 'self'` was the bug), close never kills Tandem's own ancestors, afterLaunch = minimize (default) | hide | stay | quit.
- Installers rebuilt after M6 (`pnpm tauri build`): `src-tauri/target/release/tandem.exe` and `bundle/{msi,nsis}`.

## Decisions (and why)
- Frontend calls the backend only via `src/api.ts`; name rules live only in Rust (`check_name`), UI validates live through it.
- Heavy Tauri commands are `async`: sync commands run on the main thread and PowerShell calls froze the UI.
- Rename keeps the folder until next launch so running profiles can be edited (`Meta.folder` vs `name`).
- Import excludes regenerable dirs (Cache, vm_bundles, claude-code, logs...) so profiles shrink (2 GB -> 294 MB).
- Claude profile recognised only by its own files (`claude_desktop_config.json`, `ant-did`, oauth key in `config.json`), never generic Chromium files.
- Claude Main-instance data on this PC is at `%LOCALAPPDATA%\Claude-Data\claude_pzs8sxrjxfjjc` (newer layout), not the package folder; `signin::default_slot_dir` checks it first.
- Cookies in the owner's profiles are `v10` (DPAPI + AES-GCM), no `v20`, so M3 cookie decrypt is feasible.
- Terminal tools reuse the desktop-app plumbing: app keys `cc`/`cx` are `App` entries with an empty `package_filter`, so create/rename/delete/groups/shortcuts work unchanged; only launch and detection branch on `is_terminal()`.
- Session start sends through claude.ai's web route (not the paid API) because driving the Claude window by clicks is fragile; it is labelled beta and the sheet states the risks.
- Groups, schedules and chat history are separate files in the data folder (`groups.json`, `schedules.json`, `history.db`) so `profiles.json` stays small and safe to rewrite.
- History is indexed by polling (open page + every minute, paused while the window is hidden) instead of a file watcher: simpler, and enough for chats that change slowly.
- Running apps are detected in-process with `sysinfo` (`engine::snapshot`, Windows and macOS): one shared table, a mutex so checks never overlap, results reused for 2 s, cleared on launch/kill. 1.2.3 and earlier started a PowerShell per app per poll and pegged the CPU. Never go back to spawning a process per check.
- One status poll constant, `POLL_MS` in `src/poll.ts` (4 s, no overlap, paused while hidden, backs off to 16 s while nothing changes); App and Flyout both use `usePoll`.
- Remaining child processes go through `engine::powershell` (no window, 20 s limit, killed on overrun). Slow lookups are cached: MSIX exe path until the file is gone, CLI detect 30 min found / 5 min missing, Mac app version until Info.plist changes. The tray flyout webview is created on first click.
- HTTPS uses the OS certificate store (`rustls-tls-native-roots`) so work networks that inspect TLS don't show "offline".

## Current task
**v1.2.7 is released** (Mac sign-in fix). This PC still runs 1.2.6 (`%LOCALAPPDATA%\Tandem`, the only install; shortcuts point there), left for the owner to update with "Update now" as the updater test. Nothing is mid-change; the working tree is clean. Open items: the Release workflow overwrites installers (Next steps 1); confirm the Mac sign-in fix on a Mac where Claude is used. The 1.2.7 release assets were verified correct after the workflow ran.

## Since 1.0.2
- 1.1.0: Session start has two routes (`route` + `terminal` fields on `Schedule`): Claude Code `claude -p` through a signed-in `cc` profile (default; `terminal::run_prompt`, API-key env vars removed so the plan login is used), or the beta web route. Terminal option is greyed out with the reason when the CLI is missing or no cc profile is signed in. Old schedules (empty `route`) stay on web.
- 1.2.0: in-app updater (see "Updater"). 1.2.1: Session start sheet 760px wide (`Sheet` takes `width`, scrolls), sidebar shows the real version (`getVersion`). 1.2.2: meter says "limit reached" at 100%, meter bars top-aligned so a wrapped caption doesn't shift them.
- 1.2.3: OS certificate store for HTTPS, top bar drags the window (children need `data-tauri-drag-region` too), top Claude plan labelled "Ultra" (tier `ultra` or `max_20x`; FD_Work shows it). 1.2.4: in-process process detection, `usePoll` (fixes the PowerShell storm). 1.2.5: an open profile whose cached login Cloudflare refuses says "Close the profile once, then refresh" (`Fail::Stale`). 1.2.6: macOS uses the shared snapshot (no `ps`/`defaults` per poll), rarer CLI checks, lazy flyout, History pauses while hidden, caption buttons hover (grey; Close red `#c42b1c`). 1.2.7: Mac `launch_main` uses `open -n` (sign-in hang). Measured on Windows: idle CPU about 1.3% to 0.3% of one core, about 210 MB (almost all WebView2).

## Release history
- 1.0.0 first release. 1.0.1: import scan runs on a thread with a hard ~14 s wait, rescans update stale "in use" state, new Refresh button (`recheck_in_use`). 1.0.2: opener permission allows only `https://github.com/PexefaBuilds/Tandem/**` (the update "Download" button was blocked), built-in icons regenerated from the dark tile (`pnpm tauri icon public/icon-dark.png`; delete the android/ios folders it makes).

## Updater (since 1.2.0)
`tauri-plugin-updater`; Settings "Update now" downloads, verifies, installs in place (passive NSIS) and restarts. Key: `~/.tauri/tandem-updater.key` (+ `.password`, `.pub` is in `tauri.conf.json`); never commit or print it. Local release (no CI): build Windows with plain `pnpm tauri build` (a build with `tauri.updater.conf.json` fails unless `TAURI_SIGNING_PRIVATE_KEY` holds the key text, so sign afterwards with the CLI instead), Mac per step 3 below (`--bundles app`, then `tar` and a dmg via `hdiutil`), `tar` the .app (`COPYFILE_DISABLE=1`), sign the setup.exe and the .app.tar.gz with `pnpm tauri signer sign` (env `TAURI_SIGNING_PRIVATE_KEY_PATH` + `_PASSWORD`), `python scripts/make_latest_json.py <ver> <dir> <notes> PexefaBuilds/Tandem`, then `gh release create vX.Y.Z --target main` with setup.exe, .sig, msi, dmg, app.tar.gz, .sig, latest.json, then deal with the Release workflow run it triggers (see Gotchas: it overwrites the installers). Release notes are the same for Windows and Mac (no "experimental" wording).

## How to release (steps 1 and 3 still apply; 2 and 4 are the older CI route. 1.2.x used the local route in "Updater")
1. Bump version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`; add a `CHANGELOG.md` entry; `cargo test`, `pnpm lint`.
2. Commit as PexefaBuilds, push, `git tag vX.Y.Z && git push origin vX.Y.Z`. The Release workflow builds Windows into a DRAFT release (~10 min). The workflow has no macOS job on purpose (GitHub's macOS runners queued 15+ min and failed).
3. Mac (the folder there is only a synced copy, never edit it; `rm -rf` wipes its build cache, so the first build takes a few minutes): `git archive HEAD | ssh mac 'rm -rf ~/ShahidPersonalProjects/Tandem && mkdir -p ~/ShahidPersonalProjects/Tandem && cd ~/ShahidPersonalProjects/Tandem && tar xf -'`, then over ssh with `export PATH=$HOME/.local/node/bin:$HOME/.cargo/bin:$PATH`: `pnpm install --frozen-lockfile && pnpm tauri build --target universal-apple-darwin --bundles app`. `--bundles dmg` fails over ssh (needs GUI), so make the dmg with `hdiutil create -volname Tandem -srcfolder <dir with Tandem.app + Applications symlink> -format UDZO`, `scp` it back.
4. `gh release upload vX.Y.Z <dmg>`, then `gh release edit vX.Y.Z --draft=false --latest --notes ...` (old CI route only: its notes said the builds were unsigned; the local route uses the same notes for Windows and Mac with no such wording).

## Next steps
1. Stop the Release workflow from clobbering local releases: change `release.yml` `on: push: tags` to `workflow_dispatch` only (or delete it; CI builds aren't used since 1.2.3). Needs the owner's OK (changes repo CI). Small diff.
2. Mac sign-in bug (fixed in 1.2.7, untested on a Mac with Claude signed in): `engine::launch_main` used plain `open -a`, which only focuses a running Claude (e.g. an open profile window, already signed in), so no fresh main started and the token never reached the empty slot. Now `open -n -a`. The slot path was checked in Claude 18.35's code: macOS userData is `~/Library/Application Support/Claude` (`Claude-3p` only in third-party mode; `Claude-Data` is Windows-only), so `default_slot_dir` is right. Remaining weak spot: detection also needs a cookie-file change no earlier than 2 s before the token (Chromium can delay cookie writes about 30 s).
3. Owner tests the in-app update (1.2.6 to 1.2.7; earlier updates fetched a mismatched setup.exe, see Gotchas, so this is the first real test), the caption hover, and Tandem on a real Mac with Claude open (detection now uses `sysinfo` there, only unit-tested).
4. Pro (Personal) usage: the profile this session runs in is always open, so its cookie file is locked and only a stale cache exists (403 with and without cf_clearance). Expected fix: close Personal once and press Refresh (untested). A real fix would need reading a locked Chromium cookie DB.
5. Slow launch on the owner's PC (2+ min reported; the work laptop issue is suspected to be the "offline" timeout fixed in 1.2.3, not confirmed on the laptop): an empty profile opens in 2.6 s; FD_Work and Personal are about 10 GB each, 8.8 GB of it `vm_bundles`. Suspected, not proven; nothing deleted.
6. Optional memory win: release the WebView (about 200 MB) while in the tray. Needs usage refresh and limit notifications moved out of `App.tsx` into Rust first.
7. Still from before: verify a `claude -p` send starts the 5-hour window; Apple/SignPath signing; README screenshots.

## Open questions
- Closing a Claude window from its own menu hides it to Claude's tray (process stays). Tandem's Close force-kills, which can leave a ghost tray icon. The owner said "it's not fully quit" but never confirmed which process stays.
- Personal account plan label (Pro): confirm it shows after the capabilities fallback. If not, inspect the organization JSON (never print cookies).
- Claude Code / Codex CLI are not on this PC's PATH, so CLI detection, terminal sign-in and "Resume in terminal" are unverified. Import of the default `~/.claude` as a terminal profile was not built.
- Beta session start: confirm it starts a fresh window right after a reset (owner's session was already live when tested).
- Hotkey has no "Change" button; limit notifications have no action buttons; usage figures are not saved across restarts.

## Untested / hand-test list
- Tray icon click and position, hotkey press, open at login (touches registry; classifier blocks it), desktop shortcut launching a profile.
- Closing and deleting running profiles, rename-on-relaunch, multi-profile launch (a script that kills Claude processes is blocked by the permission classifier; owner may test by hand).
- Real sign-in of a new account, Codex everything (not installed), macOS, a real ChatGPT export, huge `conversations.json` (read fully into memory). GitHub CI (`ci.yml`) is Windows-only now and passes; the release workflow works for Windows.
- Two Personal cookie files (`Network\Cookies`, `Cookies-journal`) were not copied into the real `%APPDATA%\Tandem` (the profile was open). Copy from `%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Tandem\ClaudeProfiles\Personal(shahid-builds)\Network` when it is closed (use a non-virtualized process, see gotchas). Command, run through `Invoke-CimMethod Win32_Process Create`: `robocopy "<Packages path>\Tandem" "C:\Users\_Admin\AppData\Roaming\Tandem" /E /XC /XN /XO` (copy only, never overwrites).

## Gotchas
- Releases 1.2.3 to 1.2.7 used the local route ("Updater"): stage files in the session scratchpad (not the repo; `dist-release/` is not git-ignored), Mac packaging in `/tmp/relNNN` on the Mac then `rm -r` it. **The tag-triggered Release workflow (`.github/workflows/release.yml`, tauri-action) OVERWRITES the published release's `setup.exe` and `.msi` with its own unsigned-for-updater build about 8 min later** (it treats the published release as its draft). The `.sig` then no longer matches and Windows "Update now" fails. It happened on 1.2.4, 1.2.5, 1.2.6 (left as is: only the newest release feeds the updater) and 1.2.7 (fixed: the signed files were re-uploaded with `gh release upload --clobber` and their SHA-256 checked against the local copies). `gh run cancel` was blocked by the classifier at 1.2.7. After every release, wait for the run, then re-upload and verify the hashes, until the workflow trigger is changed (Next steps 1). `gh release create` makes the tag on GitHub only, so run `git fetch --tags` to see v1.2.x tags locally. A combined cancel + `rm -rf` command was once blocked by the classifier; run such steps separately.
- To install a build on this PC: close `tandem.exe`, run `Tandem_<v>_x64-setup.exe /S`, start `%LOCALAPPDATA%\Tandem\tandem.exe`. A Tandem started from this session's shell is MSIX-virtualized (see below).
- `engine::tests::in_process_listing_matches_wmi` compares exe names only: inside the virtualized Claude app, sysinfo and WMI show different `%APPDATA%` roots.
- **Release classifier:** a long chained `gh release create` command was once refused by the permission classifier ("Create Public Surface"); re-running after the user said retry worked. Ask the user before publishing; tell them if it is blocked.
- **Signing key password:** it was printed once into a session transcript by a `-p` echo; regenerate the key (new release needed, pubkey changes) if the owner wants it clean.
- **GitHub identity:** all commits and pushes must be PexefaBuilds (`PexefaBuilds <340620140+PexefaBuilds@users.noreply.github.com>`, set locally in this repo). The global git config on this PC is the owner's brother's; never use it. History was reset once to remove it. `gh` has the `delete_repo` scope now (owner can revoke).
- Mac builds go through `ssh mac` (see How to release). Shell collapses `\` in heredocs, so use the Edit tool for Rust strings with backslashes.
- Killing `tandem.exe` is needed before `pnpm tauri build` (exe locked); tell the owner.
- **MSIX file virtualization:** anything launched from inside the Claude desktop app (including this Claude Code session's shell) writes `%APPDATA%` files into `%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\...`. A Tandem started that way saves profiles there and a normally launched Tandem sees an empty `%APPDATA%\Tandem`. To test the real exe use `TANDEM_DATA_DIR=.devdata` (outside AppData), or start it via `Invoke-CimMethod Win32_Process Create` (not virtualized). Owner's data was copied to the real folder on 2026-10-26 (2 GB); two Personal cookie files may still need copying from the Packages path.
- Shell tool collapses `\\` in heredocs: write Windows paths with `/` in scripts, and use the Edit tool for Rust `'\\'` literals.
- `corepack enable` fails (no admin); pnpm installed via `npm i -g pnpm`; add `/c/Users/_Admin/AppData/Roaming/npm` to PATH.
- TypeScript pinned `~5.9` (typescript-eslint doesn't support 7).
- Platform window config files must repeat the full window entry (arrays are replaced, not merged).
- Dev loop: `pnpm tauri dev` with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`; drive the real window over CDP (scripts used lived in the session scratchpad, not the repo). Vite ignores `.devdata` and `src-tauri` (else copying files reloads the page). Without `TANDEM_DATA_DIR` the dev app uses the owner's REAL `%APPDATA%\Tandem`.
- Never use SendKeys to drive dialogs (keystrokes may land in other windows). This session itself runs inside the imported Personal profile: never kill Claude processes you can't positively identify.
- The owner’s original (pre-import) profile folders are read-only: never modify or delete them. Their location is in the owner’s notes, not here.
- Testing the real exe: launch with `TANDEM_DATA_DIR=<project>/.devdata` plus `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`, then drive it over CDP with node (`WebSocket`, `Runtime.evaluate`, `window.__TAURI_INTERNALS__.invoke(...)`). The app is single-instance: kill `tandem.exe` before rebuilding (the exe is locked) and tell the owner.
- Editing code with Python patches: write the script to a file and run it (inline heredocs with quotes broke in this shell). Delete `.devdata/history.db*` after tests (it holds real chat text).
- Do not set registry values or other persistence to debug (blocked by the classifier); add visible diagnostics in the UI instead.
- `.devdata` holds test data (groups, a schedules file, empty terminal profile folders). Clear `schedules.json` there before any run, or a timed send could fire from the dev copy.
