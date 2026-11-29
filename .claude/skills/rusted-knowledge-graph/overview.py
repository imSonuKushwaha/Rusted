"""
The Rusted graph map in one short printout.

Reads the code-review-graph index directly and prints what
/rusted-knowledge-graph reports: graph freshness, modules named by crate and
source file, the most critical flows, the heaviest coupling between modules,
and which knowledge files lag behind the docs they summarise. Flows whose
entry point is a unit test are counted but not listed.

The MCP tool `get_architecture_overview_tool` returns every community member
and every cross-community edge with no option to trim it, so this script
computes the same summary locally and prints only the result.

Run it with the Python that code-review-graph itself runs on, from the repo
root:

    PY=$(head -1 "$(command -v code-review-graph)" | sed 's/^#!//')
    "$PY" .claude/skills/rusted-knowledge-graph/overview.py

Options:
    --flows N     flows to list (default 3)
    --pairs N     coupled module pairs to list (default 8)
"""

import argparse
import json
import subprocess
from collections import Counter
from pathlib import Path

from code_review_graph.tools import community_tools, flows_tools


def git(root, *args):
    """A git command's trimmed output, or "" when git is unavailable."""
    try:
        return subprocess.run(
            ["git", *args], cwd=root, capture_output=True, text=True, check=True
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def relative(path, root):
    """A graph file path as a repo-relative path."""
    try:
        return str(Path(path).resolve().relative_to(root))
    except ValueError:
        return path


def module_of(path, root):
    """
    The crate and source file a file belongs to, e.g. `rusted_lexer/lexer`.
    Files outside `crates/` are named by their repo-relative folder.
    """
    parts = relative(path, root).split("/")
    if len(parts) >= 3 and parts[0] == "crates":
        stem = Path(parts[-1]).stem
        return f"{parts[1]}/{stem}"
    return "/".join(parts[:-1]) or "(repo root)"


_cfg_test_line = {}


def cfg_test_line(path):
    """
    The 1-based line of the first `#[cfg(test)]` in a file, or None. The graph
    does not mark Rust unit tests, so everything below this line is treated as
    test code.
    """
    if path not in _cfg_test_line:
        line_no = None
        try:
            with open(path, encoding="utf-8") as source:
                for number, line in enumerate(source, start=1):
                    if line.strip().startswith("#[cfg(test)]"):
                        line_no = number
                        break
        except OSError:
            pass
        _cfg_test_line[path] = line_no
    return _cfg_test_line[path]


def is_test_node(node):
    """
    Whether a graph node is test code: flagged by the graph, inside a `tests/`
    folder, or placed below the file's `#[cfg(test)]` line.
    """
    if node is None:
        return False
    path = node.file_path or ""
    if node.is_test or "/tests/" in path:
        return True
    test_start = cfg_test_line(path)
    return test_start is not None and (node.line_start or 0) > test_start


def print_knowledge_freshness(root):
    """
    Which knowledge files lag behind the docs they summarise.

    `knowledge/sources.json` maps each knowledge file to its docs. A knowledge
    file is behind when one of its docs was committed after it, or when a doc
    has uncommitted edits while the knowledge file has none. Docs under
    `docs/` that no knowledge file lists are reported too, so a new doc gets
    mapped.
    """
    knowledge_dir = Path(__file__).resolve().parent / "knowledge"
    sources = json.loads((knowledge_dir / "sources.json").read_text())

    def last_commit_time(path):
        out = git(root, "log", "-1", "--format=%ct", "--", path)
        return int(out) if out else 0

    def is_dirty(path):
        return bool(git(root, "status", "--porcelain", "--", path))

    print("\nKNOWLEDGE (area files vs the docs they summarise)")
    behind = []
    for knowledge_file, docs in sources.items():
        knowledge_path = relative(knowledge_dir / knowledge_file, root)
        knowledge_time = last_commit_time(knowledge_path)
        knowledge_dirty = is_dirty(knowledge_path)
        for doc in docs:
            if not (root / doc).exists():
                behind.append(f"{knowledge_file}: listed doc {doc} no longer exists")
            elif is_dirty(doc) and not knowledge_dirty:
                behind.append(f"{knowledge_file}: {doc} has uncommitted edits")
            elif last_commit_time(doc) > knowledge_time and not knowledge_dirty:
                subject = git(root, "log", "-1", "--format=%h %s", "--", doc)
                behind.append(f"{knowledge_file}: {doc} changed later ({subject})")

    mapped = {doc for docs in sources.values() for doc in docs}
    docs_dir = root / "docs"
    unmapped = sorted(
        relative(p, root)
        for p in (docs_dir.rglob("*.md") if docs_dir.exists() else [])
        if relative(p, root) not in mapped
    )

    if not behind and not unmapped:
        print("  every area file is current with its docs")
    for line in behind:
        print(f"  BEHIND  {line}")
    for doc in unmapped:
        print(f"  UNMAPPED  {doc} (add it to knowledge/sources.json)")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--flows", type=int, default=3)
    parser.add_argument("--pairs", type=int, default=8)
    args = parser.parse_args()

    store, root = community_tools._get_store(".")
    root = Path(root).resolve()
    try:
        status = subprocess.run(
            ["code-review-graph", "status", "--repo", str(root)],
            capture_output=True, text=True,
        ).stdout
        stats = dict(
            line.split(": ", 1) for line in status.splitlines() if ": " in line
        )
        built = stats.get("Built at commit", "")
        head = git(root, "rev-parse", "HEAD")
        print("GRAPH")
        print(
            f"  {stats.get('Files', '?')} files, {stats.get('Nodes', '?')} nodes, "
            f"{stats.get('Edges', '?')} edges; updated {stats.get('Last updated', '?')}"
        )
        if built and head and not head.startswith(built):
            changed = git(root, "diff", "--name-only", built, "HEAD")
            code = [f for f in changed.splitlines() if f.endswith(".rs")]
            state = (
                f"STALE: {len(code)} Rust file(s) changed; run `code-review-graph update`"
                if code else "no Rust files changed since, map is current"
            )
            print(f"  built at {built[:12]}, HEAD {head[:12]}: {state}")
        else:
            print(f"  built at {built[:12] or '?'} = HEAD")

        overview = community_tools.get_architecture_overview_func(repo_root=str(root))
        communities = {}
        for community in overview["communities"]:
            files = [m.split("::")[0] for m in community.get("members", [])]
            module = (
                Counter(module_of(f, root) for f in files).most_common(1)[0][0]
                if files else community["name"]
            )
            communities[community["id"]] = {"module": module, "size": community["size"]}

        print("\nMODULES (named by crate/file holding most members)")
        for c in sorted(communities.values(), key=lambda c: -c["size"]):
            print(f"  {c['size']:>4}  {c['module']}")

        pairs = Counter()
        for edge in overview["cross_community_edges"]:
            a, b = edge["source_community"], edge["target_community"]
            if a in communities and b in communities and a != b:
                pairs[tuple(sorted((a, b)))] += 1
        print(f"\nCOUPLING (top {args.pairs} module pairs by cross-module edges)")
        if not pairs:
            print("  no cross-module edges")
        for (a, b), count in pairs.most_common(args.pairs):
            print(f"  {count:>4}  {communities[a]['module']} <-> {communities[b]['module']}")

        flows = flows_tools.list_flows(repo_root=str(root), limit=500)["flows"]
        listed, tests = [], 0
        for flow in flows:
            node = store.get_node_by_id(flow["entry_point_id"])
            if is_test_node(node):
                tests += 1
                continue
            path = node.file_path if node else ""
            listed.append((flow, relative(path, root) if path else "?"))
        print(f"\nFLOWS (top {args.flows} non-test flows by criticality)")
        if not listed:
            print("  none")
        for flow, path in listed[: args.flows]:
            print(
                f"  {flow['criticality']:.2f}  {flow['name']}  "
                f"({flow['node_count']} nodes)  {path}"
            )
        print(f"  {tests} test flow(s) not listed")

        print_knowledge_freshness(root)
    finally:
        store.close()


if __name__ == "__main__":
    main()
