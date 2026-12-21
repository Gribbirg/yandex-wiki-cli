#!/bin/sh
set -eu

fail() { printf '%s\n' "$*" >&2; exit 1; }
case $# in
    0) home=$HOME; isolated=no ;;
    2) [ "$1" = --install-home ] && [ -n "$2" ] || fail 'Expected --install-home DIRECTORY'
       home=$2; isolated=yes ;;
    *) fail 'Usage: sh install.sh [--install-home DIRECTORY]' ;;
esac
root=$(CDPATH= cd -P "$(dirname "$0")" && pwd)
case $(uname -s) in
    MINGW*|MSYS*)
        command -v pwsh.exe >/dev/null 2>&1 || fail 'Install PowerShell 7 to run this installer on Windows.'
        if [ "$isolated" = yes ]; then
            exec pwsh.exe -NoProfile -File "$root/install.ps1" -InstallHome "$home"
        fi
        exec pwsh.exe -NoProfile -File "$root/install.ps1" ;;
esac
name=ywiki
src=$root/skills/$name
exe=$root/$name
bin=$home/.local/bin
dest=$bin/$name
agents=$home/.agents/skills/$name
claude=$home/.claude/skills/$name

check_skill() {
    grep -Eq "^name:[[:space:]]+\"?$name\"?[[:space:]]*$" "$1/SKILL.md" || fail "Invalid skill in $1"
}

check_skill "$src"
if [ -f "$root/Cargo.toml" ]; then
    (cd "$root" && cargo build --release --locked --bin "$name" --target-dir target)
    exe=$root/target/release/$name
fi
version=$("$exe" --version)
case $version in "$name "*) ;; *) fail "Cannot verify $exe" ;; esac

if [ -e "$dest" ] || [ -L "$dest" ]; then
    [ -f "$dest" ] && [ -x "$dest" ] && cmp -s "$exe" "$dest" ||
        fail "Back up and move $dest before installing"
fi
for dir in "$agents" "$claude"; do
    if [ -e "$dir" ] || [ -L "$dir" ]; then
        [ -d "$dir" ] && diff -qr "$src" "$dir" ||
            fail "Back up and move $dir before installing"
    fi
done

mkdir -p "$bin" "$(dirname "$agents")" "$(dirname "$claude")"
[ -e "$dest" ] || cp "$exe" "$dest"
for dir in "$agents" "$claude"; do
    [ -d "$dir" ] || cp -R "$src" "$dir"
    check_skill "$dir"
done
[ "$("$dest" --version)" = "$version" ] || fail 'Installed version mismatch'
if [ "$isolated" = no ]; then
    profile=$HOME/.profile
    case ${SHELL:-} in
        */zsh) profile=$HOME/.zshrc ;;
        */bash) profile=$HOME/.bashrc
            if [ -f "$HOME/.bash_profile" ]; then profile=$HOME/.bash_profile; fi ;;
    esac
    line='export PATH="$HOME/.local/bin:$PATH"'
    case :$PATH: in
        *:"$bin":*) ;;
        *) grep -Fqx "$line" "$profile" 2>/dev/null || printf '\n%s\n' "$line" >> "$profile"
           printf 'Restart your shell or run %s\n' "$line" ;;
    esac
fi
printf 'Installed %s at %s with skills in %s and %s\n' "$version" "$dest" "$agents" "$claude"
