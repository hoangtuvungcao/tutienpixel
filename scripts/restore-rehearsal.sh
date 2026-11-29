#!/bin/sh
set -eu

usage() {
    echo "Usage: $0 /path/to/pixel-backup.dump" >&2
    echo "Restores only into a fresh, isolated, disposable local PostgreSQL container." >&2
}

[ "$#" -eq 1 ] || { usage; exit 2; }
archive="$1"
case "$archive" in
    /*) ;;
    *) archive="$(pwd -P)/$archive" ;;
esac
[ -f "$archive" ] && [ -s "$archive" ] || {
    echo "Backup archive must be an existing, non-empty regular file: $archive" >&2
    exit 2
}
command -v docker >/dev/null 2>&1 || { echo "Docker is required for an isolated restore rehearsal." >&2; exit 2; }

# This tool deliberately does not read .env, invoke Compose, publish ports,
# mount host data, or join a network. The fixed target can only exist inside
# this newly created throwaway container.
container="pixel-restore-rehearsal-$$-$(date -u +%s)"
cleanup() { docker rm --force "$container" >/dev/null 2>&1 || true; }
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

docker run --detach --rm \
    --name "$container" \
    --network none \
    --memory 512m \
    --cpus 0.5 \
    --tmpfs /var/lib/postgresql/data:rw,nosuid,nodev,size=384m \
    --env POSTGRES_USER=restore_rehearsal \
    --env POSTGRES_PASSWORD=throwaway-local-only-password \
    --env POSTGRES_DB=restore_bootstrap \
    postgres:16-bookworm >/dev/null

ready=false
attempt=0
while [ "$attempt" -lt 60 ]; do
    if docker exec "$container" pg_isready -U restore_rehearsal -d restore_bootstrap >/dev/null 2>&1; then
        ready=true
        break
    fi
    attempt=$((attempt + 1))
    sleep 1
done
[ "$ready" = true ] || { echo "Disposable PostgreSQL did not become ready within 60 seconds." >&2; exit 1; }

docker exec -i "$container" pg_restore --list < "$archive" >/dev/null
existing=$(docker exec "$container" psql --no-psqlrc --username restore_rehearsal --dbname postgres --tuples-only --no-align \
    --command "SELECT EXISTS (SELECT 1 FROM pg_database WHERE datname = 'restore_rehearsal_target')")
[ "$existing" = f ] || {
    echo "Refusing restore: the disposable target database is not new." >&2
    exit 1
}
docker exec "$container" createdb --username restore_rehearsal restore_rehearsal_target
docker exec -i "$container" pg_restore --exit-on-error --no-owner --no-acl \
    --username restore_rehearsal --dbname restore_rehearsal_target < "$archive"

table_count=$(docker exec "$container" psql --no-psqlrc --set ON_ERROR_STOP=1 \
    --username restore_rehearsal --dbname restore_rehearsal_target --tuples-only --no-align \
    --command "SELECT count(*) FROM information_schema.tables WHERE table_schema NOT IN ('information_schema', 'pg_catalog')")
case "$table_count" in
    ''|*[!0-9]*) echo "Restore verification returned an invalid table count." >&2; exit 1 ;;
esac
[ "$table_count" -gt 0 ] || { echo "Restore verification found no application tables." >&2; exit 1; }
echo "Restore rehearsal passed: $table_count application tables restored in an isolated disposable database."
