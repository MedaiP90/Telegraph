# Performance

How to measure the chat list, and the results.

**Targets:** no frame longer than 16 ms (60 Hz) during a fast scroll of more than
1000 chats, on a mid-range laptop.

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

## 4. Results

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
