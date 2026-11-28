#!/bin/sh
set -eu

read_secret() {
    secret_path="$1"
    [ -r "$secret_path" ] || {
        echo "Required secret file is missing or unreadable: $secret_path" >&2
        exit 1
    }
    tr -d '\r\n' < "$secret_path"
}

if [ -n "${ADMIN_TOKEN_FILE:-}" ]; then
    ADMIN_TOKEN="$(read_secret "$ADMIN_TOKEN_FILE")"
    export ADMIN_TOKEN
fi

if [ -z "${DATABASE_URL:-}" ]; then
    : "${POSTGRES_USER:?POSTGRES_USER is required when DATABASE_URL is unset}"
    : "${POSTGRES_DB:?POSTGRES_DB is required when DATABASE_URL is unset}"
    : "${POSTGRES_HOST:?POSTGRES_HOST is required when DATABASE_URL is unset}"
    : "${POSTGRES_PORT:=5432}"
    : "${POSTGRES_PASSWORD_FILE:?POSTGRES_PASSWORD_FILE is required when DATABASE_URL is unset}"
    for identifier in "$POSTGRES_USER" "$POSTGRES_DB"; do
        case "$identifier" in
            ''|*[!A-Za-z0-9_-]*)
                echo "POSTGRES_USER and POSTGRES_DB must use URL-safe letters, digits, underscore or dash." >&2
                exit 1
                ;;
        esac
    done
    case "$POSTGRES_PORT" in
        ''|*[!0-9]*) echo "POSTGRES_PORT must be numeric." >&2; exit 1 ;;
    esac
    POSTGRES_PASSWORD="$(read_secret "$POSTGRES_PASSWORD_FILE")"
    case "$POSTGRES_PASSWORD" in
        ''|*[!A-Za-z0-9_-]*)
            echo "POSTGRES_PASSWORD must use URL-safe characters (generate a hex secret)." >&2
            exit 1
            ;;
    esac
    DATABASE_URL="postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@${POSTGRES_HOST}:${POSTGRES_PORT}/${POSTGRES_DB}"
    export DATABASE_URL
fi

# The server initializes its SQL schema and seeds from the embedded bundle.
exec /usr/local/bin/tutienpixel-server "$@"
