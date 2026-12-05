#!/usr/bin/env python3
"""Index of vanilla members Horizon's own code says it ports: `docs/mod-api/mixin-candidates.tsv`.

Horizon's doc comments name the vanilla method a function ports (`` /// `DropperBlock.dispenseFrom`: ``).
This collects every such `Class.member` / `Class#member` in a `///` or `//!` comment under crates/, keeps
the pairs whose class and member exist in the prepared 26.3 jars (`python tools/lab.py prepare`), and
writes one row per pair with the Horizon items that name it. Mod porters use a row as a candidate route
for a Mixin target that docs/mod-api/mixin-targets.tsv does not have yet: confirm it with REA
(tools/rea_vanilla.py) before relying on it. Run: `python tools/mixin_doc_index.py [--self-test]`.
"""
import re
import struct
import subprocess
import sys
import zipfile
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JARS = ROOT / ".local" / "minecraft" / "26.3" / "jars"
OUT = ROOT / "docs" / "mod-api" / "mixin-candidates.tsv"
MAX_PLACES = 4
TEST_FILE = re.compile(r"(^|/)tests?/|_tests?\.rs$|(^|/)tests?_[^/]*\.rs$")
MENTION = re.compile(r"`([A-Z][A-Za-z0-9]*(?:\$[A-Za-z0-9]+)*)[.#]([a-z][A-Za-z0-9_]*)(?:\([^`]*\))?`")
ITEM = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|const\s+|unsafe\s+|extern\s+\"C\"\s+)*"
                  r"(fn|struct|enum|trait|type|const|static|mod|impl)\b\s*(?:<[^>]*>\s*)?([A-Za-z_][A-Za-z0-9_]*)?")


def class_members(data):
    """(class internal name, {method and field names}) of one class file."""
    pos = 10
    count = struct.unpack_from(">H", data, 8)[0]
    utf8, classes = {}, {}
    i = 1
    while i < count:
        tag = data[pos]
        if tag == 1:
            n = struct.unpack_from(">H", data, pos + 1)[0]
            utf8[i] = data[pos + 3:pos + 3 + n].decode("utf-8", "replace")
            pos += 3 + n
        elif tag == 7:
            classes[i] = struct.unpack_from(">H", data, pos + 1)[0]
            pos += 3
        elif tag in (8, 16, 19, 20):
            pos += 3
        elif tag == 15:
            pos += 4
        elif tag in (3, 4, 9, 10, 11, 12, 17, 18):
            pos += 5
        elif tag in (5, 6):
            pos += 9
            i += 1
        else:
            raise ValueError(f"constant pool tag {tag}")
        i += 1
    this = utf8[classes[struct.unpack_from(">H", data, pos + 2)[0]]]
    pos += 6
    pos += 2 + 2 * struct.unpack_from(">H", data, pos)[0]
    members = set()
    for _ in range(2):  # fields, then methods
        n = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        for _ in range(n):
            members.add(utf8[struct.unpack_from(">H", data, pos + 2)[0]])
            attrs = struct.unpack_from(">H", data, pos + 6)[0]
            pos += 8
            for _ in range(attrs):
                pos += 6 + struct.unpack_from(">I", data, pos + 2)[0]
    return this, members


def vanilla(jars):
    """Simple class name (inner classes as `Outer$Inner` and `Inner`) to {internal name: members}."""
    by_simple = defaultdict(dict)
    for jar in jars:
        with zipfile.ZipFile(jar) as z:
            for name in z.namelist():
                if not name.endswith(".class") or not name.startswith(("net/minecraft/", "com/mojang/")):
                    continue
                cls, members = class_members(z.read(name))
                tail = cls.rsplit("/", 1)[-1]
                for key in {tail, tail.rsplit("$", 1)[-1]}:
                    by_simple[key].setdefault(cls, set()).update(members)
    return by_simple


def mentions(files):
    """(Class, member) to the Horizon items whose doc comment names it, as `path:line item`."""
    found = defaultdict(set)
    for path, text in files:
        if TEST_FILE.search(path):
            continue  # tests cite the vanilla behaviour they check; the route is the code they test
        lines = text.splitlines()
        pending = []
        for n, line in enumerate(lines, 1):
            stripped = line.lstrip()
            if stripped.startswith(("///", "//!")):
                for m in MENTION.finditer(stripped):
                    pending.append((m.group(1), m.group(2), n, stripped.startswith("//!")))
                continue
            if not pending:
                continue
            if stripped.startswith(("#[", "//")) or not stripped:
                continue
            item = ITEM.match(line)
            label = f"{item.group(1)} {item.group(2) or ''}".strip() if item else "item"
            for cls, member, at, module in pending:
                found[(cls, member)].add(f"{path}:{at} {'module' if module else label}")
            pending = []
        for cls, member, at, _ in pending:
            found[(cls, member)].add(f"{path}:{at} module")
    return found


def rows(found, by_simple):
    out = []
    for (cls, member), places in sorted(found.items()):
        owners = sorted(full for full, members in by_simple.get(cls, {}).items() if member in members)
        if owners:
            out.append((owners, member, sorted(places)))
    return out


def write(table):
    lines = ["# Generated by tools/mixin_doc_index.py from Horizon's doc comments; do not edit. Candidate routes:",
             "# confirm with tools/rea_vanilla.py before use. Names are 26.3 (Mojang). class: every vanilla class",
             "# with that simple name and member; horizon: the Horizon items whose doc comment names it.",
             "class\tmember\thorizon"]
    for owners, member, places in table:
        shown = places[:MAX_PLACES] + ([f"(+{len(places) - MAX_PLACES} more)"] if len(places) > MAX_PLACES else [])
        lines.append(f"{','.join(owners)}\t{member}\t{'; '.join(shown)}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


def self_test():
    src = ("/// Ports `DropperBlock.dispenseFrom`: one item at a time.\n#[inline]\npub fn dropper() {}\n"
           "/// See `Cargo.toml` and `Thing#nothing`.\nstruct Other;\n//! `Level#tick` module doc\n")
    found = mentions([("crates/a/src/x.rs", src), ("crates/a/src/x_tests.rs", src), ("crates/a/tests/it.rs", src)])
    assert found[("DropperBlock", "dispenseFrom")] == {"crates/a/src/x.rs:1 fn dropper"}, found
    assert ("Cargo", "toml") in found
    vanilla_classes = {"DropperBlock": {"net/minecraft/world/level/block/DropperBlock": {"dispenseFrom"}},
                       "Level": {"net/minecraft/world/level/Level": {"tick"}}}
    table = rows(found, vanilla_classes)
    assert [(o[0], m) for o, m, _ in table] == [("net/minecraft/world/level/block/DropperBlock", "dispenseFrom"),
                                                ("net/minecraft/world/level/Level", "tick")], table
    assert table[1][2] == ["crates/a/src/x.rs:6 module"], table
    print("self-test ok")


def main():
    if "--self-test" in sys.argv:
        return self_test()
    jars = [JARS / "client.jar", JARS / "server-game.jar"]
    missing = [j for j in jars if not j.is_file()]
    if missing:
        sys.exit(f"missing {missing[0]}: run `python tools/lab.py prepare` first")
    listed = subprocess.run(["git", "ls-files", "crates/*.rs"], cwd=ROOT, capture_output=True, text=True,
                            check=True).stdout.split()
    files = ((p, (ROOT / p).read_text(encoding="utf-8", errors="replace")) for p in listed)
    found = mentions(files)
    table = rows(found, vanilla(jars))
    write(table)
    print(f"{len(found)} pairs named in doc comments, {len(table)} exist in 26.3 -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
