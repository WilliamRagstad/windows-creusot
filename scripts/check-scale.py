"""Generate and inspect an isolated downstream test of Creusot's spec metadata."""

import json
from pathlib import Path
import re
import sys

DOMAINS = 25
PER_DOMAIN = 40


def write(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def generate(root: Path):
    write(root / "Cargo.toml", """[workspace]
resolver = "3"
members = ["bindings", "bridge", "client"]

[workspace.dependencies]
creusot-std = "=0.16.0"
scale-bindings = {path = "bindings"}
""")
    for package, extra in [
        ("bindings", ""),
        ("bridge", """[features]
stress = []
[dependencies]
creusot-std.workspace = true
scale-bindings.workspace = true
"""),
        ("client", """[dependencies]
creusot-std.workspace = true
scale-bindings.workspace = true
scale-bridge = {path = "../bridge", features = ["stress"]}
"""),
    ]:
        write(root / package / "Cargo.toml", f"""[package]
name = "scale-{package}"
version = "0.0.0"
edition = "2024"
publish = false
{extra}""")

    # Import the real private macros without copying their implementations.
    source = Path(__file__).resolve().parents[1] / "specs/src/lib.rs"
    bridge = [f"""#![allow(unexpected_cfgs)]
#[macro_use]
#[path = {json.dumps(str(source))}]
mod helpers;
catalog! {{"""]
    bindings = ["pub mod system {"]
    client = ["""#![deny(creusot::contractless_external_function)]
use creusot_std::prelude::*;
use scale_bridge as _;"""]
    for domain in range(DOMAINS):
        module = f"domain_{domain:02d}"
        bridge.append(
            f'    {module}("stress") {{ use creusot_std::prelude::*; }} => ["{module}.rs"],'
        )
        bindings.append(f"pub mod {module} {{")
        contracts = [f"win32_spec! {{\n    mod scale_bindings.system.{module} {{"]
        for short_id in range(PER_DOMAIN):
            uid = 10000 + PER_DOMAIN * domain + short_id
            name = f"op_{short_id:02d}"
            bindings.append(f"pub unsafe fn {name}(x: i32) -> i32 {{ x }}")
            contracts.append(f"""        #[requires(x@ == {uid})]
        #[ensures(result@ == {uid})]
        unsafe fn {name}(x: i32) -> i32;""")
            client.append(f"""#[ensures(result@ >= 0)]
pub fn case_{uid}() -> i32 {{
    unsafe {{ scale_bindings::system::{module}::{name}({uid}) }}
}}""")
        bindings.append("}")
        contracts.append("    }\n}")
        write(root / "bridge/src" / f"{module}.rs", "\n".join(contracts))
    bindings.append("}")
    bridge.append("}")
    for crate, lines in [("bindings", bindings), ("bridge", bridge), ("client", client)]:
        write(root / crate / "src/lib.rs", "\n".join(lines))


def inspect(root: Path):
    calls = list(root.rglob("case_*.coma"))
    expected = DOMAINS * PER_DOMAIN
    if len(calls) != expected:
        raise SystemExit(f"expected {expected} caller translations, got {len(calls)}")
    seen = set()
    for path in calls:
        uid = int(path.stem.removeprefix("case_"))
        name = f"op_{(uid - 10000) % PER_DOMAIN:02d}"
        body = path.read_text(encoding="utf-8")
        for clause in ("requires", "ensures"):
            if not re.search(rf"@expl:{name} {clause}\][^}}]*?\b{uid}\b", body):
                raise SystemExit(f"{path.name} missing {name} {clause} for {uid}")
        seen.add(uid)
    if seen != set(range(10000, 10000 + expected)):
        raise SystemExit("duplicate or missing synthetic caller identities")
    print(f"Checked {expected} distinct synthetic bindings across {DOMAINS} namespaces")
    print(f"Matched {expected} preconditions and {expected} postconditions in downstream Coma")


if __name__ == "__main__":
    {"generate": generate, "inspect": inspect}[sys.argv[1]](Path(sys.argv[2]))
