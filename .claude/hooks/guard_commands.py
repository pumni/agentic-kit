#!/usr/bin/env python3
"""Claude Code PreToolUse hook: deny a small set of high-risk shell commands.

This is a starter guard, not a complete shell parser or security boundary.
"""

from __future__ import annotations

import json
import re
import sys

DENY_PATTERNS = [
    (r"(^|[;&|]\s*)rm\s+-[^;\n]*r[^;\n]*f", "Recursive forced deletion is blocked."),
    (r"\bgit\s+reset\s+--hard\b", "git reset --hard is blocked."),
    (r"\bgit\s+clean\s+-[^;\n]*f", "git clean with force is blocked."),
    (r"\bgit\s+push\b[^;\n]*--force", "Force-push is blocked."),
    (r"\b(?:curl|wget)\b[^;\n]*\|\s*(?:sh|bash|zsh)\b", "Piping downloaded code into a shell is blocked."),
    (r"\b(?:npm|pnpm|yarn)\s+publish\b", "Package publishing requires a separate controlled workflow."),
    (r"\b(?:kubectl|helm)\b[^;\n]*(?:delete|apply|upgrade)\b", "Cluster mutation requires a separate controlled workflow."),
]

def deny(reason: str) -> None:
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    }))

def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except json.JSONDecodeError:
        deny("Hook could not parse tool input; fail closed.")
        return 0

    command = str(payload.get("tool_input", {}).get("command", ""))
    for pattern, reason in DENY_PATTERNS:
        if re.search(pattern, command, flags=re.IGNORECASE):
            deny(reason)
            return 0

    print("{}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
