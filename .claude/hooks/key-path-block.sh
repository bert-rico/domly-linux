#!/bin/bash
# =============================================================================
# DomlyOS — key-path block hook (PreToolUse on Edit|Write)
# =============================================================================
# Blocks agent read/write access to Secure Boot signing keys (AGENTS.md §6.2).
# Exit 2 = blocked.
#
# AGENTS.md §6.2: "Hooks block agent read/write access to Secure Boot signing
# keys."
#
# Exit 0 = allowed, exit 2 = blocked.
# =============================================================================
set -euo pipefail

# Key paths to block (per AGENTS.md §6.2 and docs/security/)
key_paths=()
while IFS= read -r line; do
    [ -n "$line" ] && key_paths+=("$line")
done < <(
    # Read from stdin (Claude Code hook protocol: file paths)
    cat 2>/dev/null || true
)

# Key path patterns to block
key_patterns='
(signing.*\.(key|gpg|pgp|asc)
|secure.?boot.*(key|cert|signature)
|db.*key|disk.*encryption.*key|boot.*key
|key.*db| luks.*key|encryption.*key
|ca.*\.(key|cert|crt|pem)
|private.*key|master.*key
|signing.*key|signing.*cert|signing.*crt
'

# Check each file path
for file in "${key_paths[@]}"; do
    if [ ! -f "$file" ]; then
        continue
    fi

    # Check if the file matches a key path pattern
    if echo "$file" | grep -qE "$key_patterns"; then
        echo "⚠️  BLOCKED: Access to secure boot signing key denied." >&2
        echo "   File: $file" >&2
        echo "   Use 'domlyctl secret exec -- <cmd>' for in-memory injection." >&2
        exit 2
    fi
done

exit 0