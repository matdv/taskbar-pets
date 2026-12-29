#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
version=${1:-}
[[ $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || { echo "Usage: ./release.sh 0.1.1"; exit 1; }
[[ $(git branch --show-current) == main && -z $(git status --porcelain) ]] || { echo "Start on a clean main branch."; exit 1; }
git fetch origin main --tags
git merge-base --is-ancestor origin/main HEAD || { echo "Pull main first."; exit 1; }
if git rev-parse --verify --quiet "refs/tags/v$version" >/dev/null; then
    echo "Tag v$version already exists."
    exit 1
fi
python3 - "$version" <<'PY'
from pathlib import Path
import sys, tomllib
manifest = Path('Cargo.toml')
old = tomllib.loads(manifest.read_text())['package']['version']
new = sys.argv[1]
if tuple(map(int,new.split('.'))) <= tuple(map(int,old.split('.'))):
    sys.exit('Choose a higher version than ' + old)
for path, prefix in [(manifest, 'version='), (Path('Cargo.lock'), 'name = "taskbar-pets"\nversion = ')]:
    text = path.read_text()
    assert text.count(prefix + f'"{old}"') == 1
    path.write_text(text.replace(prefix + f'"{old}"', prefix + f'"{new}"'))
PY
cargo test --locked
git commit -m "Release v$version" -- Cargo.toml Cargo.lock
git tag "v$version"
git push --atomic origin main "refs/tags/v$version"
