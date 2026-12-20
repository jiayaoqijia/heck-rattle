# Copyright 2026 The heck-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Writes heck/specs/Tables.antt and heck/src/tables.rt from tests/vectors/characters.txt, which tests/oracle writes.

    python3 tools/tables.py tests/vectors/characters.txt           writes both files
    python3 tools/tables.py tests/vectors/characters.txt --check   says whether they would change
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).parent.parent
UNICODE = "17.0.0"
WIDTH = 120
CHUNK = 512  # characters to a chunk of a trie, so 64 bytes


def read(path):
    kinds, lower, upper = {}, {}, {}
    for line in pathlib.Path(path).read_text(encoding="ascii").splitlines():
        code, kind, low, up = line.split()
        c = int(code, 16)
        kinds[c] = kind
        lower[c] = [int(it, 16) for it in low.split("+")]
        upper[c] = [int(it, 16) for it in up.split("+")]
    return kinds, lower, upper


def ranges(kinds, wanted):
    out = []
    for c in sorted(kinds):
        if kinds[c] in wanted:
            if out and out[-1][1] == c - 1:
                out[-1] = (out[-1][0], c)
            else:
                out.append((c, c))
    return out


def runs(mapping):
    """(first, last, step, target) for the characters that become one other, in order."""
    changed = [(c, to[0]) for c, to in sorted(mapping.items()) if len(to) == 1 and to != [c]]
    out, i = [], 0
    while i < len(changed):
        (first, target), j, step = changed[i], i, 1
        if i + 1 < len(changed):
            gap = changed[i + 1][0] - first
            if gap in (1, 2) and changed[i + 1][1] - target == gap:
                step = gap
                while j + 1 < len(changed) and all(changed[j + 1][k] - changed[j][k] == step for k in (0, 1)):
                    j += 1
        last = changed[j][0]
        assert last - first < 2**8
        out.append((first, last, step, target))
        i = j + 1
    return out


def long(mapping):
    return [(c, to) for c, to in sorted(mapping.items()) if len(to) > 1]


def filled(items, indent=4):
    lines, line = [], " " * (indent - 1)
    for i, item in enumerate(items):
        item = " " + item + ("," if i + 1 < len(items) else "")
        if len(line + item) > WIDTH:
            lines.append(line)
            line = " " * (indent - 1)
        line += item
    return "\n".join(lines + [line])


# ---- The tables of the code


