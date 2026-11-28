#!/usr/bin/env bash
# This test changes SQL schema/data. Always provision its own disposable database.
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
container_id=''
cleanup() {
  if [[ -n "$container_id" ]]; then
    docker stop --time 5 "$container_id" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

command -v docker >/dev/null || { printf '%s\n' 'Docker is required for the isolated PostgreSQL test.' >&2; exit 1; }
password="$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')"
container_id="$(docker run --detach --rm --publish 127.0.0.1::5432 \
  --env POSTGRES_USER=game2_test --env POSTGRES_DB=game2_test \
  --env "POSTGRES_PASSWORD=$password" postgres:16-alpine)"

ready=false
for ((attempt = 0; attempt < 30; attempt++)); do
  if docker exec "$container_id" pg_isready -h 127.0.0.1 -U game2_test -d game2_test >/dev/null 2>&1; then
    ready=true
    break
  fi
  sleep 1
done
[[ "$ready" == true ]] || { printf '%s\n' 'Temporary PostgreSQL did not become ready.' >&2; exit 1; }
address="$(docker port "$container_id" 5432/tcp)"
port="${address##*:}"
export GAME2_TEST_DATABASE_URL="postgres://game2_test:$password@127.0.0.1:$port/game2_test"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$project_dir/target}"
cd "$project_dir"
test_filter="${1:-postgres_storage::tests::real_postgres_commits_escrow_receipts_deletion_and_rolls_back_sql_failure}"
cargo test --bin tutienpixel-server \
  "$test_filter" \
  -- --exact --nocapture
