#!/bin/sh
# Todo skill launcher (no Node required).
#
# Resolves the CLI binary in this order:
#   1. $TODO_BIN (if set, it must exist and be executable; never falls back)
#   2. <skill>/bin/todo[.exe]        (release bundle layout)
#   3. <skill>/../bin/todo[.exe]     (source repo layout: skill/ -> ../bin)
#   4. todo[.exe] on PATH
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
  found_file=""
  for candidate in "$skill_dir/bin/todo$exe" "$skill_dir/../bin/todo$exe"; do
    add_searched "$candidate"
    if [ -f "$candidate" ]; then
      found_file=$candidate
      break
    fi
  done
  if [ -n "$found_file" ]; then
    if [ ! -x "$found_file" ]; then
      fail "LAUNCH_FAILED" "todo 程序无法执行：$found_file" "$searched"
    fi
    bin=$found_file
  fi
  if [ -z "$bin" ]; then
    add_searched "PATH:todo$exe"
    on_path=$(command -v "todo$exe" 2>/dev/null || true)
    if [ -z "$on_path" ] && [ -n "$exe" ]; then
      on_path=$(command -v "todo" 2>/dev/null || true)
    fi
    bin=$on_path
  fi
fi

if [ -z "$bin" ]; then
  fail "BINARY_NOT_FOUND" "找不到 todo 可执行文件：请完整解压发布包并保持 todo/ 目录结构，或设置 TODO_BIN" "$searched"
fi

exec "$bin" "$@"