def chunks(of):
    """The bits of each chunk from the first one, without ASCII, as 64 bytes."""
    members = {c for first, last in of for c in range(first, last + 1) if c >= 128}
    for start in range(0, of[-1][1] + 1, CHUNK):
        yield bytes(sum((start + 8 * i + k in members) << k for k in range(8)) for i in range(CHUNK // 8))


def trie(of):
    """For each chunk, where it starts in the leaves, in halves of a chunk. Chunks may share a half."""
    leaves, places, out = bytes(64), {bytes(64): 0}, []
    for chunk in chunks(of):
        if chunk not in places:
            at = leaves.find(chunk)
            while at >= 0 and at % 32:
                at = leaves.find(chunk, at + 1)
            if at < 0:
                if leaves[-32:] == chunk[:32]:
                    at = len(leaves) - 32
                    leaves += chunk[32:]
                else:
                    at = len(leaves)
                    leaves += chunk
            places[chunk] = at // 32
        out.append(places[chunk])
    assert max(out) < 256
    return out, leaves


def spec(kinds, lower, upper):
    def pairs(it):
        return filled([f"(0x{a:X}, 0x{b:X})" for a, b in it])

    def four(it):
        return filled([f"(0x{a:X}, 0x{b:X}, {step}, 0x{to:X})" for a, b, step, to in it])

    def lists(it):
        return filled([f"(0x{c:X}, [ {', '.join(f'0x{t:X}' for t in to)} ])" for c, to in it])

    r = "List (ℕ × ℕ)"
    m = "List (ℕ × ℕ × ℕ × ℕ)"
    many = "List (ℕ × List ℕ)"
    lists_of = [
        ("The letters and digits: those with the property Alphabetic, or with a general category Nd, Nl or No.",
         "alphanumeric_ranges", r, pairs(ranges(kinds, "LUN"))),
        ("Those with the property Lowercase.", "lowercase_ranges", r, pairs(ranges(kinds, "L"))),
        ("Those with the property Uppercase.", "uppercase_ranges", r, pairs(ranges(kinds, "U"))),
        ("What becomes one other character in lowercase: the first, the last, the step, and what the first becomes.",
         "to_lowercase_runs", m, four(runs(lower))),
        ("What becomes several.", "to_lowercase_long", many, lists(long(lower))),
        ("The same in uppercase.", "to_uppercase_runs", m, four(runs(upper))),
        ("What becomes several.", "to_uppercase_long", many, lists(long(upper))),
    ]
    out = [f"""-- Copyright 2026 The heck-rattle Authors
-- SPDX-License-Identifier: GPL-3.0-only AND Unicode-3.0

-- Data of Unicode {UNICODE}, as Rust 1.97's `char` has it. `tools/tables.py` wrote this file.
--
-- The proofs say that the code does what these lists say. Nothing proves the lists themselves. README.md tells what
-- they were compared with.

from Prim.Native.Nat use ℕ
from std.List use List, [], ◌∷◌
"""]
    for note, name, kind, body in lists_of:
        out.append(f"-- {note}\nunfoldable pub {name} : {kind}\n{name} = [\n{body}\n]\n")
    return "\n".join(out)


def code(kinds, lower, upper):
    tries, leaves = [], b""
    for name, wanted in (("ALPHANUMERIC", "LUN"), ("LOWERCASE", "L"), ("UPPERCASE", "U")):
        places, own = trie(ranges(kinds, wanted))
        tries.append((name, places, len(leaves) // 32))
        leaves += own
    out = [f"""// Copyright 2026 The heck-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only AND Unicode-3.0

//! Data of Unicode {UNICODE}, packed. `tools/tables.py` wrote this file.

use crate::unicode::Kind::{{self, Lower, Separator, Uncased, Upper}};
"""]
    names = {"S": "Separator", "L": "Lower", "U": "Upper", "N": "Uncased"}
    out.append("/// The kinds of ASCII.\npub(crate) static ASCII: [Kind; 128] = [\n"
               + filled([names[kinds[c]] for c in range(128)]) + ",\n];\n")
    for name, places, start in tries:
        out.append("/// Where the chunks of this property start in `LEAF`. Its trie counts half chunks from there.\n"
                   f"pub(crate) const {name}_LEAF: usize = {start * 32};\n\n"
                   f"/// Each number is for 512 characters.\npub(crate) static {name}: [u8; {len(places)}] = [\n"
                   + filled([str(p) for p in places]) + ",\n];\n")
    out.append("/// Each bit stands for a character. A chunk has 64 bytes, and starts at any multiple of 32.\n"
               "/// ASCII is left out.\n"
               f"pub(crate) static LEAF: [u8; {len(leaves)}] = [\n"
               + filled([f"0x{b:02X}" for b in leaves]) + ",\n];\n")
    for name, mapping in (("TO_LOWERCASE", lower), ("TO_UPPERCASE", upper)):
        own = runs(mapping)
        out.append("/// Each run is its first character, then a bit that is set if it has only every other one, and\n"
                   "/// then 8 bits for how far its last one is from the first.\n"
                   f"pub(crate) static {name}_RUNS: [u32; {len(own)}] = [\n"
                   + filled([f"0x{a << 9 | (step - 1) << 8 | b - a:X}" for a, b, step, _ in own]) + ",\n];\n\n"
                   "/// What the first of each run becomes.\n"
                   f"pub(crate) static {name}_TARGETS: [u32; {len(own)}] = [\n"
                   + filled([f"0x{to:X}" for _, _, _, to in own]) + ",\n];\n")
    own = long(upper)
    codes = [["'\\0'" if t == 0 else f"'\\u{{{t:X}}}'" for t in (to + [0])[:3]] for _, to in own]
    out.append("/// The characters that become several in uppercase.\n"
               f"pub(crate) static LONG_UPPERCASE: [u32; {len(own)}] = [\n"
               + filled([f"0x{c:X}" for c, _ in own]) + ",\n];\n\n"
               "/// What each becomes. A 0 stands for nothing.\n"
               f"pub(crate) static LONG_UPPERCASE_TARGETS: [[char; 3]; {len(own)}] = [\n"
               + filled(["[" + ", ".join(it) + "]" for it in codes]) + ",\n];\n")
    return "\n".join(out)


def main():
    if len(sys.argv) not in (2, 3) or sys.argv[2:] not in ([], ["--check"]):
        sys.exit(__doc__)
    data = read(sys.argv[1])
    changed = False
    for path, text in ((ROOT / "heck/specs/Tables.antt", spec(*data)), (ROOT / "heck/src/tables.rt", code(*data))):
        if len(sys.argv) == 2:
            path.write_text(text, encoding="utf-8")
        elif path.read_text(encoding="utf-8") != text:
            changed = True
            print(f"{path.relative_to(ROOT)} differs")
    if len(sys.argv) == 3:
        print("the files differ" if changed else "both files are as this script writes them")
    sys.exit(changed)


main()
