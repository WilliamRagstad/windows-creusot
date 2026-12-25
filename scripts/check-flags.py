#!/usr/bin/env python3
"""Gate flag contracts on the exact six reviewed implementations in windows."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import tomllib

ROOT = Path(__file__).resolve().parents[1]
# Keep each opt-in domain explicit. Modules outside this selection never
# become contracts automatically when the upstream crate changes.
GROUPS = {
    "devices": [
        "Devices/Communication", "Devices/DeviceAndDriverInstallation", "Devices/DeviceQuery",
        "Devices/Display",
    ],
    "foundation": ["Foundation"],
    "globalization": ["Globalization"],
    "graphics": ["Graphics/Gdi"],
    "graphics-desktop": ["Graphics/DirectManipulation", "Graphics/Dwm"],
    "graphics-dxgi": ["Graphics/Dxgi"],
    "graphics-d3d12": ["Graphics/Direct3D12"],
    "networking": ["Networking/WinSock"],
    "network-management": [
        "NetworkManagement/Dns", "NetworkManagement/NetManagement", "NetworkManagement/WNet",
        "NetworkManagement/WindowsFilteringPlatform",
    ],
    "security": ["Security"],
    "security-identity": [
        "Security/AppLocker", "Security/Authentication/Identity", "Security/Credentials",
        "Security/EnterpriseData", "Security/WinTrust",
    ],
    "storage": ["Storage/FileSystem"],
    "storage-virtual": [
        "Storage/CloudFilters", "Storage/OperationRecorder", "Storage/ProjectedFileSystem",
        "Storage/Vhd",
    ],
    "system": ["System/Diagnostics/Debug", "System/Memory", "System/Threading"],
    "system-diagnostics": [
        "System/ApplicationVerifier", "System/Diagnostics/Etw",
        "System/Diagnostics/ProcessSnapshotting", "System/Diagnostics/ToolHelp",
        "System/ErrorReporting", "System/Recovery",
    ],
    "system-io": ["System/Console", "System/DataExchange", "System/Ioctl", "System/Pipes"],
    "system-services": [
        "System/JobObjects", "System/LibraryLoader", "System/Power", "System/Registry",
        "System/Services", "System/Shutdown", "System/StationsAndDesktops",
        "System/SystemInformation", "System/SystemServices", "System/WindowsProgramming",
    ],
    "system-virtualization": [
        "System/HostComputeSystem", "System/Hypervisor", "System/SubsystemForLinux",
    ],
    "ui": ["UI/Controls", "UI/WindowsAndMessaging"],
    "ui-input": [
        "UI/HiDpi", "UI/Input", "UI/Input/KeyboardAndMouse", "UI/Input/Pointer", "UI/Input/Touch",
        "UI/Input/XboxController", "UI/InteractionContext",
    ],
    "ui-dialogs": ["UI/Controls/Dialogs"],
    "ai": [
        "AI/MachineLearning/DirectML", "AI/MachineLearning/WinML",
    ],
    "graphics-rendering": [
        "Graphics/Direct2D/Common",
        "Graphics/Direct2D",
        "Graphics/Direct3D11",
        "Graphics/DirectWrite",
        "Graphics/OpenGL",
        "Graphics/Printing",
    ],
    "media": [
        "Media",
        "Media/Audio",
        "Media/DirectShow",
        "Media/MediaFoundation",
    ],
    "network-services": [
        "NetworkManagement/IpHelper",
        "NetworkManagement/Rras",
        "NetworkManagement/WiFi",
        "NetworkManagement/WindowsFirewall",
        "Networking/HttpServer",
        "Networking/WinHttp",
        "Networking/WinInet",
    ],
    "security-access": [
        "Security/Authentication/Identity/Provider",
        "Security/Authorization/UI",
        "Security/Authorization",
    ],
    "security-cryptography": [
        "Security/Cryptography/Catalog",
        "Security/Cryptography/Certificates",
        "Security/Cryptography/UI",
        "Security/Cryptography",
    ],
    "storage-packaging": [
        "Storage/Packaging/Appx",
        "Storage/Packaging/Opc",
        "Storage/Xps",
    ],
    "com": [
        "System/Com/StructuredStorage",
        "System/Com",
        "System/Ole",
        "System/Variant",
    ],
    "system-management": [
        "System/ApplicationInstallationAndServicing",
        "System/Diagnostics/Debug/ActiveScript",
        "System/GroupPolicy",
        "System/MessageQueuing",
        "System/RemoteDesktop",
        "System/Rpc",
        "System/Search",
        "System/Wmi",
    ],
    "winrt": [
        "System/WinRT/Storage",
        "System/WinRT",
    ],
    "ui-shell": [
        "UI/Shell/PropertiesSystem",
        "UI/Shell",
    ],
    "ui-text": [
        "UI/Accessibility",
        "UI/Animation",
        "UI/Controls/RichEdit",
        "UI/Input/Ime",
        "UI/Ribbon",
        "UI/TextServices",
    ],
}
# Use absolute paths within src/Windows. WinRT has names such as Storage
# which must not be confused with Win32/Storage or the WDK namespaces.
GROUPS = {k: ["Win32/" + m for m in paths] for k, paths in GROUPS.items()}
GROUPS.update({
    "runtime-applicationmodel": [
        "ApplicationModel/Appointments",
        "ApplicationModel/Calls/Background",
        "ApplicationModel/Calls",
        "ApplicationModel/Contacts",
        "ApplicationModel/DataTransfer/DragDrop/Core",
        "ApplicationModel/DataTransfer/DragDrop",
        "ApplicationModel/DataTransfer",
        "ApplicationModel/Email",
        "ApplicationModel/UserDataAccounts",
        "ApplicationModel/UserDataTasks",
        "ApplicationModel",
    ],
    "runtime-data": [
        "Data/Text",
    ],
    "runtime-devices": [
        "Devices/Bluetooth/Advertisement",
        "Devices/Bluetooth/GenericAttributeProfile",
        "Devices/Bluetooth",
        "Devices/Display/Core",
        "Devices/Enumeration",
        "Devices/Geolocation/Geofencing",
        "Devices/Lights",
        "Devices/PointOfService",
        "Devices/SmartCards",
        "Devices/Usb",
    ],
    "runtime-foundation": [
        "Foundation/Diagnostics",
        "Foundation/Metadata",
    ],
    "runtime-gaming": [
        "Gaming/Input/ForceFeedback",
        "Gaming/Input",
    ],
    "runtime-graphics": [
        "Graphics/DirectX/Direct3D11",
        "Graphics/Display",
        "Graphics/Printing/OptionDetails",
        "Graphics/Printing/Workflow",
    ],
    "runtime-management": [
        "Management/Deployment",
        "Management/Update",
    ],
    "runtime-media": [
        "Media/Audio",
        "Media/Casting",
        "Media/MediaProperties",
        "Media/Protection",
    ],
    "runtime-networking": [
        "Networking/Connectivity",
        "Networking/NetworkOperators",
        "Networking/Proximity",
        "Networking/Vpn",
        "Networking/XboxLive",
        "Networking",
    ],
    "runtime-security": [
        "Security/Authentication/Web/Provider",
        "Security/Authentication/Web",
        "Security/Cryptography/Certificates",
        "Security/Isolation",
    ],
    "runtime-services": [
        "Services/Maps/Guidance",
        "Services/Maps",
    ],
    "runtime-storage": [
        "Storage/AccessCache",
        "Storage/FileProperties",
        "Storage/Provider",
        "Storage/Streams",
        "Storage",
    ],
    "runtime-system": [
        "System/Diagnostics/TraceReporting",
        "System/Profile",
        "System/RemoteDesktop/Input",
        "System/Threading",
        "System",
    ],
    "runtime-ui": [
        "UI/ApplicationSettings",
        "UI/Composition/Diagnostics",
        "UI/Composition/Interactions",
        "UI/Composition",
        "UI/Core",
        "UI/Input/Preview/Injection",
        "UI/Input/Preview/Text",
        "UI/Input/Spatial",
        "UI/Input",
        "UI/Notifications",
        "UI/Popups",
        "UI/StartScreen",
        "UI/Text",
        "UI/ViewManagement",
    ],
    "wdk": [
        "Wdk/Storage/FileSystem",
    ],
})
METHODS = ["contains", "bitor", "bitand", "bitor_assign", "bitand_assign", "not"]
# SHA-256 over all six adjacent impl blocks, excluding the final newline and
# replacing the concrete type name with $TYPE. Reviewed against windows 0.101.0
# Win32/Foundation/mod.rs lines 1035-1067 (DUPLICATE_HANDLE_OPTIONS).
SCHEMA = "3087a7fefad28664aaac1ab745b1539355aca812c3af2b8c4610f2f6f5f3c71f"
# A projected enum may have named associated constants and RuntimeType
# metadata before the six operations. Verify the struct and impl separately.
CANDIDATE = re.compile(r"^impl (\w+) \{\n    pub const fn contains\(", re.M)
STRUCT = re.compile(
    r"^((?:#\[[^\n]*\]\n)*)pub struct (\w+)\(pub (\w+)\);$", re.M
)
ATTRS = "#[repr(transparent)]\n#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]\n"


def check_features(features):
    names = {f"flags-{group}" for group in GROUPS}
    if set(features.get("all-flags", [])) != names:
        raise SystemExit("all-flags must select the reviewed flag groups")
    runner = tomllib.loads((ROOT / "runner/Cargo.toml").read_text())["features"]
    shards = runner["flag-tests"]
    selected = [d for shard in shards for d in runner[shard]]
    if sorted(selected) != sorted("windows-creusot/" + name for name in names):
        raise SystemExit("test shards must partition the entire flag catalog without overlap")
    if set(features.get("foundation", [])) != {"windows/Win32_Foundation"}:
        raise SystemExit("foundation must select Win32_Foundation only")
    for group, modules in GROUPS.items():
        feature = f"flags-{group}"
        expected = {"foundation"} if modules[0].startswith("Win32/") else set()
        expected.update("windows/" + m.replace("/", "_") for m in modules if m != "Win32/Foundation")
        if group == "runtime-devices":
            expected.add("windows/Foundation_Numerics")  # DisplayMode.VSyncRate uses Rational.
        if set(features.get(feature, [])) != expected:
            raise SystemExit(f"{feature} must select only its reviewed modules and foundation")


def matches(module, source):
    candidates = list(CANDIDATE.finditer(source))
    # A changed signature or an intervening item must not silently disappear
    # from a regenerated catalog. The selected modules have one of each.
    contains = len(re.findall(r"\bfn\s+contains\b", source))
    bit_or = source.count("impl core::ops::BitOr for ")
    if not (0 < len(candidates) == contains == bit_or):
        raise SystemExit(f"missing or unsupported flag implementation in {module}")
    structs = {}
    for attrs, name, inner in STRUCT.findall(source):
        structs.setdefault(name, []).append((attrs, inner))
    for match in candidates:
        name = match[1]
        full = "windows::" + module.replace("/", "::") + "::" + name
        if len(structs.get(name, [])) != 1:
            raise SystemExit(f"ambiguous or missing representation for {full}")
        attributes, inner = structs[name][0]
        if attributes != ATTRS or inner not in {"u8", "u16", "i16", "u32", "i32", "u64"}:
            raise SystemExit(f"unreviewed flag representation for {full}")
        start = match.start()
        last = source.find(f"impl core::ops::Not for {name} {{", start)
        end = source.find("\n}", last)
        body = source[start:end + 2].replace(name, "$TYPE")
        if last < 0 or end < 0 or hashlib.sha256(body.encode()).hexdigest() != SCHEMA:
            raise SystemExit(f"flag implementation drift for {full}")
        yield full, inner


def scan(root):
    for group, modules in GROUPS.items():
        for module in modules:
            source = (root / module / "mod.rs").read_text(encoding="utf-8")
            for path, inner in matches(module, source):
                yield {"path": path, "repr": inner, "feature": f"flags-{group}"}


def list_remaining(root):
    """Report exact schema matches without enabling or registering them."""
    selected = {module for modules in GROUPS.values() for module in modules}
    remaining = {}
    for path in sorted(root.rglob("mod.rs")):
        module = path.parent.relative_to(root).as_posix()
        if module not in selected:
            source = path.read_text(encoding="utf-8")
            if CANDIDATE.search(source):
                remaining[module] = sum(1 for _ in matches(module, source))
    for module, count in remaining.items():
        print(f"{module}: {count}")
    print(f"Outside the catalog: {sum(remaining.values())} types in {len(remaining)} namespaces")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--write", action="store_true", help="regenerate both reviewed outputs")
    action.add_argument("--remaining", action="store_true", help="list excluded schema matches")
    args = parser.parse_args()
    # Use the same cargo metadata selection and exact-version checks as the API audit.
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, features = audit["packages"]()
    check_features(features)
    root = Path(package["manifest_path"]).parent
    revision = json.loads((root / ".cargo_vcs_info.json").read_text())["git"]["sha1"]
    bindings = root / "src/Windows"
    types = sorted(scan(bindings), key=lambda row: row["path"])
    if len(types) != len({row["path"] for row in types}) or not types:
        raise SystemExit("empty or duplicated flag inventory")
    metadata = {
        "package": "windows", "version": package["version"], "revision": revision,
        "schema_sha256": SCHEMA, "methods": METHODS, "types": types,
    }
    catalog = "// Generated by scripts/check-flags.py --write\nflag_catalog! {\n" + "".join(
        f'    "{row["feature"]}" => {row["path"]},\n' for row in types
    ) + "}\n"
    files = {
        ROOT / "metadata/flags.json": json.dumps(metadata, indent=2) + "\n",
        ROOT / "specs/src/flags/catalog.rs": catalog,
    }
    for path, content in files.items():
        if args.write:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        elif not path.exists() or path.read_text(encoding="utf-8") != content:
            raise SystemExit(f"{path.name} drifted. Review before running check-flags.py --write")
    print(f"Matched {len(types)} flag types and {len(types) * len(METHODS)} method contracts")
    if args.remaining:
        list_remaining(bindings)


if __name__ == "__main__":
    main()
