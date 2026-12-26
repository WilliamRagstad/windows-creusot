#!/usr/bin/env python3
"""Audit the hand-written WinRT methods, import their contracts and sample Windows."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tempfile
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
SPECS = ROOT / "specs/src/windows"
TARGET = "x86_64-pc-windows-gnu"
TOOLCHAIN = "+nightly-2026-10-26"
# The exact-result interpreter only accepts this reviewed, side-effect-free set.
# Each value class must match the complete selected set of methods in windows-rs.
VALUES = {
    "UI/colors.rs": {"Colors": None},
    "UI/Text/font_weights.rs": {"FontWeights": None},
    "Globalization/currency.rs": {"CurrencyIdentifiers": None},
    "Devices/Bluetooth/appearance.rs": {
        "BluetoothLEAppearanceCategories": None, "BluetoothLEAppearanceSubcategories": None,
        "BluetoothUuidHelper": {"FromShortId"},
    },
    "Devices/Bluetooth/Advertisement/data_types.rs": {"BluetoothLEAdvertisementDataTypes": None},
    "Devices/Bluetooth/GenericAttributeProfile/gatt.rs": {
        "GattProtocolError": None, "GattPresentationFormatTypes": None,
        "GattDescriptorUuids": None, "GattCharacteristicUuids": None, "GattServiceUuids": None,
        "GattPresentationFormat": {"BluetoothSigAssignedNumbers"},
        "GattDeviceService": {"ConvertShortIdToUuid"}, "GattDescriptor": {"ConvertShortIdToUuid"},
        "GattCharacteristic": {"ConvertShortIdToUuid"},
    },
}

# UI Automation's NoException getters return bool directly. The last two
# fields describe independent downstream examples under concrete witnesses.
AUTOMATION = {
    "AutomationConnection": ("UI/UIAutomation/host.rs", "IsRemoteSystem",
                             "connection_host", "remote", "Host::Container", "true"),
    "AutomationElement": ("UI/UIAutomation/host.rs", "IsRemoteSystem",
                          "element_host", "remote", "Host::LocalNative", "false"),
    "ICoreAutomationConnectionBoundObjectProvider": (
        "UI/UIAutomation/Core/threading.rs", "IsComThreadingRequired",
        "policy", "requires_com", "Threading::IntroducingApartment", "true"),
}


class Method(NamedTuple):
    path: str
    namespace: str
    owner: str
    name: str
    params: str
    result: str
    clause: str
    domain: str = ""

    @property
    def target(self):
        return f"{self.namespace}::{self.owner}::{self.name}"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read_methods(source=SPECS):
    """Reject missing or unsupported declarations instead of dropping a clause."""
    seen, methods = set(), []
    for path in sorted(source.rglob("*.rs")):
        relative = path.relative_to(source)
        if relative.parts[0] in {"Win32", "Wdk"}:
            continue
        ns = "::".join(("windows", *relative.parent.parts))
        text = path.read_text(encoding="utf-8").split("extern_spec! {", 1)[1]
        total = 0
        for owner, body in re.findall(r"^    impl (\w+) \{\n(.*?)^    \}", text, re.S | re.M):
            if owner in AUTOMATION:
                signature = re.compile(
                    r"\s*#\[requires\(([^\n\]]+)\)\]\s*#\[ensures\(([^\n\]]+)\)\]"
                    r"\s*fn (\w+)\(([^()]*)\) -> (bool);")
            else:
                signature = re.compile(
                    r"\s*#\[ensures\((.*?)\)\]\s*fn (\w+)\(([^()]*)\) -> WinResult<(\w+|\(\))>;", re.S)
            require(not signature.sub("", body).strip(), f"{path}: unsupported declaration")
            for *domain, clause, name, args, result in signature.findall(body):
                require("#[" not in clause, f"{owner}::{name}: extra specification")
                method = Method(relative.as_posix(), ns, owner, name, args, result, clause, *domain)
                require(method.target not in seen, f"duplicate method {method.target}")
                seen.add(method.target)
                methods.append(method)
                total += 1
        require(total and total == len(re.findall(r"^ *fn \w+\(", text, re.M)),
                f"{path}: unrecognized method")
    return methods


def validate_helpers(bluetooth, specs=SPECS):
    """The native projection must still implement the current logical helpers."""
    def body(path, name):
        pattern = rf"pub fn {name}\([^)]*\) -> bool \{{\s*pearlite! \{{([^}}]*)\}}\s*\}}"
        found = re.findall(pattern, path.read_text(encoding="utf-8"))
        require(len(found) == 1, f"unrecognized {name} helper")
        return re.sub(r"\s+", "", found[0])

    words = re.findall(r"BTH_LE_ATT_BLUETOOTH_BASE_GUID: [^\n]*from_u128\(0x([a-f0-9_]+)\);", bluetooth)
    require(len(words) == 1, "Bluetooth base GUID missing from SDK")
    base = int(words[0].replace("_", ""), 16)
    require(base == 0x00000000_0000_1000_8000_00805F9B34FB, "Bluetooth base GUID changed")
    terms = ["value.data1@==short", "value.data2@==0", "value.data3@==0x1000"]
    for i, byte in enumerate(base.to_bytes(16, "big")[8:]):
        terms.append(f"value.data4@[{i}]@==" + (hex(byte) if byte else "0"))
    require(body(specs / "Devices/Bluetooth/appearance.rs", "bluetooth_uuid") == "&&".join(terms),
            "Bluetooth UUID checker drift")
    terms = ["units(value).len()==3"] + [f"units(value)[{i}]@=={c}" for i, c in enumerate("abc")]
    require(body(specs / "Globalization/currency.rs", "currency_code") == "&&".join(terms),
            "currency checker drift")
    require(body(specs.parent / "models/winrt_error.rs", "failed") == "code(error).0@<0",
            "HRESULT checker drift")


def check_automation(root, methods, model=ROOT / "specs/src/models/uiautomation.rs"):
    selected = [m for m in methods if m.domain]
    require(len(selected) == len(AUTOMATION) and {m.owner for m in selected} == AUTOMATION.keys(),
            "UI Automation getters changed")
    for m in selected:
        path, method, observation, predicate, _, _ = AUTOMATION[m.owner]
        require((m.path, m.name, m.params, m.result) == (path, method, "&self", "bool"), m.target)
        require(m.domain == f"{observation}(*self) != None", m.target)
        require(m.clause == f"{predicate}({observation}(*self)) == Some(result)", m.target)
        source = (root / Path(path).parent / "mod.rs").read_text(encoding="utf-8")
        body, = re.findall(rf"^impl {m.owner} \{{\n(.*?)^\}}", source, re.M | re.S)
        expected = (f"pub fn {method}(&self) -> bool {{ unsafe {{ "
                    "let mut result__ = core::mem::zeroed(); "
                    f"let hresult__ = (windows_core::Interface::vtable(self).{method})"
                    "(windows_core::Interface::as_raw(self), &mut result__); "
                    "debug_assert!(hresult__.0 == 0); result__ } }")
        require(expected in " ".join(body.split()), f"{m.target}: NoException binding drift")
    source = model.read_text(encoding="utf-8")
    for name, kind, cases in [
        ("remote", "Host", {"LocalNative": False, "Container": True, "Network": True}),
        ("requires_com", "Threading", {"NoComRequirement": False, "IntroducingApartment": True}),
    ]:
        body, = re.findall(rf"^pub fn {name}\((\w+): Option<{kind}>\) -> Option<bool> \{{(.*?)^\}}",
                           source, re.M | re.S)
        arms = " ".join(f"Some({kind}::{k}) => Some({str(v).lower()})," for k, v in cases.items())
        expected = f"pearlite! {{ match {body[0]} {{ {arms} None => None, }} }}"
        require(" ".join(body[1].split()) == expected, f"UI Automation {name} interpretation drift")


def check_projection(methods):
    api = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, _ = api["packages"]()
    root = Path(package["manifest_path"]).parent / "src/Windows"
    check_automation(root, methods)
    for path, groups in VALUES.items():
        source = (root / Path(path).parent / "mod.rs").read_text(encoding="utf-8")
        selected = [m for m in methods if m.path == path]
        require({m.owner for m in selected} == groups.keys(), f"{path}: class drift")
        for owner, keep in groups.items():
            body, = re.findall(rf"^impl {owner} \{{\n(.*?)^\}}", source, re.M | re.S)
            available = {name: (args, ret.removeprefix("windows_core::"))
                         for name, args, ret in re.findall(
                             r"^    pub fn (\w+)\((.*?)\) -> windows_core::Result<([^>]+)>", body, re.M)}
            expected = keep if keep is not None else set(available)
            actual = {m.name: (m.params, m.result) for m in selected if m.owner == owner}
            require(actual == {name: available[name] for name in expected}, f"{owner}: binding drift")
    # Cross-check WinRT values against independent, pinned SDK constants.
    gdi = (root / "Win32/Graphics/GdiPlus/mod.rs").read_text(encoding="utf-8")
    colors = dict(re.findall(r"pub const (\w+): i32 = (-?\d+);",
                             re.search(r"^impl Color \{(.*?)^\}", gdi, re.M | re.S)[1]))
    bluetooth = (root / "Win32/Devices/Bluetooth/mod.rs").read_text(encoding="utf-8")
    validate_helpers(bluetooth)
    errors = {name.replace("_", "").lower(): val for name, val in
              re.findall(r"pub const BTH_LE_ERROR_(\w+): u32 = (\d+);", bluetooth)}
    for m in methods:
        if m.path not in VALUES:
            continue
        predicate = success(m)
        if m.owner == "Colors":
            # GDI+ encodes FF8FBC8B. Windows.UI documents FF8FBC8F.
            argb = 0xFF8FBC8F if m.name == "DarkSeaGreen" else int(colors[m.name]) & 0xFFFFFFFF
            fields = " && ".join(f"v.{c}@ == {n}" for c, n in zip("ARGB", argb.to_bytes(4, "big")))
            require(predicate == fields, m.target)
        if m.owner == "CurrencyIdentifiers":
            codes = ", ".join(str(ord(c)) for c in m.name)
            require(predicate == f"currency_code(v, {codes})", m.target)
        if m.owner == "GattProtocolError":
            key = m.name.removesuffix("Error").lower()
            expected = "v@ == " + errors[key]
            if m.name == "UnsupportedGroupType":
                require(errors[key] == "16", "review the ATT protocol constant")
                expected = "v@ == 15 || " + expected
            require(predicate == expected, m.target)
        # Reject unsupported expressions even in audit-only mode.
        render_native(m)


def success(m):
    match = re.fullmatch(r"match result \{ Ok\(v\) => (.*), Err\(e\) => failed\(e\) \}", m.clause)
    require(match, f"{m.target}: cannot interpret every branch")
    return match[1]


def render_native(m):
    """Compile the selected postcondition into a successful-observation assertion."""
    expr = success(m)
    require(m.params in {"", "shortid: u16", "shortid: u32"}, m.target)
    if m.result == "GUID":
        match = re.fullmatch(r"bluetooth_uuid\(v, (shortid@|0x[0-9A-F]{4})\)", expr)
        require(match and bool(m.params) == (match[1] == "shortid@"), m.target)
        short = "shortid as u32" if m.params else match[1]
        check = f"v == GUID::from_u128((({short} as u128) << 96) | 0x0000_1000_8000_0080_5f9b_34fb)"
    elif m.result == "HSTRING":
        match = re.fullmatch(r"currency_code\(v, (\d+, \d+, \d+)\)", expr)
        require(match, m.target)
        check = f"&*v == &[{match[1]}]"
    elif (m.owner, m.name, m.result) == ("GattProtocolError", "UnsupportedGroupType", "u8"):
        require(expr == "v@ == 15 || v@ == 16", m.target)
        check = expr.replace("@", "")
        if os.environ.get("WC_WINDOWS_BUILD") in {"20348", "26100"}:
            check = f"({check}) && v == 15"
    elif m.result in {"u8", "u16", "FontWeight", "Color"}:
        require(re.fullmatch(r"v(?:\.(?:[ARGB]|Weight))?@ == \d+(?: && v\.[ARGB]@ == \d+)*", expr),
                m.target)
        check = expr.replace("@", "")
    else:
        raise ValueError(f"{m.target}: unsupported result type")
    args = "shortid" if m.params else ""
    body = (f'let v = {m.target}({args}).expect("{m.target}");\n'
            f'assert!({check}, "{m.target} returned {{v:?}}");')
    if m.params:
        ty = m.params.split(": ")[1]
        return f"for shortid in [0{ty}, 1, 0x180d, 0x2a37, {ty}::MAX] {{\n{body}\n}}"
    return "{\n" + body + "\n}"


def rust_type(m, name):
    def replace(token):
        t = token[0]
        if t in {"HSTRING", "GUID"}:
            return f"windows::core::{t}"
        if t == "Option":
            return t
        return m.namespace + "::" + (m.owner if t == "Self" else t)
    return re.sub(r"\b[A-Z]\w*", replace, name)


def probe(m, index):
    params, args = [], []
    for arg in filter(None, m.params.split(", ")):
        if arg == "&self":
            arg = "receiver: &Self"
        name, ty = arg.split(": ")
        params.append(f"{name}: {rust_type(m, ty)}")
        args.append(name)
    if m.domain:
        _, _, observation, _, witness, value = AUTOMATION[m.owner]
        return (f"#[requires({observation}(*receiver) == Some({witness}))]\n"
                f"#[ensures(result == {value})]\n"
                f"pub fn probe_{index}({', '.join(params)}) -> bool "
                f"{{ {m.target}(receiver) }}")
    return (f"pub fn probe_{index}({', '.join(params)}) -> windows::core::Result<{rust_type(m, m.result)}> "
            f"{{ {m.target}({', '.join(args)}) }}")


# Exercise all bridge methods in the same downstream crate. Each invocation
# uses the actual defining item, so a missing contract trips the Creusot lint.
BRIDGES = """
use windows::core::{Error, HSTRING, HRESULT};
pub fn str_new() -> HSTRING { HSTRING::new() }
pub fn str_from(s: &[u16]) -> HSTRING { HSTRING::from_wide(s) }
pub fn str_deref(s: &HSTRING) -> &[u16] { core::ops::Deref::deref(s) }
pub fn str_default() -> HSTRING { HSTRING::default() }
pub fn str_clone(s: &HSTRING) -> HSTRING { s.clone() }
pub fn str_text(s: &str) -> HSTRING { HSTRING::from(s) }
pub fn str_owned(s: String) -> HSTRING { HSTRING::from(s) }
pub fn str_ref(s: &String) -> HSTRING { HSTRING::from(s) }
pub fn err_empty() -> Error { Error::empty() }
pub fn err_hresult(h: HRESULT) -> Error { Error::from_hresult(h) }
pub fn err_code(e: &Error) -> HRESULT { e.code() }
pub fn err_clone(e: &Error) -> Error { e.clone() }
pub fn err_from(h: HRESULT) -> Error { Error::from(h) }
pub fn hr_from(e: Error) -> HRESULT { HRESULT::from(e) }
"""


def creusot(work, methods):
    source = "#![deny(creusot::contractless_external_function)]\nuse windows_creusot as _;\n"
    source += "use creusot_std::prelude::*;\nuse windows_creusot::uiautomation::*;\n"
    source += BRIDGES + "\n".join(probe(m, i) for i, m in enumerate(methods))
    (work / "src/lib.rs").write_text(source, encoding="utf-8")
    env = os.environ.copy()
    sysroot = subprocess.check_output(["rustc", TOOLCHAIN, "--print", "sysroot"], text=True).strip()
    env["LD_LIBRARY_PATH"] = f"{sysroot}/lib:{env.get('LD_LIBRARY_PATH', '')}"
    if shutil.which("creusot-rustc"):
        env.setdefault("CREUSOT_RUSTC", shutil.which("creusot-rustc"))
    subprocess.run(["cargo", TOOLCHAIN, "creusot", "--only", "coma", "--output-dir", str(work / "out"),
                    "--", "--locked", "--target", TARGET], cwd=work, env=env, check=True)
    inspect = runpy.run_path(str(ROOT / "scripts/check-external.py"))["inspect_goal"]
    goals = {p.stem: p for p in (work / "out").rglob("*.coma")}
    for i, method in enumerate(methods):
        name = f"probe_{i}"
        api = {"id": method.target, "contract": "specs/src/windows/" + method.path,
               "requires": [method.domain] if method.domain else [], "ensures": [method.clause]}
        inspect(goals[name].read_text(encoding="utf-8"), name, api)
    for probe_name in re.findall(r"pub fn (\w+)\(", BRIDGES):
        body = goals[probe_name].read_text(encoding="utf-8")
        file = "winrt_string.rs" if probe_name.startswith("str_") else "winrt_error.rs"
        require(file in body and " ensures]" in body, probe_name)
    print(f"Imported {len(methods)} WinRT methods and 14 error/string bridge contracts")

PORTABLE = r"""
    assert_eq!(Error::empty().code().0, 0);
    for hr in [0, 1, -1, i32::MIN, i32::MAX, 0x535f4f4b] {
        let expected = if hr == 0x535f4f4b { 0 } else { hr };
        assert_eq!(Error::from_hresult(HRESULT(hr)).clone().code().0, expected);
        assert_eq!(HRESULT::from(Error::from(HRESULT(hr))).0, expected);
    }
    assert_eq!(HSTRING::new(), HSTRING::default());
    let samples: &[&[u16]] = &[&[], &[0], &[65, 0, 66], &[0xd800], &[0xd83c, 0xdf26]];
    for x in samples {
        let a = HSTRING::from_wide(x);
        assert_eq!(&*a.clone(), *x);
    }
    for input in ["", "A", "A\u{0}B", "Å", "漢字", "\u{1f980}"] {
        let expected = input.encode_utf16().collect::<Vec<_>>();
        assert_eq!(&*HSTRING::from(input), &*expected);
        assert_eq!(&*HSTRING::from(input.to_owned()), &*expected);
        assert_eq!(&*HSTRING::from(&input.to_owned()), &*expected);
    }
