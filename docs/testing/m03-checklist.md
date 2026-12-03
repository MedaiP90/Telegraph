# Milestone 3 test checklist (`v0.3.0-alpha.1`)

Do this checklist by hand. The two boxes in each row are the two builds:
**AI** = AppImage, **PKG** = one native package. Write the package that you use:
`__________` (distribution: `__________`).

Do each test at desktop width and at 360 × 640 px. Get the files from a
**Pre-release** run with `dry_run` on (see [release.md](../maintainer/release.md)).

Do not copy chat names, messages, phone numbers, or logs into this file or an
issue.

## Exit criteria

### 1. Long histories render without layout errors

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Header: name, picture, and live status | [ ] | [ ] | [ ] | [ ] |
| Bubbles: sender, time, read status, text selection | [ ] | [ ] | [ ] | [ ] |
| Formatting, code blocks, quotes, expandable quotes | [ ] | [ ] | [ ] | [ ] |
| Links open; a hidden address asks first | [ ] | [ ] | [ ] | [ ] |
| Spoilers stay blurred until you select them | [ ] | [ ] | [ ] | [ ] |
| Replies show the original; select it to jump and highlight | [ ] | [ ] | [ ] | [ ] |
| Forward headers, date separators, service messages | [ ] | [ ] | [ ] | [ ] |
| Content without text shows a short description | [ ] | [ ] | [ ] | [ ] |
| Long words, long names, and right-to-left text stay inside | [ ] | [ ] | [ ] | [ ] |

### 2. Smooth scroll in long histories

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Fast scroll up through many pages is smooth | [ ] | [ ] | [ ] | [ ] |
| The view does not jump when a page loads | [ ] | [ ] | [ ] | [ ] |
| A chat with unread messages opens at the first one | [ ] | [ ] | [ ] | [ ] |
| The button with the count and `Ctrl+End` go to the newest message | [ ] | [ ] | [ ] | [ ] |
| Offline: pages load again when the connection returns | [ ] | [ ] | [ ] | [ ] |

### 3. Live updates

Use a second device to send, edit, and delete.

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| A new message shows; the view stays at the bottom | [ ] | [ ] | [ ] | [ ] |
| A new message does not move an older view | [ ] | [ ] | [ ] | [ ] |
| An edit and a delete show at once | [ ] | [ ] | [ ] | [ ] |
| Seen messages, mentions, and reactions become read | [ ] | [ ] | [ ] | [ ] |
| Messages in an inactive window stay unread | [ ] | [ ] | [ ] | [ ] |

### 4. Sponsored messages in channels

Telegram does not show ads in every channel, and not to Premium accounts.

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| An ad shows below the newest message of a channel | [ ] | [ ] | [ ] | [ ] |
| Open the ad, read about it, and report it | [ ] | [ ] | [ ] | [ ] |

## Languages

Start with `LANGUAGE=de`, `es`, `fr`, and `it`. Look at the header, the bubbles,
the separators, the service messages, and the dialogs at 360 px. No text is cut or
breaks the layout.

- [ ] German
- [ ] Spanish
- [ ] French
- [ ] Italian

## Performance

- [ ] [performance.md](performance.md) section 4 is done, and the results meet the
      targets.

## Pre-release on GitHub Releases (after the tag)

- [ ] `v0.3.0-alpha.1` is marked as pre-release and has the release notes.
- [ ] All files of [release.md §6](../maintainer/release.md) are there.
