#!/usr/bin/env bash
# Brings the code-review-graph index up to date at session start, then prints
# its status. Called by the SessionStart hook in .claude/settings.json.
#
#   no tool installed                    -> says so, points to /rusted-knowledge-graph-setup
#   no index, or built on a commit
#   this clone does not have             -> full build
#   new commits, or uncommitted
#   changes under crates/, since the build -> incremental update from that commit,
#                                           flows and modules included
#   otherwise                            -> recompute flows and modules only, since
#                                           edits during a session update the index
#                                           without them (PostToolUse uses --skip-flows)
#
# Always exits 0 so a graph problem never blocks the session.

cd "${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel 2>/dev/null || pwd)}" || exit 0

if ! command -v code-review-graph >/dev/null 2>&1; then
  echo "code-review-graph not installed: run /rusted-knowledge-graph-setup"
  exit 0
fi

status=$(code-review-graph status 2>/dev/null)
built=$(printf '%s\n' "$status" | sed -n 's/^Built at commit: //p')
head=$(git rev-parse HEAD 2>/dev/null)

if [ -z "$status" ] || printf '%s\n' "$status" | grep -q '^Files: 0' \
  || [ -z "$built" ] || ! git cat-file -e "${built}^{commit}" 2>/dev/null; then
  code-review-graph build >/dev/null 2>&1
elif [ "${head#"$built"}" = "$head" ] || [ -n "$(git status --porcelain -- crates)" ]; then
  code-review-graph update --base "$built" >/dev/null 2>&1
else
  code-review-graph postprocess >/dev/null 2>&1
fi

code-review-graph status 2>/dev/null
exit 0