"""

# Keep setup, teardown and multistep observations outside the static interpreter.
# This binary is only generated for the explicit Windows checks.
NATIVE = r"""
use windows_creusot as _;
use windows::{
    Data::Json::{JsonArray, JsonObject, JsonValue, JsonValueType},
    Devices::Bluetooth::{BluetoothLEAppearance, GenericAttributeProfile::GattPresentationFormat},
    Foundation::{AsyncOperationCompletedHandler, AsyncStatus, IAsyncOperation},
    Networking::HostName,
    Storage::Streams::Buffer,
    Web::Http::HttpMethod,
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
    core::{Error, GUID, HRESULT, HSTRING, Result},
};

fn main() -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let result = exercise();
    unsafe { RoUninitialize() };
    result
}

// Deliberately local windows-future 0.101.0 providers. No disk, network
// or device operation is initiated. A bounded rendezvous controls completion.
fn exercise_async() -> Result<()> {
    use std::{sync::mpsc::channel, time::Duration};
    let op = IAsyncOperation::<u32>::ready(Ok(73));
    let alias = op.clone();
    assert_eq!(alias.Id()?, op.Id()?);
    assert_eq!(alias.Status()?, AsyncStatus::Completed);
    let (tx, rx) = channel();
    let handler = AsyncOperationCompletedHandler::<u32>::new(move |_, status| {
        let _ = tx.send(status);
        Ok(())
    });
    op.SetCompleted(&handler)?;
    assert_eq!(rx.try_recv().unwrap(), AsyncStatus::Completed);
    assert!(alias.SetCompleted(&handler).is_err());
    assert!(rx.try_recv().is_err());
    assert_eq!(op.GetResults()?, 73);
    assert!(alias.GetResults().is_err());
    alias.Close()?;

    let failure = HRESULT(0x80004005u32 as i32);
    let failed = IAsyncOperation::<u32>::ready(Err(Error::from_hresult(failure)));
    assert_eq!(failed.Status()?, AsyncStatus::Error);
    assert_eq!(failed.ErrorCode()?, failure);
    assert_eq!(failed.GetResults().unwrap_err().code(), failure);
    failed.Close()?;

    // Cancel succeeds on this provider without preventing it from finishing.
    let (release, wait) = channel();
    let pending = IAsyncOperation::<u32>::spawn(move || {
        wait.recv_timeout(Duration::from_secs(10)).map_err(|_| Error::from_hresult(failure))?;
        Ok(97)
    });
    let (tx, rx) = channel();
    let notify = AsyncOperationCompletedHandler::<u32>::new(move |_, status| {
        let _ = tx.send(status);
        Ok(())
    });
    pending.SetCompleted(&notify)?;
    pending.Cancel()?;
    assert_eq!(pending.Status()?, AsyncStatus::Started);
    release.send(()).unwrap();
    assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), AsyncStatus::Completed);
    assert_eq!(pending.GetResults()?, 97);
    pending.Close()?;
    Ok(())
}

