#!/bin/sh
# Todo skill launcher (no Node required).
#
# The skill carries its own CLI at <skill>/bin/todo[.exe].
# Resolution order:
#   1. $TODO_BIN (if set, it must exist and be executable; never falls back)
#   2. <skill>/bin/todo[.exe]        (bundled with the skill)
#
# Arguments, stdin/stdout/stderr and the exit code pass through unchanged.
# Launcher-level failures print one JSON line to stderr and exit 5.

set -u

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
skill_dir=$(CDPATH= cd -- "$script_dir/.." && pwd)

case "$(uname -s 2>/dev/null || echo unknown)" in
  MINGW* | MSYS* | CYGWIN* | Windows_NT) exe=".exe" ;;
  *) exe="" ;;
esac

json_escape() {
  printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g'
}

fail() {
  code=$1
  message=$2
  searched=$3
  printf '{"ok":false,"error":{"code":"%s","message":"%s","details":{"searched":[%s]}}}\n' \
    "$code" "$(json_escape "$message")" "$searched" >&2
  exit 5
}

searched=""
add_searched() {
  escaped=$(json_escape "$1")
  if [ -z "$searched" ]; then
    searched="\"$escaped\""
  else
    searched="$searched,\"$escaped\""
  fi
}

bin=""
if [ -n "${TODO_BIN:-}" ]; then
  add_searched "TODO_BIN=$TODO_BIN"
  if [ ! -f "$TODO_BIN" ]; then
    fail "BINARY_NOT_FOUND" "TODO_BIN 指向的文件不存在：$TODO_BIN" "$searched"
  fi
  if [ ! -x "$TODO_BIN" ]; then
    fail "LAUNCH_FAILED" "TODO_BIN 指向的程序无法执行：$TODO_BIN" "$searched"
  fi
  bin=$TODO_BIN
else
  candidate="$skill_dir/bin/todo$exe"
  add_searched "$candidate"
  if [ -f "$candidate" ]; then
    if [ ! -x "$candidate" ]; then
      fail "LAUNCH_FAILED" "todo 程序无法执行：$candidate" "$searched"
    fi
    bin=$candidate
  fi
fi

if [ -z "$bin" ]; then
  fail "BINARY_NOT_FOUND" "技能目录里缺少 bin/todo$exe：请重新安装完整技能目录，或设置 TODO_BIN" "$searched"
fi

exec "$bin" "$@"
