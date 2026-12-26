"""Checked ICU C forwarding patterns for the locked Globalization module.

The generated clauses describe a deliberately narrow, explicit-length domain.
They cannot read through a raw pointer or discharge its ownership obligations.
"""

import re


_PUBLIC = re.compile(r"unsafe fn (\w+)(?:<[^>]+>)?\(([^()]*)\)")
_FORWARD = re.compile(
    r'windows_core::link!\("icu(?:in|uc)?\.dll" "C" fn (\w+)\(([^()]*)\)'
    r'[^;]*\); unsafe \{ \1\((.*)\) \}'
)
_LENGTH = re.compile(r"\w*(?:length[12]?|len)")
_CAPACITY = re.compile(r"\w*capacity|resultlength|maxresultsize|destsize|cap|size")


def _params(text):
    return [tuple(x.strip() for x in p.split(":", 1)) for p in text.split(",")]


def _extent(pointer, count, status):
    """Count UTF-16 code units. Keep the error cell outside this span."""
    p = "arg_result" if pointer == "result" else pointer
    start, err = f"{p}.addr_logic()@", f"{status}.addr_logic()@"
    end = f"{start} + 2 * {count}@"
    return [
        f"0 <= {count}@",
        f"{count}@ > 0 ==> !{p}.is_null_logic() && {start} % 2 == 0",
        f"{end} <= usize::MAX@ + 1",
        f"{count}@ > 0 ==> ({end} <= {err} || {err} + 4 <= {start})",
    ]


def clauses(signature, body):
    """Return plain (requires, ensures) only for direct ICU status calls."""
    public = _PUBLIC.match(signature)
    native = _FORWARD.fullmatch(" ".join(body.split()))
    if not public or not native or public[1] != native[1]:
        return [], []
    params = _params(public[2])
    abi = _params(native[2].removesuffix(", ..."))
    args = [s.strip() for s in native[3].split(",")]
    if len(params) != len(abi) or len(args) != len(abi) or any(len(p) != 2 for p in params):
        return [], []

    def direct(i):
        name = params[i][0]
        return params[i] == abi[i] and args[i] in (name, f"{name} as _")

    slots = [i for i, (_, ty) in enumerate(params) if ty == "*mut UErrorCode"]
    if len(slots) != 1 or not direct(slots[0]):
        return [], []
    status = params[slots[0]][0]
    requires = [
        f"!{status}.is_null_logic()",
        f"{status}.addr_logic()@ % 4 == 0",
        f"{status}.addr_logic()@ + 4 <= usize::MAX@ + 1",
    ]
    spans = set()
    for i, (pointer, ty) in enumerate(params[:-1]):
        count, number = params[i + 1]
        if number != "i32" or not direct(i) or not direct(i + 1):
            continue
        if ((ty == "*const u16" and _LENGTH.fullmatch(count))
                or (ty == "*mut u16" and _CAPACITY.fullmatch(count))
                or (public[1] == "udat_setSymbols" and (ty, count) == ("*mut u16", "valuelength"))):
            spans.add((pointer, count))
            requires.extend(_extent(pointer, count, status))
        elif (public[1] in ("unorm2_append", "unorm2_normalizeSecondAndAppend")
              and (pointer, ty, count) == ("first", "*mut u16", "firstlength")
              and params[i + 2:i + 3] == [("firstcapacity", "i32")] and direct(i + 2)):
            requires += ["0 <= firstlength@", "firstlength@ <= firstcapacity@"]
            spans.add((pointer, "firstcapacity"))
            requires.extend(_extent(pointer, "firstcapacity", status))

    # icu.h explicitly requires different buffers for these normalizers.
    if public[1] == "unorm2_normalize" and {("src", "length"), ("dest", "capacity")} <= spans:
        requires.append("src.addr_logic()@ + 2 * length@ <= dest.addr_logic()@ || "
                        "dest.addr_logic()@ + 2 * capacity@ <= src.addr_logic()@")
    if (public[1] in ("unorm2_append", "unorm2_normalizeSecondAndAppend")
            and {("first", "firstcapacity"), ("second", "secondlength")} <= spans):
        requires.append("first.addr_logic()@ + 2 * firstcapacity@ <= second.addr_logic()@ || "
                        "second.addr_logic()@ + 2 * secondlength@ <= first.addr_logic()@")
    return requires, []
