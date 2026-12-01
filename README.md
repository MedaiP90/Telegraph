<div align="center">
  <img src="assets/telegraph.png" alt="Telegraph app icon" width="128" height="128">

  # Telegraph
</div>

Telegraph is an unofficial, native Telegram client for Linux, built with Rust, GTK4 and libadwaita on top of TDLib. It follows the GNOME design guidelines, adapts to desktop and mobile screens, and aims to support the full Telegram feature set. Open source under GPLv3.

Telegraph is an independent project. Telegram does not make or approve it. It uses the Telegram API.

## Status

**Pre-alpha.** The application opens an empty window and starts the Telegram client. You cannot log in or read chats yet. See the [feature matrix](docs/feature-matrix.md) for the plan.

## Screenshots

Screenshots follow when the first chat views are ready.

## Build from source

### Requirements

- Rust (stable, 1.100 or newer), Meson, Ninja
- GTK 4.20 and libadwaita 1.8 (GNOME 49 or newer), with development files
- `gettext` (for the translations)
- API credentials (see [API credentials](#api-credentials))
- LLVM `libc++` at run time. The prebuilt TDLib needs it.

| Distribution | `libc++` package |
|---|---|
| Arch, Manjaro | `libc++` |
| Debian, Ubuntu | `libc++1` |
| Fedora | `libcxx libcxxabi` |
| openSUSE Tumbleweed | `libc++1 libc++abi1` |

To build, the linker also needs the `libc++` development files (Fedora: `libcxx-devel libcxxabi-devel`).

The prebuilt TDLib also needs glibc 2.38 or newer. See [`docs/maintainer/tdlib-compat.md`](docs/maintainer/tdlib-compat.md) for the test results on each distribution.

### Development build

```sh
. scripts/dev-env.sh                     # load .env.local
meson setup _build -Dprofile=development
meson compile -C _build
meson devenv -C _build telegraph
```

The development profile uses the app ID `io.github.MedaiP90.Telegraph.Devel` and a separate data directory. Then it can run next to an installed Telegraph.

### Meson options

| Option | Values | Meaning |
|---|---|---|
| `profile` | `default`, `development` | Release or development build |
| `tdlib` | `download`, `local` | Prebuilt TDLib, or the TDLib in `LOCAL_TDLIB_PATH` |

### Checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

To run `cargo clippy --all-features`, set `LOCAL_TDLIB_PATH` to a TDLib build (the folder with `lib/` and `include/`). Then the build links that TDLib and does not download one. If the variable is empty or not set, the prebuilt TDLib is used.

## API credentials

Every Telegram client needs its own `api_id` and `api_hash`. Telegraph does not ship them. The build of `telegraph-core` fails when they are missing.

1. Log in at <https://my.telegram.org> with your phone number.
2. Open **API development tools** and create an application.
3. Copy `.env.local.example` to `.env.local`. Write your `api_id` and `api_hash` in it.
4. Run `. scripts/dev-env.sh` in each new shell. It exports the values and never prints them.

Rules:

- **Never commit** the credentials. `.env.local` is in `.gitignore`.
- Never post them in issues, logs, or chats.
- Use `TELEGRAPH_USE_TEST_DC=1` to use the Telegram test data centers for tests. Do not test with a production account.

Other values in `.env.local`:

| Variable | Meaning |
|---|---|
| `TELEGRAPH_API_ID`, `TELEGRAPH_API_HASH` | Your credentials (required) |
| `TELEGRAPH_USE_TEST_DC` | `1` uses the Telegram test data centers (default `0`) |
| `TELEGRAPH_TDLIB_VERBOSITY` | TDLib log level, 0 to 5 (default 1) |
| `LOCAL_TDLIB_PATH` | Use a local TDLib build instead of the prebuilt one |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md). All participants follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Telegraph is free software under the [GNU General Public License v3.0 or later](LICENSE).

## Credits

Paper Plane inspired Telegraph. Telegraph is a new, independent application. It does not use code or design from Paper Plane.
