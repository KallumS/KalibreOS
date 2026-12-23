#!/usr/bin/env python3
"""Writes a conversation with Claude Code out as a page.

    tools/export-chat.py TRANSCRIPT.jsonl docs/sessions/DATE-chat-history.md "Title" "What it covers." [SINCE]

What was said is there in full; each thing Claude did is one line. Left out:
the notes the machinery adds, email addresses, keys, names of models, and
folders that were only Claude's. SINCE (2026-12-23T08:00, UTC) leaves out what
came before. This repository is public: read the page before it's pushed.
"""
import json, re, sys

src, out, title, about = sys.argv[1:5]
since = sys.argv[5] if len(sys.argv) > 5 else ""
HIDE = [
    (re.compile(r"<system-reminder>.*?</system-reminder>", re.S), ""),
    (re.compile(r"[\w.%+-]+@[\w-]+(\.[\w-]+)*\.[a-z]{2,}", re.I), "(email removed)"),
    (re.compile(r"-----BEGIN [A-Z ]*KEY-----.*?-----END [A-Z ]*KEY-----", re.S), "(key removed)"),
    (re.compile(r"\b(gh[pousr]_|github_pat_|sk-|xox[bp]-|AKIA)[\w-]{12,}"), "(key removed)"),
    (re.compile(r"(Bearer )[\w-]{16,}"), r"\1(key removed)"),
    (re.compile(r"\bclaude-(opus|sonnet|haiku|fable)[\w.-]*", re.I), "Claude"),
    (re.compile(r"\bClaude (Opus|Sonnet|Haiku|Fable)( [\d.]+)?", re.I), "Claude"),
    (re.compile(r"/tmp/claude-\d+/[\w/-]*scratchpad"), "(scratch)"),
    (re.compile(r"/home/user/(kallums/)?(KalibreOS/)?"), ""),
]

def clean(t):
    for what, instead in HIDE: t = what.sub(instead, t)
    return t.strip()

def when(d): return d.get("timestamp", "")[:16].replace("T", " ")

def did(b):
    p = b.get("input") or {}
    what = next((p[k] for k in ("description", "caption", "file_path", "subject", "query", "method") if isinstance(p.get(k), str)), None)
    if what is None: what = next((str(v) for v in p.values() if isinstance(v, (str, int))), "")
    what = clean(" ".join(what.split()))
    return f"- *{b['name']}*: {what if len(what) <= 140 else what[:139] + '…'}"

page, seen, count = [], set(), {"you": 0, "Claude": 0, "did": 0}
last = None
def say(who, d, text, note=""):
    global last
    if last in ("did", "small"): page.append("")
    text = re.sub(r"^(#+) ", r"##\1 ", text, flags=re.M)
    page.append(f"## {who} ({when(d)}{note})\n\n{text}\n" if text else f"## {who} ({when(d)}{note})\n")
    last = "said"

def words(c): return c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c if b.get("type") == "text")
# Written into the conversation as if by the person, but not by them.
machine = re.compile(r"^(<task-notification>|\[SYSTEM NOTIFICATION|\[Image|This session is being continued|Stop hook feedback|<command-|<local-command|Caveat:)")

for raw in open(src):
    d = json.loads(raw)
    if d.get("uuid") in seen or d.get("isSidechain"): continue
    seen.add(d.get("uuid"))
    if since and d.get("timestamp", "") < since: continue
    kind, a = d.get("type"), d.get("attachment") or {}
    if kind == "user" and not d.get("isMeta") and not d.get("isCompactSummary"):
        t = clean(words(d["message"]["content"]))
        if not t or machine.match(t) or (d.get("origin") or {}).get("kind", "human") != "human": continue
        say("You", d, t); count["you"] += 1
    elif kind == "attachment" and a.get("type") == "queued_command":
        t = clean(words(a.get("prompt", "")))
        if not t or machine.match(t) or (a.get("origin") or {}).get("kind", "human") != "human": continue
        say("You", d, t, ", while Claude was working"); count["you"] += 1
    elif kind == "assistant":
        for b in d["message"].get("content", []):
            if b.get("type") == "text" and b["text"].strip(): say("Claude", d, clean(b["text"])); count["Claude"] += 1
            elif b.get("type") == "tool_use":
                if last is None: say("Claude", d, "")
                count["did"] += 1
                p = b.get("input") or {}
                small = "command" if b["name"] == "Bash" and not p.get("description") else "picture" if b["name"] == "Read" and str(p.get("file_path")).endswith(".png") else None
                if small:   # code with nothing said of it in words, or a look at a picture: only counted
                    if last != "small": page.append(""); small_ones = {}
                    small_ones[small] = small_ones.get(small, 0) + 1; last = "small"
                    page[-1] = "- " + ", ".join(f"{n} {w}{'s' * (n > 1)}{' looked at' if w == 'picture' else ' run'}" for w, n in small_ones.items())
                else: page.append(did(b)); last = "did"

open(out, "w").write(f"""# {title}

{about}

What you and Claude said is here in full. Each thing Claude did is one line, without its result; commands and pictures looked at are only counted. Email addresses, keys and the machinery's own notes are left out. Times are UTC.

{count['you']} messages from you, {count['Claude']} from Claude, {count['did']} things done.

""" + "\n".join(page) + "\n")
print(count)
