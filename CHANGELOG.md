# Changelog

## 1.2.9
- Fix: a slow or stuck status check no longer blocks launching a profile or makes the usage refresh time out and show "offline".
- Change: when a network never answers, the profile says "No reply, timed out" instead of "Network unavailable".

## 1.2.8
- New: Tandem reopens the Claude profiles that a Claude update closed (Settings, "Reopen profiles after a Claude update", on by default).

## 1.2.7
- Fix (macOS): signing in a new Claude profile no longer hangs on "Waiting for you to sign in…" when another Claude window is open.

## 1.2.6
- Faster and lighter: macOS no longer starts helper processes on every status check, the Claude Code / Codex CLI check runs far less often, the tray window is created only when first opened, and chat history stops indexing while the window is hidden.
- Fix: the minimize, maximize and close buttons now highlight on hover (close turns red).

## 1.2.5
- Change: a profile that is open in Claude and can't be read now says "Close the profile once, then refresh" instead of "Blocked by Cloudflare".

## 1.2.4
- Fix: Tandem no longer starts PowerShell processes over and over on Windows (it pushed the CPU to 95-99% and flashed console windows). Running apps are now detected inside Tandem itself, in one check, one at a time.
- Change: status checks run every 4 s while the window is visible, pause while it is hidden, and slow down when nothing changes.

## 1.2.3
- Fix: usage refresh no longer reports "offline" on work networks that inspect HTTPS traffic; Tandem now trusts the Windows and macOS certificate store.
- Fix: the top bar can be dragged to move the window.
- Change: the top Claude plan (formerly Max 20x) is labelled "Ultra".

## 1.2.2
- Fix: a usage meter at 100% now says "limit reached" instead of "near limit".
- Fix: a meter whose caption wraps to two lines no longer sits out of line with the other bars.

## 1.2.1
- Fix: the Session start window is wider, so everything fits at the default window size.
- Fix: the sidebar showed a fixed "0.1" under the logo. It now shows the real version.

## 1.2.0
- New: "Update now" in Settings downloads the new version, checks its signature, installs it over the current copy (no uninstall) and restarts Tandem. Windows and macOS. Installs older than 1.2.0 need one manual install of this version first.

## 1.1.0
- New: scheduled session start can now send through Claude Code (`claude -p`) using a signed-in Claude Code profile. It is the default when available, and the web route (beta) stays as the other choice. The Claude Code option is greyed out, with the reason, when the CLI is missing or no profile is signed in.

## 1.0.2
- Fix: the "Download" button after "Check for updates" was blocked and did nothing. It now opens the release page.
- Fix: the built-in app icon (taskbar, pinned shortcut, tray at launch) is now the dark tile, so it is visible on dark taskbars.

## 1.0.1
- Fix: profiles that were open during a scan could not be ticked after you closed them. Rescanning now updates them, and a new Refresh button re-checks which profiles are still open.
- Fix: "Scan this computer" could run for minutes on a slow drive. It now stops after about 14 seconds and the progress estimate matches.

## 1.0.0
First release.
- Run several Claude and Codex desktop accounts side by side, each in its own profile.
- Terminal profiles for Claude Code and Codex CLI.
- Usage limits per profile (5-hour and weekly), tray flyout, groups, desktop shortcuts (Windows), launch at login.
- Searchable chat history across profiles.
- Beta: scheduled session start.
- macOS support: menu-bar item, Terminal / iTerm / Ghostty, Keychain-based usage. Not yet tested on a real Mac.
