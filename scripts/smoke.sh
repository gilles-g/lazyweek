#!/usr/bin/env bash
set -euo pipefail

command -v tmux > /dev/null || { echo "tmux is needed to drive the terminal"; exit 1; }

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
workspace="$(mktemp -d)"
session="lazyweek-smoke-$$"

cleanup() {
    tmux -L "$session" kill-server 2> /dev/null || true
    rm -rf "$workspace"
}
trap cleanup EXIT

depot="$workspace/gitlab/planning"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Smoke GIT_AUTHOR_EMAIL=smoke@example.com
export GIT_COMMITTER_NAME=Smoke GIT_COMMITTER_EMAIL=smoke@example.com
git init -q "$depot"
git -C "$depot" commit -q --allow-empty -m "feat: first render - ECR-1"

printf "workspace = '%s'\ncontributor = 'smoke@example.com'\n" "$workspace" > "$workspace/config.toml"

screen() {
    tmux -L "$session" capture-pane -p
}

press() {
    tmux -L "$session" send-keys "$@"
}

expect() {
    for _ in $(seq 50); do
        screen | grep -qF -- "$1" && return
        sleep 0.1
    done

    echo "not on screen: $1"
    screen
    exit 1
}

tmux -L "$session" -f /dev/null new-session -d -x 100 -y 30 \
    "LAZYWEEK_CONFIG='$workspace/config.toml' '$root/target/debug/lazyweek'; echo \"exit code \$?\"; sleep 30"

expect "gitlab/planning"
expect "1 commit · 1 repo"
expect "┌ Grid "

press Enter Enter
expect "feat: first render - ECR-1"

git -C "$depot" commit -q --allow-empty -m "fix: second"
press r
expect "2 commits · 1 repo"

press Right
expect "0 commits · 0 repos"

press q
expect "exit code 0"
screen | grep -qF "┌ Grid " && { echo "the terminal was not restored"; exit 1; }

echo "lazyweek opens, refreshes, navigates and gives the terminal back"