fn exercise() -> Result<()> {
    exercise_async()?;
    let mut failures = 0usize;
    /* EXERCISE */
    /* BRIDGES */
    for cap in [1, 257, 4096] {
        let a = Buffer::Create(cap)?;
        let b = a.clone();
        assert_eq!(b.Capacity()?, cap);
        assert_eq!(b.Length()?, 0);
        a.SetLength(cap)?;
        assert_eq!(b.Length()?, cap);
        assert!(b.SetLength(cap + 1).unwrap_err().code().0 < 0);
        a.SetLength(0)?;
        assert_eq!(b.Length()?, 0);
        assert_eq!(b.Capacity()?, cap);
    }
    for (cat, sub) in [(0, 0), (3, 1), (15, 2), (81, 4)] {
        let a = BluetoothLEAppearance::FromParts(cat, sub)?;
        assert_eq!(a.RawValue()?, (cat << 6) | sub);
        let b = BluetoothLEAppearance::FromRawValue(a.RawValue()?)?;
        assert_eq!((b.Category()?, b.SubCategory()?), (cat, sub));
    }
    let g = GattPresentationFormat::FromParts(6, -2, 0x2700, 1, 0)?;
    assert_eq!((g.FormatType()?, g.Exponent()?, g.Unit()?, g.Namespace()?, g.Description()?),
               (6, -2, 0x2700, 1, 0));
    let name = HSTRING::from("Example.COM");
    assert_eq!(HostName::CreateHostName(&name)?.RawName()?, name);
    assert_eq!(HostName::Compare(&name, &name)?, 0);
    for (method, expected) in [(HttpMethod::Delete()?, "DELETE"), (HttpMethod::Get()?, "GET"),
        (HttpMethod::Head()?, "HEAD"), (HttpMethod::Options()?, "OPTIONS"),
        (HttpMethod::Patch()?, "PATCH"), (HttpMethod::Post()?, "POST"), (HttpMethod::Put()?, "PUT")] {
        assert_eq!(method.Method()?, HSTRING::from(expected));
    }
    let custom = HSTRING::from("PROPFIND");
    assert_eq!(HttpMethod::Create(&custom)?.Method()?, custom);
    let s = HSTRING::from("Å\u{0}X");
    let string = JsonValue::CreateStringValue(&s)?;
    assert_eq!(string.ValueType()?, JsonValueType::String);
    assert_eq!(string.GetString()?, s);
    assert!(string.GetBoolean().unwrap_err().code().0 < 0);
    for b in [true, false] {
        let value = JsonValue::CreateBooleanValue(b)?;
        assert_eq!(value.GetBoolean()?, b);
        assert_eq!(value.Stringify()?, HSTRING::from(if b { "true" } else { "false" }));
    }
    assert_eq!(JsonValue::CreateNullValue()?.Stringify()?, HSTRING::from("null"));
    for (literal, tag) in [("null", JsonValueType::Null), ("false", JsonValueType::Boolean),
        ("true", JsonValueType::Boolean), ("[]", JsonValueType::Array), ("{}", JsonValueType::Object),
        ("\"\"", JsonValueType::String), ("0", JsonValueType::Number)] {
        let input = HSTRING::from(literal);
        let mut out = None;
        assert!(JsonValue::TryParse(&input, &mut out)?);
        assert_eq!(out.as_ref().unwrap().ValueType()?, tag);
        let v = JsonValue::Parse(&input)?;
        assert_eq!(v.ValueType()?, tag);
        if literal == "[]" { assert_eq!(v.GetArray()?.ValueType()?, tag); }
        if literal == "{}" { assert_eq!(v.GetObject()?.ValueType()?, tag); }
        // A failed parse may still write a COM object. The Boolean is authoritative.
        for invalid in ["", "]", "}", "[", "{"] {
            assert!(!JsonValue::TryParse(&HSTRING::from(invalid), &mut out)?);
            println!("JsonValue rejected {invalid:?}, populated output = {}", out.is_some());
        }
    }
    let mut array = Some(JsonArray::Parse(&HSTRING::from("[]"))?);
    let mut object = Some(JsonObject::Parse(&HSTRING::from("{}"))?);
    for invalid in ["", "]", "}", "[", "{", "{}"] {
        assert!(!JsonArray::TryParse(&HSTRING::from(invalid), &mut array)?);
        println!("JsonArray rejected {invalid:?}, populated output = {}", array.is_some());
        assert!(JsonArray::TryParse(&HSTRING::from("[]"), &mut array)?);
        assert_eq!(array.as_ref().unwrap().ValueType()?, JsonValueType::Array);
    }
    for invalid in ["", "]", "}", "[", "{", "[]"] {
        assert!(!JsonObject::TryParse(&HSTRING::from(invalid), &mut object)?);
        println!("JsonObject rejected {invalid:?}, populated output = {}", object.is_some());
        assert!(JsonObject::TryParse(&HSTRING::from("{}"), &mut object)?);
        assert_eq!(object.as_ref().unwrap().ValueType()?, JsonValueType::Object);
    }
    assert_eq!(failures, 0, "WinRT static value checks failed");
    println!("Passed all static value calls and local WinRT round trips");
    Ok(())
}
"""



def run(methods, mode):
    with tempfile.TemporaryDirectory(prefix="winrt-values-") as directory:
        work = Path(directory)
        (work / "src").mkdir()
        shutil.copyfile(ROOT / "tests/consumer/Cargo.lock", work / "Cargo.lock")
        if mode == "portable":
            # Use the same exact versions without activating any WinRT APIs.
            (work / "Cargo.toml").write_text("""
