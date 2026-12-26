#!/usr/bin/env python3
"""Regenerate the reviewed native GDI+ contracts against Cargo.lock.

No unknown signature inherits a rule. Both SDK and crate revisions must be
reviewed again before extending the parameter and success tables below.
"""

import argparse
import hashlib
from pathlib import Path
import re
import runpy

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "specs/src/windows/Win32/Graphics/GdiPlus"
MODEL = "crate::models::gdiplus::"
SIGNATURES = "547468c0cbfbc8cb10a059341be547bea3bbc8dcc088ad8c101263170a4c5230"
# microsoft/win32metadata d6d7983138d82991cdaf76f855dc0ab3b70bb8a5
HEADERS = {
    "types": "35781a3fe33cb02de82dde95abb5b158b26d227770528c2fd0efa3cde68f64cc",
    "flat": "cdd339156d94c422f43a2e90a56a65b60c254b8fe8d991ab2bd307eb89948d4e",
    "effects": "777c12282499a563508d5b770f5355d91e9c858d9e8213b27db638751eeede7e",
    "init": "a3217a718f49982e775b2d21c4de42e842765b3ed9101c796120dd0e566dcd29",
    "enums": "ef7baec2af2f916cbf1a0ba9d0bba7910dedfb4930b2674371382666ba44a682",
    "headers": "eea24dc021ac4fa4262b36b01e6b10ce0d53ab2c126fa97003d23aff665a9cc9",
    "imaging": "1132b09a44ec3e21ddcdc7361776b493cce84d764a07d7c396b775b87a3eaa05",
    "colormatrix": "cda2dd202d5828f6793a65483cbe8d6280732f079fa48b729405511581d4405d",
    "pixelformats": "fed53c818c2c62fff7cf702505f13f32ce958d4ac52aaaeb88e9890165ff8d00",
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def binding_source():
    package, _ = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))["packages"]()
    module = Path(package["manifest_path"]).parent / "src/Windows/Win32/Graphics/GdiPlus/mod.rs"
    return module.read_text(encoding="utf-8")


def verify_sdk(sdk, source):
    headers = {}
    for stem, digest in HEADERS.items():
        path = sdk / "um" / f"gdiplus{stem}.h"
        data = path.read_bytes()
        require(hashlib.sha256(data).hexdigest() == digest, f"SDK changed: {path}")
        headers[stem] = data.decode("utf-8-sig")
    enum = headers["types"].split("_Return_type_success_(return == 0) enum Status", 1)[1]
    declared = dict(re.findall(r"(\w+)\s*=\s*(\d+)", enum.split("};", 1)[0]))
    projected = dict(re.findall(r"pub const (\w+): Status = Status\((\d+)\);", source))
    require(declared == projected and declared["Ok"] == "0"
            and sorted(map(int, declared.values())) == list(range(22)), "Status enum changed")
    sdk_names = set()
    for header, count in (("flat", 617), ("effects", 5), ("init", 1)):
        names = set(re.findall(
            r"\b(?:GpStatus|Status)\s+(?:(?:WINGDIPAPI|WINAPI|__stdcall)\s+)?(Gdip\w+)\s*\(",
            headers[header]))
        names -= {"GdipSetImageAttributesICMMode", "GdipFontCollectionEnumerable",
                  "GdipFontCollectionEnumerate"}  # Unprojected declarations
        require(len(names) == count, f"unexpected Status declaration count in {header}: {len(names)}")
        sdk_names |= names
    rust_names = set(re.findall(r"^pub unsafe fn (\w+).* -> Status", source, re.M))
    require(sdk_names == rust_names, f"Status projection changed: {sdk_names ^ rust_names}")
    require(re.search(r"UINT\s+WINGDIPAPI\s+GdipEmfToWmfBits\(", headers["flat"]),
            "EmfToWmfBits signature changed")


