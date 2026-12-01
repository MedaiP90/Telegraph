# SPDX-License-Identifier: GPL-3.0-or-later

# Generate config.rs. Cargo reads it from the source tree (git-ignored).
conf = configuration_data()
conf.set_quoted('APP_ID', application_id)
conf.set_quoted('PROFILE', profile)
conf.set_quoted('VERSION', version + version_suffix)
conf.set_quoted('LOCALEDIR', localedir)
conf.set_quoted('PKGDATADIR', pkgdatadir)
conf.set_quoted('RESOURCES_FILE', pkgdatadir / 'telegraph.gresource')

configure_file(input: 'config.rs.in', output: 'config.rs', configuration: conf)
run_command(
  'cp',
  meson.current_build_dir() / 'config.rs',
  meson.current_source_dir() / 'config.rs',
  check: true,
)

# Release build for the default profile, debug build for development.
if profile == 'development'
  cargo_flags = []
  cargo_out_dir = 'debug'
else
  cargo_flags = ['--release']
  cargo_out_dir = 'release'
endif

# The "local" TDLib source needs LOCAL_TDLIB_PATH. The "download" source clears it, so a stray
# variable cannot switch the build.
if get_option('tdlib') == 'local'
  if run_command('sh', '-c', 'test -n "$LOCAL_TDLIB_PATH"', check: false).returncode() != 0
    error('-Dtdlib=local needs the LOCAL_TDLIB_PATH environment variable')
  endif
  tdlib_env = []
else
  tdlib_env = ['env', '-u', 'LOCAL_TDLIB_PATH']
endif

cargo_target_dir = meson.project_build_root() / 'target'

# Run Cargo, then copy the binary to the Meson output.
custom_target(
  'telegraph',
  output: 'telegraph',
  build_always_stale: true,
  build_by_default: true,
  console: true,
  install: true,
  install_dir: get_option('prefix') / get_option('bindir'),
  command: tdlib_env + [
    'sh', '-c',
    'CARGO_TARGET_DIR="$1" cargo build --manifest-path "$2" $3 && cp "$1/$4/telegraph" "$5"',
    'cargo-build',
    cargo_target_dir,
    meson.project_source_root() / 'Cargo.toml',
    ' '.join(cargo_flags),
    cargo_out_dir,
    '@OUTPUT@',
  ],
)
