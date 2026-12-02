# Milestone 1 test checklist (`v0.1.0-alpha.1`)

Do this checklist by hand. The two boxes in each row are the two builds:
**AI** = AppImage, **PKG** = one native package. Write the package that you use:
`__________` (distribution: `__________`).

Do each test at desktop width and at 360 × 640 px.

## Setup

- Get the files from a **Pre-release** run with `dry_run` on (see
  [release.md](../maintainer/release.md)).
- Test DC: start with `TELEGRAPH_USE_TEST_DC=1`. A test number is
  `99966XYYYY` (`X` = data center, `Y` = any digit). The code is `X` five or six
  times.
- Production: start without the variable. Use your own account.
- To start again with no session, log out from the main menu.
- Do not copy phone numbers, codes, or passwords into this file or an issue.

## Exit criteria

### 1. Each login method works

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Phone + code, test DC | [ ] | [ ] | [ ] | [ ] |
| Phone + code, production | [ ] | [ ] | [ ] | [ ] |
| Email address + email code (if Telegram asks) | [ ] | [ ] | [ ] | [ ] |
| Two-step verification password | [ ] | [ ] | [ ] | [ ] |
| Password recovery by email | [ ] | [ ] | [ ] | [ ] |
| QR code, production (dark style also) | [ ] | [ ] | [ ] | [ ] |
| Registration page: layout and Terms of Service | [ ] | [ ] | [ ] | [ ] |
| Log out, then the phone page shows | [ ] | [ ] | [ ] | [ ] |

A real registration is not tested, because the test DC does not create accounts
(D-040). The test DC possibly does not ask for an email. Then use a production
account with email login, or write "not tested" here: `__________`.

### 2. The session stays after a restart

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Log in, quit, start: no login page | [ ] | [ ] | [ ] | [ ] |
| Log out, quit, start: phone page | [ ] | [ ] | [ ] | [ ] |

### 3. Clear error messages

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Wrong phone number | [ ] | [ ] | [ ] | [ ] |
| Wrong login code | [ ] | [ ] | [ ] | [ ] |
| Wrong password | [ ] | [ ] | [ ] | [ ] |
| Flood wait shows the waiting time (test DC only) | [ ] | [ ] | [ ] | [ ] |
| Network off: banner, then it goes away | [ ] | [ ] | [ ] | [ ] |
| SOCKS5 proxy (`ssh -D`): add, enable, log in | [ ] | [ ] | [ ] | [ ] |

### 4. Pre-release on GitHub Releases (after the tag)

- [ ] `v0.1.0-alpha.1` is marked as pre-release and has the release notes.
- [ ] All files of [release.md §6](../maintainer/release.md) are there.
- [ ] `sha256sum -c SHA256SUMS --ignore-missing` passes for the downloaded files.

### 5. Debug logs

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Preferences → Collect Debug Logs, then log in | [ ] | [ ] | [ ] | [ ] |
| Save Logs… writes the app log and `tdlib.log` | [ ] | [ ] | [ ] | [ ] |
| The saved files have no phone number, code, or password | [ ] | [ ] | [ ] | [ ] |

### 6. Complete login flow in four languages

Start with `LANGUAGE=<code>`. Go through phone, code, password, QR, proxy
dialog, Preferences, and the log out question. Check that no English text shows
and that long text does not break the layout.

| Language | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| German (`de`) | [ ] | [ ] | [ ] | [ ] |
| Spanish (`es`) | [ ] | [ ] | [ ] | [ ] |
| French (`fr`) | [ ] | [ ] | [ ] | [ ] |
| Italian (`it`) | [ ] | [ ] | [ ] | [ ] |

## General

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Install or run on a clean system | [ ] | [ ] | [ ] | [ ] |
| Full login with the keyboard only | [ ] | [ ] | [ ] | [ ] |
| About shows `0.1.0-alpha.1` and "unofficial" | [ ] | [ ] | [ ] | [ ] |