def qualify(ty):
    ty = ty.replace("windows_core::", "windows::core::")
    ty = ty.replace("super::super::", "windows::Win32::").replace("super::", "windows::Win32::Graphics::")
    return re.sub(r"(?<!:)\b(?!Option\b|P\d\b)[A-Z]\w*", r"gp::\g<0>", ty)


def signatures(source):
    raw = re.findall(r"^pub unsafe fn ([^{]+?)\{", source, re.M)
    digest = hashlib.sha256("\n".join(raw).encode()).hexdigest()
    require(digest == SIGNATURES, "GDI+ signatures changed, review all following tables")
    result = {}
    for line in raw:
        m = re.fullmatch(r"(\w+)(?:<[^>]+>)?\(([^)]*)\) -> (Status|u32)(?:\nwhere\n(.+))?",
                         line.strip(), re.S)
        if not m:
            continue
        name, params, ret, bounds = m.groups()
        # Avoid shadowing the implicit result binder in Is* functions.
        args = {}
        for param in params.split(", "):
            key, ty = param.removeprefix("mut ").split(": ")
            args["answer" if key == "result" else key] = ty
        generic = ""
        if bounds:
            generic = "<" + ", ".join(qualify(b.strip().rstrip(",")) for b in bounds.splitlines()) + ">"
        result[name] = (generic, args, ret)
    require(len(result) == 624, "expected 623 Status functions and EmfToWmfBits")
    return result


# Caller domains for *by-value* selectors. Invalid and Count/Max/Last
# sentinels are deliberately excluded. ColorAdjustTypeAny is reserved.
ENUMS = {
    "ColorAdjustType": (0, 4),
    "ColorMatrixFlags": (0, 2), "CombineMode": (0, 5), "CompositingMode": (0, 1),
    "CompositingQuality": (0, 4), "CoordinateSpace": (0, 2), "DashStyle": (0, 5),
    "DitherType": (0, 9), "EmfType": (3, 5), "FillMode": (0, 1),
    "FlushIntention": (0, 1), "GpTestControlEnum": (0, 2), "HatchStyle": (0, 52),
    "HistogramFormat": (0, 7), "InterpolationMode": (0, 7), "LineJoin": (0, 3),
    "LinearGradientMode": (0, 3), "MatrixOrder": (0, 1), "MetafileFrameUnit": (2, 7),
    "PaletteType": (0, 9), "PenAlignment": (0, 1), "PixelOffsetMode": (0, 4),
    "RotateFlipType": (0, 7), "SmoothingMode": (0, 5), "StringAlignment": (0, 2),
    "StringDigitSubstitute": (0, 3), "StringTrimming": (0, 5), "TextRenderingHint": (0, 5),
    "Unit": (0, 6), "WarpMode": (0, 1), "WrapMode": (0, 4),
}


def selectors(name, args):
    for arg, ty in args.items():
        v = f"{arg}.0@"
        if ty in ENUMS:
            lo, hi = ENUMS[ty]
            if name == "SetPageUnit":
                lo = 1  # UnitWorld is not a page unit.
            if ty == "WrapMode" and name.startswith(("CreateLineBrush", "SetLineWrapMode")):
                hi = 3  # Linear gradients do not support WrapModeClamp.
            yield f"{lo} <= {v} && {v} <= {hi}"
        elif ty == "DashCap":
            yield f"{v} == 0 || {v} == 2 || {v} == 3"
        elif ty == "LineCap":
            yield f"(0 <= {v} && {v} <= 3) || (16 <= {v} && {v} <= 20) || {v} == 255"
        elif ty == "ColorChannelFlags":
            yield f"enableflag ==> 0 <= {v} && {v} <= 3"
        elif arg == "style" and ty == "i32":
            yield "0 <= style@ && style@ <= 15"


