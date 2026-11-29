---
name: rusted-knowledge-graph
description: Load Rusted context in one step — the code-review-graph map (modules, flows, coupling) plus the engine knowledge (pipeline, crates, lexer, CLI). Use at the start of a session, right after a compact, or when asked for the Rusted graph, an overview of the codebase, or how a part of the engine works.
---

# Rusted knowledge graph — load the codebase map and the engine knowledge

Brings two things into the session: a compact map of Rusted from the code-review-graph index, and the engine knowledge written in `knowledge/` beside this file. The graph finds code, the knowledge explains it, and the files themselves are the truth.

## Steps

Run from the repo root.

1. `get_minimal_context_tool` with `task: "map the Rusted codebase"` — served by the `code-review-graph` MCP server. It confirms the server is connected.
2. The summary script, in one Bash call:

   ```bash
   PY=$(head -1 "$(command -v code-review-graph)" | sed 's/^#!//')
   "$PY" .claude/skills/rusted-knowledge-graph/overview.py
   ```

   It prints graph freshness, the modules named by crate and source file, the heaviest module coupling, the top non-test flows, and which knowledge files lag behind their docs.
3. Read `knowledge/INDEX.md` (`.claude/skills/rusted-knowledge-graph/knowledge/INDEX.md`): what Rusted is, the pipeline, crate states, dependency rules, repo map, commands and which area file covers what.

**Do not call `get_architecture_overview_tool`, `list_communities_tool` or `list_flows_tool` for this summary.** The overview tool returns every member and edge with no way to trim them; the script already covers all three.

Then report to the user, briefly:

- **Graph**: files, nodes, edges, last updated, and whether it is current. If the script says STALE, run `code-review-graph update` and say so.
- **Modules**: a table — crate/file, size, what it covers (use the area files' names).
- **Top 3 flows**: name, criticality, entry file.
- **Coupling**: the heaviest pairs.
- **Knowledge**: one line confirming the index is loaded, naming the area files. If the script lists BEHIND or UNMAPPED lines, list them and offer to update those knowledge files (see `CLAUDE.md` at the repo root for how).

Stop there. Drill into one area only when the user asks.

## Area files — read on demand

Load an area file only when the work touches it; do not read them all up front.

| Work on | Read |
|---|---|
| Tokens, numbers, strings, escapes, punctuators, `newline_before`, lexing errors, spans, `LineIndex` | `knowledge/lexer.md` |
| The `rusted` binary, its commands, output or error rendering | `knowledge/cli.md` |
| Crate boundaries, a new crate, dependency direction, design goals | `knowledge/INDEX.md`, then `docs/ARCHITECTURE.md` |

## Drilling in, when asked

| Question | Tool |
|---|---|
| Where is X? | `semantic_search_nodes_tool` with `query` and `detail_level: "minimal"` (keyword match — the graph has no embeddings) |
| Who calls X, what does X use? | `query_graph_tool` with `pattern` and `target` — patterns are listed in the tool's description |
| What does changing X touch? | `get_impact_radius_tool` with `changed_files` |
| One flow step by step | `get_flow_tool` with `flow_name` (or `flow_id`); `include_source: true` only when the code is needed |
| One module in detail | `get_community_tool` with `community_name` (or `community_id`); leave `include_members` off unless the member list is needed |

## Rules

- **The graph finds code; it does not replace reading it.** Before editing a file, or stating what a file does, open the file itself.
- **A stale graph gives wrong answers.** The script reports it; `code-review-graph update` fixes it. Hooks in `.claude/settings.json` normally keep it current: `refresh-graph.sh` at session start (catches pulls and hand edits), and an incremental update after every edit Claude makes.
- **The knowledge follows the docs.** When a change edits a doc listed in `knowledge/sources.json`, update the mapped knowledge file in the same commit. Code-only changes leave the knowledge alone.
- **Leave no files behind.** If a tool result is too large and gets saved to a file, take what is needed from it with `jq`, then delete that file.
- **If the tools or the script are missing,** the session was not started in the Rusted repo root, or `code-review-graph` is not installed or connected. Say so rather than guessing the map from memory, still read `knowledge/INDEX.md` (it needs no tools), and point the user to `/rusted-knowledge-graph-setup`, which recreates the tool, the index and the server connection on this machine.
