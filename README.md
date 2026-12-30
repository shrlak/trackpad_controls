# Trackpad Controls

Hold a key, and your Mac's trackpad becomes a control pad. Slide an edge for
volume or brightness, tap a button along the top, or draw a shape to run
anything you like. Let go, and it's your normal trackpad again.

Free, open source, and it never goes online.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/settings-dark.png">
  <img alt="The settings window, with a drawing of the trackpad and its buttons, sliders and shapes" src="docs/settings-light.png">
</picture>

## Install

You need macOS 14 or later, and a MacBook or a Magic Trackpad.

1. Download **Trackpad-Controls.dmg** from the
   [latest release](https://github.com/shrlak/trackpad_controls/releases/latest),
   open it, and drag the app to Applications.
2. Open it. macOS will say it can't check the app, because the app isn't
   notarized by Apple. Click **Done**, go to System Settings › Privacy &
   Security, scroll down, and click **Open Anyway**.
3. Allow the permission the app asks for. The app needs it to notice the key you
   hold, keep the pointer still and press keys for you. Its name depends on your
   macOS:

   | macOS | In Privacy & Security |
   | --- | --- |
   | 14 to 26 | Accessibility |
   | 27.0 to 27.2 | Device Control and Data Access |
   | 27.3 and later | System & App Protection Override. Add the app with +, then click **Override System Protections**, not Choose Apps |

**After an update**, macOS may show the permission as on while the app still
asks for it. Remove the app from that list with −, then add it again.

## Use

Hold the **right ⌘** key first, then touch the trackpad with one finger.

- **Edges** are sliders: brightness on the left, volume on the right. They can
  also scroll, zoom, switch apps, tabs or desktops, undo and redo, move through
  a track in Music or Spotify, or run two actions of your own. There's one along
  the bottom too.
- **The top** is a row of up to eight buttons. Slide along to change your mind,
  or off the row to cancel.
- **The middle** takes shapes. Draw a circle for Mission Control, or teach it
  your own by drawing them three times. If a drawing isn't a clear match,
  nothing runs.
- **Everything else is the Mac's.** Gestures with two or more fingers, and taps in
  the middle that don't move, work as they always do. A thumb resting along the
  bottom is ignored.

**Try It** in Settings shows where your fingers are and what the app makes of
each touch, without running anything. It's a good way to learn the edges and to
set their size.

In Settings you can also give any app its own layout, start from one of 47 templates,
choose another key or several, and save layouts as files to share.

## Privacy

The app has no network code. Touches are read as they happen and never saved.
Your settings are in
`~/Library/Application Support/io.github.shrlak.trackpad-controls/settings.json`.

## Good to know

- macOS has no public way to read the trackpad from the background, set the
  brightness or tick the trackpad, so the app uses private Apple frameworks. A
  macOS update could break one of those parts, and it's why the app can't be in
  the Mac App Store.
- Displays that macOS can't dim by itself, such as most external ones, can't be
  dimmed from here either.

## Build it yourself

You need [Rust](https://rustup.rs), Node 22 and Xcode's command line tools.

```bash
npm install
```

```bash
npm run tauri dev
```

`npm run tauri build` makes the app and the DMG in `target/release/bundle`.

| Where | What |
| --- | --- |
| `crates/core` | The gesture engine, shape matching, settings and templates. Plain Rust that builds and tests on any system |
| `src-tauri` | The Mac app: touches, keys, volume, the menu bar item ([Tauri](https://tauri.app)) |
| `src/settings`, `src/hud` | The settings window and the on-screen indicator, in React |

`npm run dev` opens the interface in a browser with made-up data. `cargo test`
and `npm test` run the tests. [Making a release](docs/releasing.md) is one
version bump.

## License

[MIT](LICENSE). Inspired by [ZincWolf Trackpad](https://zincwolf.app/trackpad),
and written from scratch. This project isn't connected to ZincWolf or Apple.
