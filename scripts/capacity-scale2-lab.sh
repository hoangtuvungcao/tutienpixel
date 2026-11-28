#!/usr/bin/env bash
# Disposable capacity lab: game + PostgreSQL share one CPU/RAM cgroup.
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
lab_name="${PIXEL_LAB_NAME:-tutienpixel-capacity-lab}"
lab_port="${PIXEL_LAB_PORT:-3181}"
builder_image='tutienpixel-capacity-build:local'
lab_sql="${PIXEL_LAB_SQL:?Set PIXEL_LAB_SQL to the approved frozen database.sql.}"
[[ -f "$lab_sql" ]] || { echo 'Approved frozen SQL file is required.' >&2; exit 2; }
[[ -n "${PIXEL_LAB_BINARY:-}" && -x "$PIXEL_LAB_BINARY" ]] || { echo 'An approved frozen release binary is required; this lab never builds.' >&2; exit 2; }
label='vn.tutienpixel.disposable-capacity-lab'

require_lab() {
  [[ "$(docker inspect --format "{{index .Config.Labels \"$label\"}}" "$lab_name")" == true ]] || {
    echo 'Refusing to operate on a container without the disposable lab label.' >&2
    exit 1
  }
}

case "${1:-status}" in
  start)
    [[ "$lab_port" =~ ^[0-9]{1,5}$ && "$lab_name" =~ ^[a-zA-Z0-9][a-zA-Z0-9_.-]+$ ]] || exit 2
    lab_port_number=$((10#$lab_port))
    (( lab_port_number >= 1024 && lab_port_number <= 65535 )) || {
      echo 'PIXEL_LAB_PORT must be between 1024 and 65535.' >&2
      exit 2
    }
    case "$lab_port_number" in
      3001|3100|3101|5173|5174)
        echo 'Refusing the Pixel game or development port; use a dedicated lab port.' >&2
        exit 2
        ;;
    esac
    lab_port="$lab_port_number"
    if docker container inspect "$lab_name" >/dev/null 2>&1; then
      echo "Container $lab_name already exists; inspect it or explicitly stop the lab first." >&2
      exit 1
    fi
    if [[ -n "${PIXEL_LAB_BINARY:-}" ]]; then
      [[ -f "$PIXEL_LAB_BINARY" && -x "$PIXEL_LAB_BINARY" ]] || {
        echo 'PIXEL_LAB_BINARY must point to an existing executable release binary.' >&2
        exit 2
      }
    elif [[ "${PIXEL_LAB_SKIP_BUILD:-0}" != 1 ]]; then
      docker build --target builder --tag "$builder_image" "$project_dir"
    fi
    lab_dir="$(mktemp -d /tmp/tutienpixel-capacity.XXXXXX)"
    if [[ -n "${PIXEL_LAB_BINARY:-}" ]]; then
      cp -- "$PIXEL_LAB_BINARY" "$lab_dir/server"
    else
      export_name="${lab_name}-binary-export"
      docker create --name "$export_name" "$builder_image" /bin/true >/dev/null
      trap 'docker rm "$export_name" >/dev/null 2>&1 || true' EXIT
      docker cp "$export_name:/out/tutienpixel-server" "$lab_dir/server"
      docker rm "$export_name" >/dev/null
      trap - EXIT
    fi
    cp -- "$lab_sql" "$lab_dir/database.sql"
    chmod 0755 "$lab_dir" "$lab_dir/server"
    # Test credentials only. PostgreSQL is never published on a host port.
    password="$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')"
    docker run --detach --name "$lab_name" \
      --label "$label=true" --label "vn.tutienpixel.lab-dir=$lab_dir" \
      --label "vn.tutienpixel.binary-sha256=$(sha256sum "$lab_dir/server" | cut -d ' ' -f 1)" \
      --label "vn.tutienpixel.sql-sha256=$(sha256sum "$lab_dir/database.sql" | cut -d ' ' -f 1)" \
      --cpus 2 --memory 1792m --memory-swap 1792m --pids-limit 512 \
      --publish "127.0.0.1:$lab_port:3001" \
      --env POSTGRES_USER=pixel_lab --env POSTGRES_DB=pixel_lab \
      --env "POSTGRES_PASSWORD=$password" \
      --mount "type=bind,source=$lab_dir/server,target=/opt/game/server,readonly" \
      --mount "type=bind,source=$project_dir/web,target=/opt/game/web,readonly" \
      postgres:16 >/dev/null
    ready=false
    for ((attempt=0; attempt<60; attempt++)); do
      if docker exec "$lab_name" pg_isready -h 127.0.0.1 -U pixel_lab -d pixel_lab >/dev/null 2>&1; then
        ready=true; break
      fi
      sleep 1
    done
    [[ "$ready" == true ]] || { echo 'Lab PostgreSQL did not become ready.' >&2; exit 1; }
    # Initialize only this new lab database. Place synthetic starter characters
    # in an actual combat map so a 'combat' benchmark cannot idle in the village.
    docker exec --interactive "$lab_name" psql -U pixel_lab -d pixel_lab \
      --set ON_ERROR_STOP=1 --single-transaction < "$lab_dir/database.sql" >/dev/null
    docker exec "$lab_name" psql -U pixel_lab -d pixel_lab --set ON_ERROR_STOP=1 --command \
      "UPDATE pixel.runtime_documents SET document_value = jsonb_set(jsonb_set(jsonb_set(document_value, '{starter,map_id}', '\"thanh_truc_lam\"'), '{starter,spawn_tx}', '10'), '{starter,spawn_ty}', '3') WHERE document_key = 'server_config';" >/dev/null
    docker exec --detach --user postgres \
      --env "DATABASE_URL=postgres://pixel_lab:$password@127.0.0.1:5432/pixel_lab" \
      --env APP_ENV=test --env GAME_BASE_DIR=/opt/game --env BIND_ADDR=0.0.0.0 \
      --env PORT=3001 --env TOKIO_WORKER_THREADS=2 --env RUST_LOG=warn \
      "$lab_name" sh -c 'echo "$$" > /tmp/pixel-capacity-server.pid; exec /opt/game/server > /tmp/pixel-capacity-server.log 2>&1'
    ready=false
    for ((attempt=0; attempt<60; attempt++)); do
      if curl --max-time 2 --fail --silent "http://127.0.0.1:$lab_port/ready" >/dev/null; then
        ready=true; break
      fi
      sleep 1
    done
    [[ "$ready" == true ]] || {
      docker exec "$lab_name" tail -30 /tmp/pixel-capacity-server.log >&2 || true
      echo 'Lab game did not become ready; inspect container processes.' >&2
      exit 1
    }
    echo "Lab ready: http://127.0.0.1:$lab_port"
    echo 'Shared budget: 2 CPU, 1792 MiB RAM, no swap (256 MiB reserved for VPS OS).'
    echo "Temporary release binary: $lab_dir/server"
    ;;
  status)
    require_lab
    docker inspect --format 'CPUs={{.HostConfig.NanoCpus}} Memory={{.HostConfig.Memory}} MemorySwap={{.HostConfig.MemorySwap}} OOMKilled={{.State.OOMKilled}}' "$lab_name"
    docker stats --no-stream "$lab_name"
    docker exec "$lab_name" sh -c 'cat /sys/fs/cgroup/cpu.stat; cat /sys/fs/cgroup/memory.current; cat /sys/fs/cgroup/memory.peak; cat /sys/fs/cgroup/memory.events'
    ;;
  stop)
    require_lab
    lab_dir="$(docker inspect --format '{{index .Config.Labels "vn.tutienpixel.lab-dir"}}' "$lab_name")"
    docker stop --time 30 "$lab_name" >/dev/null
    # -v removes only this disposable container's anonymous PostgreSQL volume.
    docker rm --volumes "$lab_name" >/dev/null
    if [[ "$lab_dir" =~ ^/tmp/tutienpixel-capacity\.[a-zA-Z0-9]+$ && -d "$lab_dir" && ! -L "$lab_dir" ]]; then
      rm -f -- "$lab_dir/server" "$lab_dir/database.sql"
      rmdir -- "$lab_dir" 2>/dev/null || true
    fi
    echo 'Disposed lab container and its temporary PostgreSQL data; existing game services were untouched.'
    ;;
  *) echo 'Usage: bash scripts/capacity-lab.sh {start|status|stop}' >&2; exit 2 ;;
esac
