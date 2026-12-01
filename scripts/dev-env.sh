# SPDX-License-Identifier: GPL-3.0-or-later
# Source this file to export the values of `.env.local`:
#
#   . scripts/dev-env.sh
#
# The script never prints the values. They can include API credentials.

_telegraph_root=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd)
_telegraph_env_file="$_telegraph_root/.env.local"

if [ -f "$_telegraph_env_file" ]; then
  set -a
  # shellcheck disable=SC1090
  . "$_telegraph_env_file"
  set +a
else
  echo "dev-env: $_telegraph_env_file not found. Copy .env.local.example first." >&2
fi

unset _telegraph_root _telegraph_env_file
