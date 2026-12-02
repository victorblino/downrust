#!/usr/bin/env bash
# Markdown release notes for the commits since the last tag, grouped by Conventional Commit type,
# each credited to its GitHub author (@login).
#   scripts/release-notes.sh <new-tag> [<repo>]
set -euo pipefail
tag="$1"
repo="${2:-${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner -q .nameWithOwner)}}"
prev="$(git describe --tags --abbrev=0 2>/dev/null || true)"
range="${prev:+$prev..}HEAD"

feat="" fix="" other=""
declare -A logins
while IFS=$'\t' read -r sha subject; do
  case "$subject" in "chore(release):"*) continue ;; esac
  login="$(gh api "repos/$repo/commits/$sha" -q '.author.login // empty' 2>/dev/null || true)"
  who="${login:+@$login}"
  [ -n "$login" ] && logins[$login]=1
  type="${subject%%:*}"
  type="${type%%(*}"
  type="${type%!}"
  desc="${subject#*: }"
  scope=""
  [[ "$subject" =~ ^[a-z]+\(([^\)]+)\)!?: ]] && scope="**${BASH_REMATCH[1]}:** "
  [ "$desc" = "$subject" ] && { scope=""; type="other"; }
  line="- ${scope}${desc} (${sha:0:7})${who:+ by $who}"$'\n'
  case "$type" in
    feat) feat+="$line" ;;
    fix | perf) fix+="$line" ;;
    *) other+="$line" ;;
  esac
done < <(git log --no-merges --reverse --format='%H%x09%s' "$range")

echo "## What's new"
[ -n "$feat" ] && printf '\n### Features\n\n%s' "$feat"
[ -n "$fix" ] && printf '\n### Fixes\n\n%s' "$fix"
[ -n "$other" ] && printf '\n### Other changes\n\n%s' "$other"
if [ ${#logins[@]} -gt 0 ]; then
  printf '\n### Contributors\n\n'
  for l in $(printf '%s\n' "${!logins[@]}" | sort); do printf -- '- @%s\n' "$l"; done
fi
if [ -n "$prev" ]; then
  printf '\n**Full changelog:** https://github.com/%s/compare/%s...%s\n' "$repo" "$prev" "$tag"
else
  printf '\n**Full changelog:** https://github.com/%s/commits/%s\n' "$repo" "$tag"
fi
