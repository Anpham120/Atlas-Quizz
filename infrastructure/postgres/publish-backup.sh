#!/usr/bin/env bash
set -euo pipefail
umask 077

if (($# != 2)); then
    printf 'Cách chạy: %s <backup.tar.gz|--staging> <age-recipient-file>\n' "$0" >&2
    exit 1
fi

project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
recipient=$(realpath -e -- "$2")
remote=$(git -C "$project" remote get-url origin)
branch=backups/staging
work=$(mktemp -d)
staging=''
cleanup() {
    if [[ -n $staging ]]; then sudo -n rm -rf -- "$staging"; fi
    rm -rf -- "$work"
}
trap cleanup EXIT

if [[ $1 == --staging ]]; then
    sudo -n systemctl start atlas-quizz-staging-backup.service
    staging=$(sudo -n mktemp -d /tmp/atlas-staging-export.XXXXXXXX)
    source=$(sudo -n python3 "$project/infrastructure/ansible/snapshot.py" export-staging \
        /var/backups/atlas-quizz-staging /etc/atlas-quizz-staging/service.env "$staging")
    archive="$work/staging.tar.gz"
    sudo -n cat -- "$source" > "$archive"
else
    archive=$(realpath -e -- "$1")
fi

python3 "$project/infrastructure/ansible/snapshot.py" extract "$archive" "$work/verified"
git init --quiet --initial-branch "$branch" "$work/repo"
git -C "$work/repo" remote add origin "$remote"
if git -C "$work/repo" ls-remote --exit-code --heads origin "refs/heads/$branch" >/dev/null; then
    git -C "$work/repo" fetch --quiet --depth=1 origin "refs/heads/$branch"
    git -C "$work/repo" reset --quiet --hard FETCH_HEAD
else
    status=$?
    if ((status != 2)); then exit "$status"; fi
fi

cd "$work/repo"
age --encrypt --recipients-file "$recipient" --output "$work/latest.tar.gz.age" "$archive"
mv -- "$work/latest.tar.gz.age" latest.tar.gz.age
sha256sum --binary latest.tar.gz.age > latest.tar.gz.age.sha256
mkdir -p .github/workflows
cp -- "$project/infrastructure/postgres/verify-repo-backup.yml" .github/workflows/verify-staging-backup.yml
git add latest.tar.gz.age latest.tar.gz.age.sha256 .github/workflows/verify-staging-backup.yml
git -c "user.name=$(git -C "$project" config user.name)" \
    -c "user.email=$(git -C "$project" config user.email)" \
    commit --quiet -m "Backup Atlas Quizz staging on $(date -u +%Y-%m-%d)"
git push origin "HEAD:refs/heads/$branch"
