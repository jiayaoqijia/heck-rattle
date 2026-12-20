# Copyright 2026 The heck-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Compares the lists in heck/specs/Tables.antt with the Unicode data of Python, Perl and Node.js.

It uses those of the three that are installed. If one has the lists' version of Unicode, then all characters are
compared. With an older one, it is only those that it knows as assigned. With a newer one, it is only those that are a
letter or digit here, and the script counts the others that are one there. A property may also change for an assigned
character from one version to the next, so a difference needs a look, not always a fix.
"""

import pathlib
import re
import shutil
import subprocess
import sys
import unicodedata

LISTS = (pathlib.Path(__file__).parent.parent / "heck" / "specs" / "Tables.antt").read_text(encoding="utf-8")
VERSION = "17.0"
CHARACTERS = [c for c in range(0x110000) if not 0xD800 <= c < 0xE000]
PERL = r"""
use strict; use warnings; no warnings 'utf8'; use Unicode::UCD;
print Unicode::UCD::UnicodeVersion(), "\n";
for my $c (0 .. 0x10FFFF) {
    next if $c >= 0xD800 && $c < 0xE000;
    my $s = chr $c; utf8::upgrade($s);
    print join(" ", $c, ($s =~ /\p{Unassigned}/ ? 0 : 1), ($s =~ /[\p{Alphabetic}\p{N}]/ ? 1 : 0),
        ($s =~ /\p{Lowercase}/ ? 1 : 0), ($s =~ /\p{Uppercase}/ ? 1 : 0),
        join("+", map { ord } split //, lc $s), join("+", map { ord } split //, uc $s)), "\n";
}
"""
NODE = r"""
const lines = [process.versions.unicode];
const codes = (s) => Array.from(s, (it) => it.codePointAt(0)).join("+");
for (let c = 0; c < 0x110000; c++) {
    if (c >= 0xd800 && c < 0xe000) continue;
    const s = String.fromCodePoint(c);
    const has = [!/\p{Unassigned}/u.test(s), /[\p{Alphabetic}\p{N}]/u.test(s), /\p{Lowercase}/u.test(s),
        /\p{Uppercase}/u.test(s)];
    lines.push([c, ...has.map(Number), codes(s.toLowerCase()), codes(s.toUpperCase())].join(" "));
}
console.log(lines.join("\n"));
"""
NAMES = ("letter or digit", "lowercase", "uppercase", "its lowercase", "its uppercase")


def rows(name):
    """Each line of a list as its numbers."""
    block = re.search(rf"^{name} = \[(.*?)^\s*\]$", LISTS, re.S | re.M)[1]
    return [[int(it, 16) for it in re.findall(r"0x([0-9A-F_]+)|\b(\d+)\b", row) for it in it if it]
            for row in re.findall(r"\((.*?)\)(?:,|\s)", block, re.S)]


def in_ranges(name):
    return {c for first, last in rows(name) for c in range(first, last + 1)}


def mapping(runs, long):
    found = {c: [target + c - first]
             for first, last, step, target in rows(runs) for c in range(first, last + 1, step)}
    for key, *targets in rows(long):
        found.setdefault(key, targets)
    return found


def compare(who, version, answers):
    """`answers` has the code point, whether it is assigned, and the five of NAMES. None is an answer not given."""
    theirs_is, ours_is = ([int(it) for it in text.split(".")[:2]] for text in (version, VERSION))
    compared = differ = more = 0
    for c, assigned, *theirs in answers:
        if theirs_is < ours_is and not assigned:
            continue
        if theirs_is > ours_is and c not in LETTERS:
            more += bool(theirs[0])
            continue
        compared += 1
        ours = (c in LETTERS, c in LOWER, c in UPPER, TO_LOWER.get(c, [c]), TO_UPPER.get(c, [c]))
        for name, one, other in zip(NAMES, ours, theirs):
            if other is not None and one != other:
                differ += 1
                print(f"  U+{c:04X} {unicodedata.name(chr(c), '')}: {name} is {one} here, and {other} in {who}")
    also = f", and {more} more letters and digits" if more else ""
    print(f"{who}, Unicode {version}: {compared} characters, {differ} differences{also}")


LETTERS, LOWER, UPPER = (in_ranges(f"{it}_ranges") for it in ("alphanumeric", "lowercase", "uppercase"))
TO_LOWER, TO_UPPER = (mapping(f"to_{it}_runs", f"to_{it}_long") for it in ("lowercase", "uppercase"))

# Python has no test for the property Alphabetic.
compare("Python " + sys.version.split()[0], unicodedata.unidata_version,
        [(c, unicodedata.category(chr(c)) != "Cn", None, chr(c).islower(), chr(c).isupper(),
          [ord(it) for it in chr(c).lower()], [ord(it) for it in chr(c).upper()]) for c in CHARACTERS])
for who, command in (("Perl", ["perl", "-e", PERL]), ("Node.js", ["node", "-e", NODE])):
    if not shutil.which(command[0]):
        print(f"{who} isn't installed")
        continue
    lines = subprocess.run(command, capture_output=True, text=True, check=True).stdout.splitlines()
    compare(who, lines[0], [
        (int(c), *(it == "1" for it in flags), [int(it) for it in low.split("+")], [int(it) for it in up.split("+")])
        for c, *flags, low, up in map(str.split, lines[1:])
    ])
