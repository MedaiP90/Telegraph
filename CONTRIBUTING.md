# Contributing to Telegraph

Thank you for your help. Read the [Code of Conduct](CODE_OF_CONDUCT.md) first. For the build steps and API credentials, see the [README](README.md).

## Workflow

1. Open an issue before you start a large change.
2. Create a branch from `develop`.
3. Make one focused change for each pull request.
4. Run the checks (see below). Fix all errors.
5. Open a pull request to `develop`.

## Specs and plans

The folder `docs/plans/` holds the specs for the work:

- `00-conventions.md`: rules for all tasks.
- `decisions.md`: the log of design decisions. Read it before you change a design.
- `mNN-name/`: one folder for each milestone. One task file for each feature.

A task file gives the goal, the scope, the acceptance criteria, and the tests. Do the tasks in the order of their numbers. Record each new decision in `decisions.md`. Keep `docs/feature-matrix.md` up to date.

## Code style

- Write code, comments, logs, and docs in English. Use simple, short sentences (Simplified Technical English).
- Rust code follows [`docs/skills/rust-best-practices.md`](docs/skills/rust-best-practices.md).
- GTK code follows [`docs/skills/gtk-apps.md`](docs/skills/gtk-apps.md).
- Put layouts in `.ui` templates. Do not use Blueprint.
- Each source file starts with the SPDX header `GPL-3.0-or-later`.
- Do not use `println!`. Use `tracing`.
- Never log or commit API credentials, phone numbers, login codes, or passwords.

## Checks

Run these before each commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
meson compile -C _build            # when you change Meson, data, or UI files
po/check-translations.sh           # translations
python3 scripts/release-notes.py --self-test
```

When you change data files, also run:

```sh
desktop-file-validate _build/data/*.desktop
appstreamcli validate --no-net data/io.github.MedaiP90.Telegraph.metainfo.xml
glib-compile-schemas --strict --dry-run _build/data
```

## Commit messages

Use the [GNOME Handbook](https://handbook.gnome.org/development/commit-messages.html) format:

```
area: Imperative summary of 72 characters or fewer

Body that explains what changed and why, not how. Wrap lines at
75 characters.

Closes #123
```

`area` is the part of the code, for example `core`, `auth`, `chat-list`, `build`, or `ci`.

## Release notes

Update the `<description>` of the newest `<release>` in `data/io.github.MedaiP90.Telegraph.metainfo.xml` with each user-visible change. Use only `<p>` and `<ul><li>`. The release workflow publishes this text. Preview it with:

```sh
python3 scripts/release-notes.py <version>
```

## Translations

Telegraph has English (source) and four translations: German (`de`), Spanish (`es`), French (`fr`), and Italian (`it`).

**Every change must keep all four languages complete.** The CI fails when a string is untranslated or fuzzy, and a release cannot go out.

1. Wrap each user-visible string in Rust with `gettext`, `ngettext`, or `pgettext`. Mark strings in `.ui` files with `translatable="yes"`. Use one format string with named placeholders. Do not build sentences from parts.
2. Add each new file with translatable strings to `po/POTFILES.in`.
3. Run `po/update-pot.sh`. It updates `po/telegraph.pot` and merges it into each `.po` file.
4. Translate every new, changed, or fuzzy string in `po/de.po`, `po/es.po`, `po/fr.po`, and `po/it.po`.
5. Run `po/check-translations.sh`. It must pass.

Rules for translators:

- Use the informal form of address: German "du", Spanish "tú", French "tu", Italian "tu".
- Follow the glossary of your language in `po/glossary/<lang>.md`.
- Keep placeholders (`{name}`), mnemonics (`_`), and Pango markup exactly. Give all plural forms.
- Do not change a translation that a person made on Weblate, unless the source string changed.

Weblate hosting for native speakers follows in a later release. This file will get the link.

## Security

Do not report security problems in a public issue. Follow [SECURITY.md](SECURITY.md). Do not paste real chat content, real logs, or real user data into an issue or into an AI tool. Use the Telegram test data centers for tests.