# Nullable, conditionally used, or insufficiently documented to infer
# non-null on Ok. '*' denotes a family, not a projected signature wildcard.
# Integer geometry twins use exactly the same policy.
OPTIONAL = {
    "AddPathString": "format",
    "BitmapApplyEffect": "roi auxdata auxdatasize",
    "BitmapConvertFormat": "palette",
    "BitmapCreateApplyEffect": "roi outputrect auxdata auxdatasize",
    "BitmapGetHistogram": "channel0 channel1 channel2 channel3",
    "BitmapLockBits": "rect",
    "ConvertToEmfPlus*": "refgraphics conversionfailureflag",
    "CreateCustomLineCap": "fillpath strokepath",
    "CreateFontFamilyFromName": "fontcollection",
    "CreateMetafileFromWmf*": "wmfplaceablefileheader",
    "CreatePathIter": "path",
    "CreateTextureIA": "imageattributes",
    "DrawDriverString": "matrix",
    "DrawImageFX": "source xform effect imageattributes",
    "DrawImagePointsRect": "callbackdata imageattributes",
    "DrawImageRectRect": "callbackdata imageattributes",
    "DrawString": "stringformat",
    "EnumerateMetafile*": "callbackdata imageattributes",
    "FlattenPath": "matrix",
    "GetEffectParameters": "params",
    "GetFontHeight": "graphics",
    "GetImageDimension": "width height",
    "GetImageThumbnail": "callbackdata",
    "GetLogFont*": "graphics",
    "GetMetafileHeaderFromWmf": "wmfplaceablefileheader",
    "GetPathWorldBounds": "matrix pen",
    "GetRegionBounds": "graphics",
    "GetRegionHRgn": "graphics",
    "GetRegionScans": "rects matrix",
    "GetRegionScansCount": "matrix",
    "GetStringFormatDigitSubstitution": "language substitute",
    "GetStringFormatTabStops": "firsttaboffset",
    "ImageGetFrameCount": "dimensionid",
    "ImageSelectActiveFrame": "dimensionid",
    "InitializePalette": "bitmap",
    "IsEmptyRegion": "graphics",
    "IsEqualRegion": "graphics",
    "IsInfiniteRegion": "graphics",
    "IsOutlineVisiblePathPoint": "graphics",
    "IsVisiblePathPoint": "graphics",
    "IsVisibleRegion*": "graphics",
    "MeasureCharacterRanges": "stringformat",
    "MeasureDriverString": "matrix",
    "MeasureString": "stringformat codepointsfitted linesfilled",
    "MultiplyLineTransform": "matrix",  # Null transformation is a no-op (brush.c).
    "PathIterNextMarkerPath": "path",
    "PathIterNextSubpathPath": "path isclosed",
    "RecordMetafile*": "framerect",
    "Save*": "encoderparams",
    "SetImageAttributesColorMatrix": "colormatrix graymatrix",
    "SetImageAttributesRemapTable": "map",
    "SetPenCustom*": "customcap",
    "TestControl": "param1",
    "TransformPath": "matrix",  # An empty path succeeds without a transform (graphicspath.c).
    "WarpPath": "matrix",
    "WidenPath": "matrix",
    "WindingModeOutline": "matrix",
    "lusStartup": "output",
}


