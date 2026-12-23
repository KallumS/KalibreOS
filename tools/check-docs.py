#!/usr/bin/env python3
"""Finds links and pictures in the pages that lead nowhere, and pictures no page shows."""
import re, sys
from pathlib import Path

repo = Path(__file__).resolve().parent.parent
name = lambda h: re.sub(r"[^\w\- ]", "", re.sub(r"[*`]", "", h).strip().lower()).replace(" ", "-")
headings = lambda p: {name(h) for h in re.findall(r"^#+ (.+)$", p.read_text(), re.M)}
bad, shown = 0, set()
for page in [*repo.glob("*.md"), *repo.glob("docs/**/*.md")]:
    if page.name.endswith("chat-history.md"): continue   # said once, and left as it was
    words = re.sub(r"```.*?```", "", page.read_text(), flags=re.S)
    for to in re.findall(r"\]\(([^)\s]+)\)", words) + re.findall(r'src="([^"]+)"', words):
        if re.match(r"\w+:", to): continue
        file, _, part = to.partition("#")
        at = (page.parent / file).resolve() if file else page
        if not at.exists() or (part and part not in headings(at)): bad += 1; print(f"{page.relative_to(repo)}: {to}")
        shown.add(at)
for p in sorted(set((repo / "docs/pictures").iterdir()) - shown): bad += 1; print(f"No page shows {p.relative_to(repo)}")
print("Every link leads somewhere." if not bad else f"{bad} wrong."); sys.exit(bad > 0)
