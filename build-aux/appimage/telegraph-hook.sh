# SPDX-License-Identifier: GPL-3.0-or-later
# AppRun hook. The AppImage mount folder changes on each start, so the compiled-in
# /usr paths do not work.
export TELEGRAPH_RESOURCES_FILE="$APPDIR/usr/share/telegraph/telegraph.gresource"
export TELEGRAPH_LOCALEDIR="$APPDIR/usr/share/locale"
export GSETTINGS_SCHEMA_DIR="$APPDIR/usr/share/glib-2.0/schemas"
