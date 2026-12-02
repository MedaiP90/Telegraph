# SPDX-License-Identifier: GPL-3.0-or-later

# The Meson version is the single source of truth. Cargo.toml must match it (checked in CI).
project(
  'telegraph',
  version: '0.1.0-alpha.1',
  meson_version: '>= 1.1',
  license: 'GPL-3.0-or-later',
)

gnome = import('gnome')
fs = import('fs')

dependency('gtk4', version: '>= 4.20')
dependency('libadwaita-1', version: '>= 1.8')
dependency('glib-2.0')
dependency('gio-2.0')

find_program('cargo', required: true)
find_program('glib-compile-resources', required: true)
find_program('glib-compile-schemas', required: true)
find_program('desktop-file-validate', required: false)
find_program('appstreamcli', required: false)

base_id = 'io.github.MedaiP90.Telegraph'
profile = get_option('profile')
version = meson.project_version()

if profile == 'development'
  application_id = base_id + '.Devel'
  # Append the git short hash when git is available.
  git = run_command('git', 'rev-parse', '--short', 'HEAD', check: false)
  hash = git.returncode() == 0 ? '+' + git.stdout().strip() : ''
  version_suffix = '-devel' + hash
else
  application_id = base_id
  version_suffix = ''
endif

prefix = get_option('prefix')
datadir = prefix / get_option('datadir')
pkgdatadir = datadir / meson.project_name()
localedir = prefix / get_option('localedir')

# Tasks 04 and 05 add these directories.
foreach dir : ['data', 'po']
  if fs.exists(dir / 'meson.build')
    subdir(dir)
  endif
endforeach
subdir('src')

# `meson devenv -C _build telegraph` finds the binary and the compiled schemas.
devenv = environment()
devenv.prepend('PATH', meson.project_build_root() / 'src')
devenv.set('GSETTINGS_SCHEMA_DIR', meson.project_build_root() / 'data')
meson.add_devenv(devenv)

gnome.post_install(
  glib_compile_schemas: true,
  gtk_update_icon_cache: true,
  update_desktop_database: true,
)
