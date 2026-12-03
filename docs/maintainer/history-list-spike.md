# History list spike (task M3-01)

Date: 2026-12-03. Decision: **open** (will be D-024 in `docs/plans/decisions.md`).

## Recommendation

Use a `GtkListView` in normal order (oldest message first). Let `GtkListView` keep the position on
prepend. Add scroll calls only to open a chat and to follow a new message.

This is strategy 1 without its prepend fix-up. The fix-up makes the result worse.

The app must obey three rules:

1. **Open a chat:** call `scroll_to(last)` after you set the model on a view that is already on
   screen. A call before the first allocation has no effect. For a new view, wait for the first
   allocation.
2. **New message while at the bottom:** wait for one painted frame, then call `scroll_to(last)`.
   An immediate call does not reach the new row.
3. **Do not remove the row at the anchor.** Draw the date separator inside the message row, or make
   sure that older messages load before the first row is on screen.

## GTK release notes

GTK 4.18 and 4.20 have no "reverse" mode and no public anchor API for `GtkListView`. The only
scroll API is still `scroll_to` with `GtkScrollInfo` (GTK 4.12). `GtkScrollInfo` cannot set a pixel
offset. The related changes are bug fixes, for example row visibility in GTK 4.19.1 (!8473).
Source: the [GTK NEWS file](https://gitlab.gnome.org/GNOME/gtk/-/raw/main/NEWS).

## How the list keeps its position

`GtkListBase` (the parent of `GtkListView`) always has one anchor item. When the user scrolls, it
picks the item at the same relative height in the viewport as the scroll position:

- At the top, the anchor is the first visible row.
- At the bottom, the anchor is the last row, aligned to the bottom edge.

The anchor follows its item when the model changes. This is why prepend and row growth work without
code. See `gtk/gtklistbase.c` in GTK 4.20.

## Method

- Code: `examples/history_spike.rs`. 10 000 rows, one wrapping label for each row, 1 to 60 words.
  Window of 600 × 700 pixels.
- GTK 4.24.1: the development computer (Wayland, GNOME, NVIDIA Quadro P620, 60 Hz), release build.
- GTK 4.20.4 (the project baseline): Fedora 43 container with Xvfb and software rendering.
- Positions come from the widget bounds after each painted frame (12 frames after each change).
- Keys, wheel and text selection: real X11 events from `xdotool` (GTK 4.20.4 only).
- Screen reader order: the AT-SPI tree, read with `pyatspi` bindings (GTK 4.20.4 only).

Run one case:

```sh
cargo run --release --example history_spike -- <builtin|scroll-to|flipped|upper> <layout|frames|input|hold>
```

The build needs the `TELEGRAPH_API_ID` and `TELEGRAPH_API_HASH` variables, as for each app build.
The `input` mode needs `xdotool` and an X server without a window manager.

## Strategies

| Name | Strategy in the task | What it does on prepend |
|---|---|---|
| Built-in | (added) | Nothing. The anchor of `GtkListBase` does the work. |
| `scroll_to` | 1 | Calls `scroll_to` for the old first visible row. |
| Flipped | 2 | Newest-first model. CSS `transform: scaleY(-1)` on the scrolled window and each row. |
| `upper` | 3 | Adds the change of `upper` to `value`. |

## Results: position

The values are the largest movement of a visible row on screen. 0 px is correct. "Lost" means that
the row left the screen. GTK 4.20.4 and 4.24.1 give the same results (differences of 2 px or less).

| Case | Built-in | `scroll_to` | Flipped | `upper` |
|---|---|---|---|---|
| Open at the bottom, new view (wrong frames of 30) | 1 | 1 | 0 | 30 |
| Open at the bottom, new model in a visible view | 0 | 0 | 0 | 30 |
| Prepend 50 at the top | **0 px** | 0 px | 0 px ¹ | lost |
| Prepend 50 in the middle | **0 px** | 48 px | 0 px | lost |
| Prepend at the top, first row removed | lost | 89 px | 36 px | 36 px |
| Prepend 10 rows below the top, first row removed | **0 px** | 3 px | 0 px | lost |
| Prepend while at the bottom | 0 px | 0 px | 0 px | 0 px |
| Row above the viewport grows by 200 px | 0 px | 0 px | 0 px | 0 px |
| Row cut by the top edge grows | 0 px | 0 px | 0 px | 0 px |
| At the bottom, a visible row grows | 0 px | 0 px | 0 px | 0 px |

¹ One earlier run, before the test method was corrected, showed 35 px.

New message while at the bottom (is the new row at the bottom edge?):

| Method | Built-in, `scroll_to`, `upper` | Flipped |
|---|---|---|
| No fix-up | no | no |
| `scroll_to` at once | no | yes |
| `scroll_to` on `notify::upper` | no | no |
| `scroll_to` after one painted frame | **yes** | yes |
| `value = upper - page` after one painted frame | yes | no (wrong end) |

## Results: input and accessibility

| Criterion | Built-in, `scroll_to`, `upper` | Flipped |
|---|---|---|
| Mouse wheel | correct | **inverted** |
| Up / Down keys | correct | **inverted** |
| Tab / Shift+Tab | older to newer | **newer to older** |
| Page Up / Page Down | correct | **inverted** |
| Home / End | no focus change | no focus change |
| Text selection by drag in one row | correct | correct |
| AT-SPI row order | oldest first | **newest first** (reverse reading order) |

- The AT-SPI tree contains only the 10 rows on screen.
- The AT-SPI dump for `upper` found no rows, because its view does not open correctly.
- No strategy can select text across two rows, because each row has its own label.

## Results: frame times

GTK 4.24.1, 300 frames for each test, programmatic scroll. "Work" is the time from `before-paint`
to `after-paint`. "Interval" is the time between frames. All values are in milliseconds.

| Test | Strategy | Work p50 / p95 / max | Interval p50 / p95 / max | Jumps (largest) |
|---|---|---|---|---|
| 40 px per frame, to older | Built-in | 10.5 / 14.6 / 16.6 | 16.7 / 33.3 / 51.6 | 0 |
| | `scroll_to` | 10.5 / 14.9 / 17.2 | 16.7 / 33.4 / 36.1 | 0 |
| | Flipped | 10.3 / 15.4 / 20.8 | 16.7 / 33.3 / 34.0 | 0 |
| | `upper` | 10.4 / 14.3 / 16.3 | 16.7 / 33.3 / 47.1 | 0 |
| 300 px per frame, to older | Built-in | 11.5 / 18.2 / 23.0 | 17.1 / 33.4 / 44.6 | 0 |
| | `scroll_to` | 12.2 / 18.5 / 20.9 | 18.1 / 33.8 / 45.9 | 0 |
| | Flipped | 11.6 / 18.0 / 21.7 | 17.3 / 33.4 / 45.5 | 4 (54 px) |
| | `upper` | 11.6 / 18.1 / 21.2 | 17.2 / 34.1 / 45.0 | 0 |
| 300 px per frame, to newer | Built-in | 11.5 / 19.3 / 26.2 | 18.4 / 33.4 / 61.1 | 1 (35 px) |
| | `scroll_to` | 12.4 / 20.9 / 24.7 | 19.0 / 33.6 / 46.6 | 1 (35 px) |
| | Flipped | 12.0 / 20.8 / 26.0 | 18.3 / 34.0 / 46.3 | 0 |
| | `upper` | 11.5 / 19.6 / 22.0 | 17.9 / 37.9 / 64.9 | 1 (35 px) |
| 40 px per frame, prepend during scroll | Built-in | 2.6 / 12.9 / 16.5 | 16.7 / 30.8 / 34.3 | 0 |
| | `scroll_to` | 2.6 / 12.5 / 27.8 | 16.7 / 27.4 / 58.2 | 1 (8 px) |
| | Flipped | 2.7 / 13.5 / 17.0 | 16.7 / 20.1 / 52.2 | 0 |
| | `upper` | 2.7 / 12.8 / 34.0 | 16.7 / 32.8 / 34.0 | row lost once |

- The strategy has no clear effect on frame times.
- At 60 Hz, one frame has 16.7 ms. Some frames miss this limit in all strategies (interval p95
  near 33 ms). The interval includes the measurement code of the spike, which reads all row
  widgets for each frame. Task M3-11 must measure again with real message rows.
- The cause of the lower work time in the prepend test is not known.

## Why not the other strategies

- **`scroll_to` fix-up:** it only makes a row visible. It loses the pixel offset (48 px error).
- **Flipped:** wheel, keys and reading order are inverted. Each one needs a workaround. A custom
  wheel handler also replaces the kinetic scrolling of `GtkScrolledWindow`.
- **`upper`:** the list already corrects `value`, so the position is corrected two times. `upper`
  is also only an estimate from the median row height.

## Not tested

- Touchpad or touch kinetic scrolling, also with a prepend during the movement. Test it by hand in
  task M3-08.
- Orca. It is not installed. Only the AT-SPI tree order was checked.
- A method to hide the one wrong frame of a new view.
- `GtkListView` section headers for date separators.
- Frame times on GTK 4.20 with a GPU.
- Real message widgets (avatars, images, formatted text).