def arrays(name, args):
    """Yield caller-owned flat buffers as (argument, exact size in bytes)."""
    if args.get("count") in ("i32", "u32"):
        widths = {"points": 8, "destpoints": 8, "dstpoints": 8, "pts": 8, "rects": 16,
                  "types": 1, "dash": 4, "blend": 4, "positions": 4, "tabstops": 4,
                  "dimensionids": 16}
        counted = [p for p in args if p in widths]
        require(counted, f"unreviewed count in {name}")
        for p in counted:
            yield p, f"count@ * {widths[p]}"
    if name == "CreatePath2":
        yield "param0", "param2@ * 8"
        yield "param1", "param2@"
    if name == "PathIterCopyData":
        yield "points", "(endindex@ - startindex@ + 1) * 8"
        yield "types", "endindex@ - startindex@ + 1"
    if name in ("GetImageEncoders", "GetImageDecoders"):
        yield name.removeprefix("GetImage").lower(), "size@"
    fixed = {
        "BitmapCreateApplyEffect": ("inputbitmaps", "numinputs@ * (usize::BITS@ / 8)"),
        "Comment": ("data", "sizedata@"),
        "CreateMatrix3": ("dstplg", "24"),
        "CreateRegionRgnData": ("regiondata", "size@"),
        "GetAllPropertyItems": ("allitems", "totalbuffersize@"),
        "GetEncoderParameterList": ("buffer", "size@"),
        "GetImagePalette": ("palette", "size@"),
        "GetLineColors": ("colors", "8"),
        "GetMatrixElements": ("matrixout", "24"),
        "GetPropertyIdList": ("list", "numofproperty@ * 4"),
        "GetPropertyItem": ("buffer", "propsize@"),
        "MeasureCharacterRanges": ("regions", "regioncount@ * (usize::BITS@ / 8)"),
        "PlayMetafileRecord": ("data", "datasize@"),
        "PrivateAddMemoryFont": ("memory", "length@"),
        "SetEffectParameters": ("params", "size@"),
        "SetStringFormatMeasurableCharacterRanges": ("ranges", "rangecount@ * 8"),
    }
    if name in fixed:
        yield fixed[name]


def geometry(name, args):
    if args.get("count") != "i32":
        return
    if name.endswith("Beziers"):
        yield "4 <= count@ && (count@ - 1) % 3 == 0"
    elif name.endswith("Curve3"):
        yield "0 <= offset@ && 0 < numberofsegments@ && offset@ + numberofsegments@ < count@"
    elif name.startswith(("DrawImage", "EnumerateMetafile")):
        yield "count@ == 3"
    elif name == "WarpPath":
        yield "count@ == 3 || count@ == 4"
    elif name == "SetPenCompoundArray":
        yield "0 < count@ && count@ % 2 == 0"
    elif name == "SetPenDashArray" or name.endswith("Rectangles"):
        yield "0 < count@"
    elif name.endswith(("Lines", "Line2", "Curve", "Curve2")) or name == "CreatePathGradient":
        yield "2 <= count@"
    elif name.endswith(("Polygon", "Polygon2")):
        yield "3 <= count@"
    else:
        yield "0 <= count@"


