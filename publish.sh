#!/bin/sh
# Builds the site and puts it online: the branch `gh-pages`, which GitHub Pages
# serves, gets a commit with the files of dist/. Takes only what is on GitHub
# already, of this repository and of those that the documentation comes from.
set -e
cd "$(dirname "$0")"
for repository in . ../potion ../web ../postgres; do
    git -C "$repository" fetch -q origin main
    if [ -n "$(git -C "$repository" status --porcelain)" ] ||
        [ "$(git -C "$repository" rev-parse HEAD)" != "$(git -C "$repository" rev-parse FETCH_HEAD)" ]; then
        echo "$repository is not the same as main on GitHub: commit, push or pull first" >&2
        exit 1
    fi
done

cargo test --release --locked --quiet
cargo run --release --locked --quiet -- build

parent=
if git fetch -q origin gh-pages 2>/dev/null; then
    parent=$(git rev-parse FETCH_HEAD)
fi
index=$(mktemp -u)
trap 'rm -f "$index"' EXIT
GIT_INDEX_FILE=$index git --work-tree=dist add --all --force .
tree=$(GIT_INDEX_FILE=$index git write-tree)
if [ -n "$parent" ] && [ "$tree" = "$(git rev-parse "$parent^{tree}")" ]; then
    echo "nothing has changed"
    exit
fi
message="The site from website $(git rev-parse --short HEAD), potion $(git -C ../potion rev-parse --short HEAD), web $(git -C ../web rev-parse --short HEAD), postgres $(git -C ../postgres rev-parse --short HEAD)"
commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "$message")
git push -q origin "$commit:refs/heads/gh-pages"
echo "published: $message"
