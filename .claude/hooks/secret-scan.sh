#!/bin/bash
# =============================================================================
# DomlyOS — secret scanner hook (PostToolUse on Edit|Write)
# =============================================================================
# Scans edited/created files for plaintext cloud tokens, API keys, and
# database DSNs. Blocks the edit if a secret is detected (exit 2).
#
# AGENTS.md §4.4: "Global Git pre-commit hooks and Claude Code edit hooks
# scan for and block plaintext cloud tokens, API keys, and database DSNs."
#
# Exit 0 = clean, exit 2 = secret detected (blocks the edit).
# =============================================================================
set -euo pipefail

# Files to scan (passed via stdin or as arguments)
files=()
if [ $# -gt 0 ]; then
    files=("$@")
fi

# Read from stdin if no files provided (Claude Code hook protocol)
if [ ${#files[@]} -eq 0 ]; then
    while IFS= read -r line; do
        [ -n "$line" ] && files+=("$line")
    done
fi

# Secret patterns: grep -E extended regex
secret_patterns='
(aws_access_key_id|aws_secret_access_key|AKIA[0-9A-Z]{16})
(anthropic_api_key|sk-ant-[a-zA-Z0-9-]{20,})
(openai_api_key|sk-[a-zA-Z0-9-]{20,})
(google_api_key|AIza[a-zA-Z0-9_-]{35})
(gcloud_access_key|ya29\.[a-zA-Z0-9_-]+)
(huggingface_token|hf_[a-zA-Z0-9]{20,})
(database_url|postgresql://|mysql://|mongodb(\+srv)?://|redis://|amqp://)
(gitlab_token|glpat-[a-zA-Z0-9_-]{20,})
(stripe_api_key|sk_(live|test)_[a-zA-Z0-9]{20,})
(twilio_api_key|SK[a-zA-Z0-9]{32})
(private_key|-----BEGIN (RSA|OPENSSH|DSA|EC) PRIVATE KEY-----)
(github_token|gh[pousr]_[a-zA-Z0-9]{36,})
(generic_api_key|api[_-]?key\s*[:=]\s*["'"'"']?[a-zA-Z0-9_-]{20,})
'

# Scan each file
for file in "${files[@]}"; do
    if [ ! -f "$file" ]; then
        continue
    fi

    # Skip binary files and key files
    if file "$file" | grep -q 'binary\|password\|key\|credential\|secret'; then
        continue
    fi

    # Scan for secret patterns
    if grep -qE "$secret_patterns" "$file" 2>/dev/null; then
        echo "⚠️  SECRET DETECTED in $file" >&2
        echo "   Blocking edit to prevent secret disclosure." >&2
        echo "   Use 'domlyctl secret exec -- <cmd>' for in-memory injection." >&2
        exit 2
    fi
done

exit 0