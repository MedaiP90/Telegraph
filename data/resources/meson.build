# SPDX-License-Identifier: GPL-3.0-or-later

# The icons keep their source names. The alias in the XML gives them the profile ID.
resources_conf = configuration_data()
resources_conf.set('APP_ID', application_id)
resources_xml = configure_file(
  input: 'resources.gresource.xml.in',
  output: 'resources.gresource.xml',
  configuration: resources_conf,
)

# The gresource is installed to pkgdatadir. `config::RESOURCES_FILE` points to it.
gnome.compile_resources(
  'telegraph',
  resources_xml,
  source_dir: [meson.current_source_dir(), meson.project_build_root() / 'data'],
  dependencies: metainfo_file,
  gresource_bundle: true,
  build_by_default: true,
  install: true,
  install_dir: pkgdatadir,
)

# `meson devenv` runs the app from the build directory without an install.
devenv_resources = environment()
devenv_resources.set('TELEGRAPH_RESOURCES_FILE', meson.current_build_dir() / 'telegraph.gresource')
meson.add_devenv(devenv_resources)
