# Telegram API Terms of Service check

- Version checked: `0.3.0-alpha.1` (login, chat list, and read-only history)
- Date: 2026-12-03. The check uses the term summaries below; read the source again
  for changes.
- Source: <https://core.telegram.org/api/terms>
- Related decisions: D-027, D-046

Check again before each release that adds a feature, and when the terms change.

## Findings

| Term | Subject | Result | Evidence |
|---|---|---|---|
| 1.1 | Privacy | OK | No analytics or telemetry. The app has no network code of its own: TDLib does all connections. Debug logs are off by default, stay on the computer, and the folder has mode `0700`. A test checks that `tdlib.log` has no phone number, password, or `api_hash` (D-044). |
| 1.1 | Security guidelines | OK | TDLib implements MTProto and its checks. Telegraph does not change it. |
| 1.2 | New features | OK | None. |
| 1.3 | Basic features work | **Concern 1** | See below. |
| 1.4 | No interference | OK | The app makes no action without the user. It marks as read only the messages that the user sees in the active window. It does not change online or typing status. Secret chats are off on this device (`use_secret_chats` is `false`). |
| 1.5 | No AI use of data | OK | The app does not collect data. Development sessions use test data centers. |
| 2.1 | Own `api_id` | Check by maintainer | The build needs `TELEGRAPH_API_ID` and `TELEGRAPH_API_HASH` (D-012). The repository holds no credentials. |
| 2.2 | Users know that the app uses the Telegram API | OK | The metainfo description (also in the About dialog), the package descriptions, the README, and the phone number page say it. |
| 2.3 | Title | **Concern 2** | The title does not hold the word "Telegram". |
| 2.4 | No official logo | OK | The icon is original: a telegraph key and a speech bubble. |
| 3.1, 3.2 | Monetization | OK | None (D-027). |
| 3.3 | Sponsored messages | OK | Channels show the official sponsored messages, with their information and report actions (M3-10, D-057, D-058). |

## Concerns

### 1. The alpha cannot send messages (1.3)

The user can read messages, but cannot send them. Telegram could say that the
basic features do not work.

Decision (D-046): publish as a pre-release. The release notes say what the build
cannot do, and that the user must keep an official app.

### 2. "Telegraph" is also a Telegram service (2.3)

Telegram runs a publishing service with the name Telegraph (<https://telegra.ph>,
see <https://telegram.org/blog/instant-view>). The app keeps to the text of 2.3,
but users can think that the two are related. Telegram can also object to the
name.

Decision (D-046): keep the name for the alpha. Decide again before 1.0. A new
name changes the app ID, so a change is cheaper before more users install the
app.

## Items for the maintainer

- [ ] The `api_id` in the GitHub Actions secrets is your own, made for Telegraph
      at <https://my.telegram.org>. It is not a sample ID from another project.
- [ ] You can read the messages of the Telegram account that owns the `api_id`.
      Telegram sends breach notices to it. You have 10 days to correct a breach
      (4.1, 4.2).
- [ ] The release files hold the `api_id` and `api_hash`. This is normal for a
      client application, but anyone can extract them.

## Not covered by these terms

- The TDLib database on disk is not encrypted. Only the file permissions protect
  it (mode `0700` on the account folder).
- There is no written privacy statement. Add one before a store listing needs it.
