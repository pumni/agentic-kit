#!/usr/bin/env bash

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMMANDS_FILE="${ROOT_DIR}/scripts/project-commands.conf"

if [[ -f "${COMMANDS_FILE}" ]]; then
  # shellcheck source=/dev/null
  source "${COMMANDS_FILE}"
fi

section() {
  printf '\n==> %s\n' "$1"
}

run_if_configured() {
  local label="$1"
  local command="${2:-}"

  if [[ -z "${command}" ]]; then
    printf 'SKIP: %s is not configured.\n' "${label}"
    return 0
  fi

  section "${label}"
  printf '+ %s\n' "${command}"
  bash -lc "${command}"
}

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    printf 'Missing required command: %s\n' "$1" >&2
    return 1
  fi
}