[package]
name = "win32-consumer"
version = "0.0.0"
edition = "2024"
publish = false
[workspace]
resolver = "3"
[dependencies]
windows-result = "=0.101.0"
windows-strings = "=0.101.0"
""", encoding="utf-8")
            source = "use windows_result::{Error, HRESULT};\nuse windows_strings::HSTRING;\n"
            (work / "src/main.rs").write_text(source + "fn main() {\n" + PORTABLE + "}\n", encoding="utf-8")
            subprocess.run(["cargo", "run", "--offline"], cwd=work, check=True)
            print("Passed portable HSTRING and Error round trips")
            return
        extra = "" if mode == "consumer" else ', features = ["Win32_System_WinRT"]'
        (work / "Cargo.toml").write_text(f"""
[package]
name = "win32-consumer"
version = "0.0.0"
edition = "2024"
publish = false
[workspace]
resolver = "3"
[dependencies]
creusot-std = "=0.16.0"
windows = {{ version = "=0.101.0"{extra} }}
windows-creusot = {{ path = {json.dumps(str(ROOT / "specs"))}, features = ["all-winrt-helpers"] }}
""", encoding="utf-8")
        if mode == "consumer":
            creusot(work, methods)
        else:
            # Exercise the remaining independent getters after a mismatch.
            # Every caught panic still fails the suite after all observations.
            body = "\n".join(
                "if std::panic::catch_unwind(|| {\n" + render_native(m) +
                "\n}).is_err() { failures += 1; }"
                for m in methods if m.path in VALUES)
            (work / "src/main.rs").write_text(NATIVE.replace("/* EXERCISE */", body)
                                              .replace("/* BRIDGES */", PORTABLE), encoding="utf-8")
            cmd = ["cargo", "check", "--locked", "--target", TARGET]
            if mode == "native":
                require(os.name == "nt", "--native requires Windows")
                cmd = ["cargo", "run", "--locked"]
            subprocess.run(cmd, cwd=work, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    for flag in ["consumer", "portable", "cross-check", "native"]:
        mode.add_argument("--" + flag, dest="mode", action="store_const", const=flag)
    args = parser.parse_args()
    methods = read_methods()
    check_projection(methods)
    print(f"Audited {len(methods)} WinRT methods, including "
          f"{sum(m.path in VALUES for m in methods)} static value adapters")
    if args.mode:
        run(methods, args.mode)


if __name__ == "__main__":
    main()
