#!/usr/bin/env bash
set -euo pipefail
umask 077

if (($# != 2)); then
    printf 'Cách chạy: %s <backup.tar.gz> <age-recipient-file>\n' "$0" >&2
    exit 1
fi

project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
archive=$(realpath -e -- "$1")
recipient=$(realpath -e -- "$2")
remote=$(git -C "$project" remote get-url origin)
branch=backups/staging
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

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
