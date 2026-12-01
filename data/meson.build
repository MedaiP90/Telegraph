# SPDX-License-Identifier: GPL-3.0-or-later

# Task 04 adds the desktop file, the metainfo rules, and the validators.
subdir('resources')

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