def special(name, args):
    # Use non-wrapping Int arithmetic even for sums of two signed INTs.
    yield from geometry(name, args)
    if args.get("length") == "i32":
        yield "0 < length@" if name == "PrivateAddMemoryFont" else "-1 <= length@"
    if name in ("DrawDriverString", "MeasureDriverString"):
        yield "0 <= flags@ && flags@ <= 15"
        yield "length@ > 0 ==> " + MODEL + "buffer(text.addr_logic(), 2 * length@)"
        yield ("length@ > 0 ==> " + MODEL + "buffer(positions.addr_logic(), "
               "if (flags@ / 4) % 2 == 1 { 8 } else { 8 * length@ })")
    if name in ("SetStringFormatFlags", "CreateStringFormat"):
        key = "flags" if name == "SetStringFormatFlags" else "formatattributes"
        yield MODEL + f"string_format({key})"
    if name in ("GetImageDecoders", "GetImageEncoders"):
        yield MODEL + f"codec_table(num{name.removeprefix('GetImage').lower()}, size)"
    if name.startswith("EnumerateMetafile"):
        yield "callback@ != 0"
    if name in ("BitmapApplyEffect", "BitmapCreateApplyEffect"):
        yield "useauxdata ==> !auxdata.is_null_logic() && !auxdatasize.is_null_logic()"
    if name in ("BitmapGetPixel", "BitmapSetPixel"):
        yield "0 <= x@ && 0 <= y@"
    if args.get("format") == "i32":
        allow_default = name in ("CloneBitmapArea", "BitmapLockBits")
        yield ("format@ == 0 || " if allow_default else "") + MODEL + "pixel_format(format)"
    if name in ("CreateFromHDC", "CreateFromHDC2", "ReleaseDC", "CreateFontFromDC"):
        yield "!hdc.0.is_null_logic()"
    if name in ("CreateMetafileFromEmf", "GetMetafileHeaderFromEmf"):
        yield "!hemf.0.is_null_logic()"
    if name in ("CreateMetafileFromWmf", "GetMetafileHeaderFromWmf"):
        yield "!hwmf.0.is_null_logic()"
    specific = {
        "BitmapConvertFormat": [
            "2 <= dithertype.0@ && dithertype.0@ <= 8 ==> palettetype.0@ >= 2",
            "(format@ / 65536) % 2 == 1 ==> !palette.is_null_logic()",
        ],
        "BitmapCreateApplyEffect": ["numinputs@ > 0"],
        "BitmapGetHistogram": [MODEL + "histogram(format, numberofentries, channel0, channel1, channel2, channel3)"],
        "BitmapLockBits": [MODEL + "lock_mode(flags)"],
        "CreateBitmapFromGraphics": ["width@ > 0 && height@ > 0"],
        "CreateBitmapFromHBITMAP": ["!hbm.0.is_null_logic()"],
        "CreateBitmapFromHICON": ["!hicon.0.is_null_logic()"],
        "CreateBitmapFromScan0": [MODEL + "scanlines(scan0, width, height, stride, format)"],
        "CreateCustomLineCap": ["!fillpath.is_null_logic() || !strokepath.is_null_logic()"],
        "CreatePath2": ["0 <= param2@"],
        "CreateRegionRgnData": ["0 < size@"],
        "GetFontCollectionFamilyList": ["(*gpfamilies)@.len() <= i32::MAX@"],
        "GetPathTypes": ["(*types)@.len() <= i32::MAX@"],
        "GetRegionData": ["(*buffer)@.len() <= u32::MAX@"],
        "InitializePalette": [
            "0 <= optimalcolors@",
            "optimalcolors@ > 0 ==> palettetype.0@ == 1 && !bitmap.is_null_logic()",
            "optimalcolors@ == 0 ==> bitmap.is_null_logic()",
        ],
        "MeasureCharacterRanges": [
            "0 <= regioncount@ && regioncount@ <= 32",
            "regioncount@ > 0 ==> !stringformat.is_null_logic()",
        ],
        "PathIterCopyData": [
            "0 <= startindex@ && startindex@ <= endindex@",
            "endindex@ - startindex@ + 1 <= i32::MAX@",
        ],
        "PlayMetafileRecord": [
            "datasize@ != 0 ==> data.addr_logic()@ % (if (recordtype.0@ / 65536) % 2 == 1 { 2 } else { 4 }) == 0",
        ],
        "SetImageAttributesColorMatrix": [
            "enableflag ==> !colormatrix.is_null_logic()",
            "enableflag && flags.0@ == 2 ==> !graymatrix.is_null_logic()",
        ],
        "SetImageAttributesRemapTable": ["enableflag ==> " + MODEL + "buffer(map.addr_logic(), mapsize@ * 8)"],
        "SetImageAttributesWrapMode": ["!clamp"],
        "SetStringFormatHotkeyPrefix": ["0 <= hotkeyprefix@ && hotkeyprefix@ <= 2"],
        "SetStringFormatMeasurableCharacterRanges": ["0 <= rangecount@ && rangecount@ <= 32"],
    }
    yield from specific.get(name, [])


