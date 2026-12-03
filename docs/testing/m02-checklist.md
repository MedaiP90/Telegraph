# Milestone 2 test checklist (`v0.2.0-alpha.1`)

Do this checklist by hand. The two boxes in each row are the two builds:
**AI** = AppImage, **PKG** = one native package. Write the package that you use:
`__________` (distribution: `__________`).

Do each test at desktop width and at 360 × 640 px.

Do not copy chat names, messages, phone numbers, or logs into this file or an
issue.

## Consistency check

Only a development build has this check. It compares the order of the Main list
with the order of `TDLib`.

```sh
. scripts/dev-env.sh
meson compile -C _build
meson devenv -C _build telegraph 2>&1 | tee "$HOME/telegraph-session.log"
```

`_build` must use `-Dprofile=development`. Press `Ctrl+Shift+K` in the window.
After some seconds, the log shows one of these lines:

- `chat list check: no differences`
- `chat list check: differences found`, with the numbers of missing, extra, and
  misplaced chats.

A chat that moves during the check can show as a difference. Run the check again.
A difference counts only if it shows two times.

## Long session (8 h)

Use an active account with more than 1000 chats.

1. [ ] Start the development build as above. Run the consistency check.
2. [ ] Keep the application open for 8 hours. Let the account receive messages.
3. [ ] During this time, do these actions on a second device and in Telegraph:
   pin, unpin, mute, archive, unarchive, mark as read and unread, write a draft,
   delete a chat, join and leave a group, and change a chat folder.
4. [ ] Suspend the computer one time, and disconnect the network one time.
5. [ ] Compare 10 chats with an official app: order, unread counter, and last
   message. Compare the archive count and the folder counts.
6. [ ] Run the consistency check: no differences.
7. [ ] Record the memory in [performance.md](performance.md).

## Exit criteria

| Test | Desktop AI | Desktop PKG | 360 px AI | 360 px PKG |
|---|---|---|---|---|
| Chat list shows after the login | [ ] | [ ] | [ ] | [ ] |
| A new message moves its chat to the top | [ ] | [ ] | [ ] | [ ] |
| Scroll loads more chats up to the end | [ ] | [ ] | [ ] | [ ] |
| Fast scroll of more than 1000 chats is smooth | [ ] | [ ] | [ ] | [ ] |
| Typing and online status show and go away | [ ] | [ ] | [ ] | [ ] |
| Folders: switch, counters, `Ctrl+1` to `Ctrl+9` | [ ] | [ ] | [ ] | [ ] |
| Archive: open, archive, unarchive, count | [ ] | [ ] | [ ] | [ ] |
| Chat menu: right click, long press, `Menu` key | [ ] | [ ] | [ ] | [ ] |
| Pin, mute, mark as read and unread | [ ] | [ ] | [ ] | [ ] |
| Delete and leave ask for a confirmation | [ ] | [ ] | [ ] | [ ] |
| `Ctrl+Tab`, `Alt+Down`, and their reverse | [ ] | [ ] | [ ] | [ ] |
| Narrow window: list, chat, and back button | [ ] | [ ] | [ ] | [ ] |
| Log out, then log in: the list is correct | [ ] | [ ] | [ ] | [ ] |

## Languages

Start with `LANGUAGE=de`, `es`, `fr`, and `it`. Look at the list, the folders, the
chat menu, and the dialogs at 360 px. No text is cut or breaks the layout.

- [ ] German
- [ ] Spanish
- [ ] French
- [ ] Italian

## Performance

- [ ] [performance.md](performance.md) has all numbers, and they meet the targets.

## Pre-release on GitHub Releases (after the tag)

- [ ] `v0.2.0-alpha.1` is marked as pre-release and has the release notes.
- [ ] All files of [release.md §6](../maintainer/release.md) are there.
