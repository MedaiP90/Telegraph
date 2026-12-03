# Performance

How to measure the chat list and the message history, and the results.

**Targets**, on a mid-range laptop:

- No frame longer than 16 ms (60 Hz) during a fast scroll of more than 1000 chats,
  or of a history of 20 000 messages.
- After the user opens and closes 50 chats, only one history stays in memory, and
  the memory returns close to the baseline.

Do not commit capture files or logs. Do not paste them into an issue or an AI
session: they can contain user data. Record only the numbers here.

## 1. Build for measurements

Use a release build. The numbers of a debug build have no value.

```sh
sudo pacman -S --needed sysprof    # or the package of your distribution
. scripts/dev-env.sh
export RUSTFLAGS="-C force-frame-pointers=yes"
meson setup _build-release --buildtype=release
meson compile -C _build-release
unset RUSTFLAGS
```

Quit all other Telegraph windows first. The release build has the ID of the
installed application, and it uses the same account data. Log in one time:

```sh
meson devenv -C _build-release telegraph
```

Scroll to the end of the list one time, so that all chats and pictures are in the
`TDLib` database. Then quit.

## 2. Record the frame times

1. Connect the charger. Close other heavy applications.
2. Start the recording. Allow the administrator request if it shows.

   ```sh
   meson devenv -C _build-release sysprof-cli --force --use-trace-fd --gtk \
       "$HOME/telegraph-scroll.syscap" -- telegraph
   ```

3. Wait until the chat list shows.
4. Scroll from the top to the end of the list as fast as you can. Use the touchpad
   or the mouse wheel. Then scroll back to the top. Do this three times.
5. Drag the scrollbar from the top to the end and back, three times.
6. Quit Telegraph with `Ctrl+Q`. The recording stops.
7. Open the capture: `sysprof "$HOME/telegraph-scroll.syscap"`.
8. Open the **Marks** page, then its table.
9. Look at the rows of the group `GTK` with the type `Frameclock cycle`. Sort by
   **Duration**.
10. Record the longest duration and the number of rows longer than 16 ms. Ignore
    the frames of the application start.

If a frame is too long:

1. Note if the long row is also in `Frameclock update`, `Frameclock layout`, or
   `Frameclock paint`.
2. Select the long frame in the timeline, then open the call graph.
3. Record the names of the three functions with the most time.

`Frameclock cycle` is the work of the application for one frame. It does not
include the time of the compositor.

## 3. Record memory and idle CPU

1. Start the release build. Scroll to the end of the list, then back to the top.
2. Wait 2 minutes. Do not touch the window.
3. Run these commands:

   ```sh
   ps -o rss= -p "$(pidof telegraph)"               # resident memory in KiB
   top -b -d 60 -n 2 -p "$(pidof telegraph)"        # use %CPU of the second sample
   ```

## 4. Message history

Use a large group or channel with at least 20 000 messages. Do not write its name.

### Frame times

Use the release build of section 1.

1. Start the recording of section 2, step 2, with the file name
   `telegraph-history.syscap`.
2. Open the large chat.
3. Scroll up until the first message of the chat shows. Older pages load during
   the scroll.
4. Scroll down to the newest message.
5. Quit with `Ctrl+Q`. Read the frame times as in section 2, steps 7 to 10.
6. Start the release build again, and do steps 2 to 4. Do not record. After step
   3, and again after step 4, run `ps -o rss= -p "$(pidof telegraph)"`.

The history keeps all loaded messages until the chat closes. The memory grows
during the scroll.

### Memory after 50 chats

1. Start the release build. Open one chat. Wait 1 minute. Record the RSS: this is
   the baseline.
2. Open 50 different chats, one after the other (`Alt+Down`). Scroll up some pages
   in 5 of them.
3. Open the first chat again. Wait 2 minutes. Record the RSS.
4. Do steps 2 and 3 again with the same chats. Record the RSS.

The memory of `TDLib`, of the decoded pictures, and of the allocator does not all
return to the system. A leak shows as a similar growth in each round.

To count the histories, use a development build:

```sh
RUST_LOG=telegraph=debug meson devenv -C _build telegraph 2>&1 | grep 'open histories'
```

Each time a chat opens, `live` must be 1. A growing number is a leak.

### Layout and criticals

Use a development build. A critical warning stops the application.

```sh
G_DEBUG=fatal-criticals meson devenv -C _build telegraph 2>&1 |
    grep -E '(Gtk|Adwaita|GLib|Pango|Gdk)[A-Za-z-]*-(WARNING|CRITICAL)'
```

Open chats of each kind, scroll, jump to a reply, and make the window 360 px wide.
No line must show, for example "allocation smaller than minimum". Press
`Ctrl+Shift+D` for the GTK inspector.

## 5. Results

### Chat list

| Item | Value |
|---|---|
| Date | |
| Commit | |
| Laptop (CPU, GPU, RAM) | |
| Distribution, GTK version, session (Wayland or X11) | |
| Display refresh rate | |
| Chats in the Main list | |
| Memory (RSS) after load | |
| CPU when idle | |
| Longest frame during scroll | |
| Frames longer than 16 ms | |
| Memory (RSS) after the 8 h session | |

### Message history

| Item | Value |
|---|---|
| Date | |
| Commit | |
| Messages in the large chat (about) | |
| Longest frame during scroll | |
| Frames longer than 16 ms | |
| Memory (RSS) before the large chat opens | |
| Memory (RSS) at the first message | |
| Memory (RSS) back at the newest message | |
| Baseline RSS (one chat) | |
| RSS after 50 chats, round 1 | |
| RSS after 50 chats, round 2 | |
| Largest `live` number in the log | |
| Layout warnings and criticals | |
