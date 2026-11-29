---
name: rusted-knowledge-graph-setup
description: Set up the /rusted-knowledge-graph skill on a fresh clone of Rusted — installs the code-review-graph tool, builds the local graph index and gets its MCP server connected, so /rusted-knowledge-graph runs. Use when /rusted-knowledge-graph reports its tools are missing, on a new machine, or when asked to set up or repair the Rusted graph.
---

# Rusted knowledge graph setup — recreate what git does not carry

`/rusted-knowledge-graph` needs five things. Three arrive with the clone; two are local to each machine and are rebuilt here.

| Piece | Where | In git? |
|---|---|---|
| The skill and its knowledge files | `.claude/skills/rusted-knowledge-graph/` | yes |
| MCP server registration | `.mcp.json` | yes |
| Hooks that keep the graph current | `.claude/settings.json` | yes |
| The `code-review-graph` tool | installed on the machine | **no** — step 2 |
| The graph index | `.code-review-graph/graph.db` | **no** — step 3 (holds absolute paths, so it only works on the machine that built it) |

Work through the steps in order. Say in one line what finished before starting the next. Ask the user before installing anything system-wide (Python, pipx); installing the tool itself is the point of this skill and needs no extra approval once the user has asked for setup.

## 1. Check the clone

From the repo root (the folder holding the workspace `Cargo.toml` and `.mcp.json`):

```bash
git rev-parse --show-toplevel
git ls-files .mcp.json .claude/settings.json .claude/skills/rusted-knowledge-graph/SKILL.md .claude/skills/rusted-knowledge-graph/knowledge/INDEX.md
grep -n "code-review-graph" .gitignore
```

- All four files must be listed. A missing one means the clone is behind: `git pull`, then start again.
- `.gitignore` must contain `.code-review-graph/`. If it does not, stop and tell the user — the index must never be committed.

## 2. Install the tool

Check first:

```bash
command -v code-review-graph && code-review-graph --version
```

The version in use is **2.3.2**. Already installed at that version → skip to step 3.

Otherwise install it into its own environment. Needs Python 3.10 or newer (`python3 --version`). Use the first installer that exists:

```bash
# pipx (preferred)
pipx install "code-review-graph==2.3.2"          # or: pipx install --force "code-review-graph==2.3.2" to change version
pipx ensurepath

# uv, if there is no pipx
uv tool install "code-review-graph==2.3.2"

# neither: install pipx first, with the user's permission
#   macOS:  brew install pipx && pipx ensurepath
#   other:  python3 -m pip install --user pipx && python3 -m pipx ensurepath
```

`ensurepath` changes the shell profile, so a new terminal may be needed. Confirm:

```bash
code-review-graph --version    # code-review-graph 2.3.2
```

If `command -v` still finds nothing, the install directory (usually `~/.local/bin`) is not on `PATH` — say so and give the user the line to add to their shell profile.

## 3. Build the index

From the repo root:

```bash
code-review-graph build
code-review-graph status
```

`status` must show `Files:` above 0 and `Languages:` including `rust`. A few hundred nodes is normal while the engine is young. The index lands in `.code-review-graph/`, which git ignores.

Do not run `code-review-graph install` — it registers the server in the user's global config, and this repo already registers it in `.mcp.json`.

## 4. Pre-approve the MCP server on this machine

A project's `.mcp.json` server does not start until it is approved, and an approval written in the committed `.claude/settings.json` is not honoured. The per-machine file `.claude/settings.local.json` is — and git ignores it (`.claude/*` in `.gitignore`), so this approval never leaves the machine.

Read `.claude/settings.local.json` if it exists. Merge in, keeping every key already there:

```json
{
  "enabledMcpjsonServers": ["code-review-graph"]
}
```

If `enabledMcpjsonServers` is already a list, add `"code-review-graph"` to it rather than replacing it. Then confirm git does not see the file: `git status --short .claude/` must print nothing for it.

## 5. Restart Claude Code

This part is the user's. Tell them, in these words or close to them:

1. Quit this Claude Code session and start a new one **from the repo root** (in VS Code: open the `Rusted` folder itself, not a parent folder).
2. If Claude Code asks whether to trust the folder, trust it — approvals and hooks only apply in a trusted workspace. If it still asks about the `code-review-graph` server, approve it.

The hooks then do their own work: `SessionStart` runs `.claude/skills/rusted-knowledge-graph/refresh-graph.sh`, which builds or updates the index and prints its status; `PostToolUse` updates it after every edit Claude makes.

## 6. Verify, in the new session

1. `/mcp` lists `code-review-graph` as **Connected**. If it shows disabled or failed, enable or reconnect it there.
2. Run `/rusted-knowledge-graph`. It should report graph freshness, the modules, the top flows, the coupling, and that `knowledge/INDEX.md` is loaded.

All pass → setup is done. Report it in one line.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Session start prints `code-review-graph not installed` | The tool is not on `PATH` for Claude Code's shell | Step 2; restart Claude Code from a terminal where `code-review-graph --version` works |
| `/mcp` shows `code-review-graph` failed | Same — the server command is `code-review-graph serve` and must be on `PATH` | As above |
| No `*_tool` tools in the session | Server not approved, or Claude Code started outside the repo root | Start from the repo root; approve it in `/mcp` |
| `status` shows `Files: 0` | `build` never ran, or ran in another folder | `code-review-graph build` from the repo root |
| Stats show an old commit | Index older than the checkout | `code-review-graph update` (or `build` after a large pull) |
| `graph.db` shows in `git status` | `.gitignore` lost its `.code-review-graph/` line | Restore the line; never commit the index |
| Hooks never run | Workspace not trusted, or `.claude/settings.json` missing | Trust the folder; `git pull` |

## What this skill does not do

- It does not write or regenerate the knowledge files — they are in git under `.claude/skills/rusted-knowledge-graph/knowledge/`.
- It does not change `.mcp.json`, `.claude/settings.json` or `.gitignore`. If one is wrong, report it rather than editing it.
