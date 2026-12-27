#!/bin/sh
# Runs the command in the first line of each .out file under samples/ and
# compares what it prints with the rest of the file. With --write it writes the
# files anew. Needs `potion` and Erlang on the PATH, and Elixir's `lib` folder
# in ERL_LIBS.
cd "$(dirname "$0")/samples" || exit 1
built=$(mktemp -d)
trap 'rm -r "$built"' EXIT
failed=0
for out in *.out */*.out; do
    command=$(sed -n '1s/^\$ //p' "$out")
    case $command in
        "potion run"*) run="$command -o $built" ;;
        *) run=$command ;;
    esac
    # The compiler names files with their whole path in a project.
    now=$(cd "$(dirname "$out")" && echo "\$ $command" && sh -c "$run" 2>&1 | sed "s|$(pwd)/||")
    if [ "$1" = --write ]; then
        echo "$now" >"$out"
    elif [ "$now" != "$(cat "$out")" ]; then
        echo "$out: the command now prints"
        echo "$now"
        failed=1
    fi
done
exit $failed
