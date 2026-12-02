# SPDX-License-Identifier: GPL-3.0-or-later

i18n = import('i18n')

# Source files use the base ID. The development profile renames it in the installed copies.
desktop_conf = configuration_data()
desktop_conf.set('APP_ID', application_id)
desktop_in = configure_file(
  input: base_id + '.desktop.in',
  output: application_id + '.desktop.in',
  configuration: desktop_conf,
)
desktop_file = i18n.merge_file(
  input: desktop_in,
  output: application_id + '.desktop',
  type: 'desktop',
  po_dir: meson.project_source_root() / 'po',
  install: true,
  install_dir: datadir / 'applications',
)

# D-Bus activation service for the desktop file.
service_conf = configuration_data()
service_conf.set('APP_ID', application_id)
service_conf.set('BINDIR', prefix / get_option('bindir'))
configure_file(
  input: base_id + '.service.in',
  output: application_id + '.service',
  configuration: service_conf,
  install_dir: datadir / 'dbus-1' / 'services',
)

# The metainfo file holds the base ID. `sed` renames it (the dots match any character, which is safe here).
metainfo_in = configure_file(
  input: base_id + '.metainfo.xml',
  output: application_id + '.metainfo.xml.in',
  command: [find_program('sed'), 's/' + base_id + '/' + application_id + '/g', '@INPUT@'],
  capture: true,
)
metainfo_file = i18n.merge_file(
  input: metainfo_in,
  output: application_id + '.metainfo.xml',
  type: 'xml',
  po_dir: meson.project_source_root() / 'po',
  install: true,
  install_dir: datadir / 'metainfo',
)

# The bundle holds the merged metainfo file, so the About dialog reads the translations.
subdir('resources')

# Icons keep their source names. Installation renames them to the profile ID.
install_data(
  'icons/hicolor/scalable/apps' / base_id + '.svg',
  install_dir: datadir / 'icons/hicolor/scalable/apps',
  rename: application_id + '.svg',
)
install_data(
  'icons/hicolor/symbolic/apps' / base_id + '-symbolic.svg',
  install_dir: datadir / 'icons/hicolor/symbolic/apps',
  rename: application_id + '-symbolic.svg',
)

# GSettings schema. The schema ID is the application ID.
schema_conf = configuration_data()
schema_conf.set('APP_ID', application_id)
schema_file = configure_file(
  input: base_id + '.gschema.xml.in',
  output: application_id + '.gschema.xml',
  configuration: schema_conf,
)
install_data(schema_file, install_dir: datadir / 'glib-2.0' / 'schemas')
# Compile the schema in the build directory. `meson devenv` reads it from there.
# (`gnome.compile_schemas` reads the source directory, so it cannot see a generated file.)
custom_target(
  'gschemas',
  input: schema_file,
  output: 'gschemas.compiled',
  command: [find_program('glib-compile-schemas'), '--strict', meson.current_build_dir()],
  build_by_default: true,
)

# Validators. The metainfo and desktop tests check the generated, merged files.
desktop_validate = find_program('desktop-file-validate', required: false)
if desktop_validate.found()
  test('validate-desktop', desktop_validate, args: [desktop_file])
endif

appstreamcli = find_program('appstreamcli', required: false)
if appstreamcli.found()
  test('validate-metainfo', appstreamcli, args: ['validate', '--no-net', metainfo_file])
endif

test(
  'validate-schema',
  find_program('glib-compile-schemas'),
  args: ['--strict', '--dry-run', meson.current_build_dir()],
)

# TDLib is linked into the binary. Its license text ships with every package.
install_data('LICENSE.tdlib', install_dir: datadir / 'licenses' / meson.project_name())
