#!/bin/sh
set -eu

usage() {
    echo "Usage: $0 /path/to/new-pixel-backup.dump" >&2
    echo "Writes a custom-format PostgreSQL dump from the Compose postgres service." >&2
}

[ "$#" -eq 1 ] || { usage; exit 2; }
destination="$1"
case "$destination" in
    /*) ;;
    *) destination="$(pwd -P)/$destination" ;;
esac

destination_dir=$(dirname "$destination")
destination_name=$(basename "$destination")
case "$destination_name" in
    ''|.|..) usage; exit 2 ;;
esac
[ -d "$destination_dir" ] || { echo "Backup directory does not exist: $destination_dir" >&2; exit 2; }
[ ! -e "$destination" ] && [ ! -L "$destination" ] || {
    echo "Refusing to overwrite an existing backup: $destination" >&2
    exit 2
}

temporary="$destination_dir/.${destination_name}.partial.$$"
(set -C; : > "$temporary") 2>/dev/null || {
    echo "Cannot create a unique temporary backup file beside destination." >&2
    exit 2
}
chmod 600 "$temporary"
cleanup() { [ -z "${temporary:-}" ] || rm -f "$temporary"; }
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

script_dir=$(CDPATH= cd "$(dirname "$0")" && pwd -P)
repo_dir=$(CDPATH= cd "$script_dir/.." && pwd -P)
cd "$repo_dir"

# The archive contains player data. Keep it out of the repository and ensure
# no partial file can be mistaken for a completed backup.
docker compose exec -T postgres sh -ec \
    'exec pg_dump --username="$POSTGRES_USER" --dbname="$POSTGRES_DB" --format=custom --no-owner --no-acl' \
    > "$temporary"
[ -s "$temporary" ] || { echo "pg_dump produced an empty archive." >&2; exit 1; }
docker compose exec -T postgres pg_restore --list < "$temporary" >/dev/null

# A same-directory hard link publishes the validated archive atomically and
# fails rather than replacing a destination created by another process.
ln "$temporary" "$destination" || {
    echo "Could not publish backup without overwriting: $destination" >&2
    exit 1
}
rm -f "$temporary"
temporary=
chmod 600 "$destination"
sha256sum "$destination"
