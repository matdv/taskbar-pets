#!/usr/bin/env bash
set -euo pipefail

tag=$GITHUB_REF_NAME
[[ $tag =~ ^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || exit 0
version=${tag#v}
git merge-base --is-ancestor "$GITHUB_SHA" HEAD
test "$(git rev-parse "$tag^{commit}")" = "$GITHUB_SHA"
test "$(git show "$GITHUB_SHA:Cargo.toml" | python3 -c 'import sys,tomllib; print(tomllib.loads(sys.stdin.read())["package"]["version"])')" = "$version"

manifest=bucket/taskbar-pets.json
old=$(jq -er .version "$manifest")
if [[ $version == "$old" || $(printf '%s\n' "$old" "$version" | sort -V | tail -1) != "$version" ]]; then
    echo "Scoop already has $old. Skipping $version."
    exit 0
fi

mkdir dist
gh run download "$GITHUB_RUN_ID" -n taskbar-pets-windows-latest -D dist
gh run download "$GITHUB_RUN_ID" -n taskbar-pets-ubuntu-24.04 -D dist
mv dist/taskbar-pets dist/taskbar-pets-linux-x86_64
(cd dist && sha256sum taskbar-pets.exe taskbar-pets-linux-x86_64 > SHA256SUMS)
url="https://github.com/$GITHUB_REPOSITORY/releases/download/$tag/taskbar-pets.exe"
hash=$(cut -d' ' -f1 < dist/SHA256SUMS | head -1)
jq --indent 4 --arg version "$version" --arg url "$url" --arg hash "$hash" \
    '.version = $version | .architecture["64bit"] = {url: $url, hash: $hash}' "$manifest" > dist/manifest.json
mv dist/manifest.json "$manifest"

# A retry can finish the bucket commit after a successful release.
if ! gh release view "$tag" >/dev/null 2>&1; then
    gh release create "$tag" --verify-tag --title "TaskbarPets $version" --generate-notes \
        --notes "Windows x64: download taskbar-pets.exe (unsigned). Linux x86-64: download taskbar-pets-linux-x86_64 and make it executable." \
        dist/taskbar-pets.exe dist/taskbar-pets-linux-x86_64 dist/SHA256SUMS
fi
gh release download "$tag" -D verify -p taskbar-pets.exe -p taskbar-pets-linux-x86_64 -p SHA256SUMS
cmp dist/SHA256SUMS verify/SHA256SUMS
(cd verify && sha256sum -c SHA256SUMS)
git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
    commit -m "Update Scoop to $tag" -- "$manifest"
git push origin HEAD:main
