#!/usr/bin/env bash
set -euo pipefail
umask 077

backup_root=${ATLAS_BACKUP_DIR:?Set ATLAS_BACKUP_DIR}
container=${ATLAS_BACKUP_CONTAINER:?Set ATLAS_BACKUP_CONTAINER}
database=${ATLAS_BACKUP_DATABASE:?Set ATLAS_BACKUP_DATABASE}

mkdir -p -- "$backup_root"
if [[ ! -O "$backup_root" || -L "$backup_root" || "$(stat -c '%a' -- "$backup_root")" != 700 ]]; then
    printf 'Backup directory must belong to the caller and have mode 0700: %s\n' "$backup_root" >&2
    exit 1
fi

timestamp=$(date -u +%Y%m%dT%H%M%SZ)
pending=$(mktemp -d -- "$backup_root/.${timestamp}.XXXXXXXX")
trap 'rm -f -- "$pending/database.dump" "$pending/database.dump.sha256"; rmdir -- "$pending"' EXIT

docker exec --user postgres "$container" pg_dump --no-password --username=postgres \
    --dbname="$database" --format=custom --lock-wait-timeout=5s > "$pending/database.dump"
docker exec -i --user postgres "$container" pg_restore --list < "$pending/database.dump" >/dev/null
(
    cd -- "$pending"
    sha256sum --binary database.dump > database.dump.sha256
)
sync "$pending/database.dump" "$pending/database.dump.sha256" "$pending"

name=${pending##*/}
snapshot="$backup_root/${name#.}"
mv -T -- "$pending" "$snapshot"
trap - EXIT
sync "$backup_root"
printf 'PostgreSQL snapshot saved to %s\n' "$snapshot"