def contract(name, args):
    if name == "EmfToWmfBits":
        return [
            "!hemf.0.is_null_logic()", "0 <= eflags@ && eflags@ <= 7",
            "match pdata16 { None => true, Some(b) => 0 < (*b)@.len() && (*b)@.len() <= u32::MAX@ }",
        ], ["match pdata16 { None => true, Some(b) => result@ <= (*b)@.len() && (^b)@.len() == (*b)@.len() }"]

    pre = [*selectors(name, args), *special(name, args)]
    post = [MODEL + "status(result)"]
    # Numeric span obligations on arrays supplied by a caller are independent
    # of whether GDI+ will return Ok. Empty spans need no fabricated pointer.
    optional = set()
    for family, params in OPTIONAL.items():
        if (name.startswith(family[:-1]) if family.endswith("*") else name == family):
            optional.update(params.split())
    for param, size in arrays(name, args):
        require(param in args, f"unknown counted parameter {name}.{param}")
        pre.append(MODEL + f"buffer({param}.addr_logic(), {size})")
        optional.add(param)

    mandatory = [p for p, ty in args.items() if ty.startswith("*") and p not in optional]
    nullable = []
    for p in mandatory:
        checks = f"!{p}.is_null_logic()"
        # The valid release domain requires a live object at entry. Neither
        # success nor failure grants dereference permission after a release.
        if name.startswith(("Delete", "Dispose")) or name == "ImageForceValidation":
            pre.append(checks)
        elif name.startswith(("Draw", "Measure")) and "length" in args and p in ("text", "positions"):
            pre.append(f"length@ != 0 ==> {checks}")
        else:
            nullable.append(checks)
    if nullable:
        post.append("result.0@ == 0 ==> " + " && ".join(nullable))
    for fn, buf in (("GetPathTypes", "types"), ("GetRegionData", "buffer"),
                    ("GetFontCollectionFamilyList", "gpfamilies")):
        if name == fn:
            post.append(f"(^{buf})@.len() == (*{buf})@.len()")
    if name == "GetFamilyName":
        post.append("result.0@ == 0 ==> exists<i: Int> 0 <= i && i < 32 && (^name)@[i]@ == 0")
    require(pre or len(post) > 1, f"unreviewed signature: {name}")
    return pre, post


def generate(source):
    functions = signatures(source)
    blocks = []
    for name, (generic, args, ret) in functions.items():
        plain = name.removesuffix("I") if name.endswith("I") and name[:-1] in functions else name
        requires, ensures = contract(plain.removeprefix("Gdip"), args)
        lines = [f"        #[requires({q})]" for q in requires]
        lines.extend(f"        #[ensures({q})]" for q in ensures)
        lines.append(f"        unsafe fn {name}{generic}(")
        lines.extend(f"            {arg}: {qualify(ty)}," for arg, ty in args.items())
        lines.append(f"        ) -> {qualify(ret)};")
        blocks.append("\n".join(lines))
    return {
        OUT / f"flat_{offset // 64 + 1:02}.rs":
            "// Generated by scripts/gdiplus_contracts.py. See docs/gdiplus-contracts.md.\n"
            "win32_spec! {\n    mod windows.Win32.Graphics.GdiPlus {\n"
            + "\n\n".join(blocks[offset:offset + 64]) + "\n    }\n}\n"
        for offset in range(0, len(blocks), 64)
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, help="directory containing pinned um/gdiplus*.h")
    parser.add_argument("--write", action="store_true", help="regenerate instead of comparing")
    options = parser.parse_args()
    source = binding_source()
    if options.sdk:
        verify_sdk(options.sdk, source)
    files = generate(source)
    if options.write:
        OUT.mkdir(parents=True, exist_ok=True)
        for file, text in files.items():
            file.write_text(text, encoding="utf-8")
    require(set(OUT.glob("flat_*.rs")) == set(files), "GDI+ contract shards changed")
    for file, text in files.items():
        require(file.read_text(encoding="utf-8") == text, f"stale GDI+ contracts in {file}")
    all_text = "".join(files.values())
    print("GDI+ checked 624 SDK imports,", all_text.count("#[requires"), "requires,",
          all_text.count("#[ensures"), "ensures")


if __name__ == "__main__":
    main()
