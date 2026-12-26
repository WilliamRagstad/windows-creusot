"""Reviewed argument families for the GDI+ native probes.

Fixtures use owned, live objects declared in fixtures.rs.in. No argument is
invented from a parameter's Rust type. In particular every array below has a
known extent, even in signatures that omit a length.
"""


def families():
    sections = {}

    def add(section, *statements):
        sections.setdefault(section, []).extend(statements)

    def call(section, name, args):
        add(section, f"must!(Gdip{name}, {args});")

    def get(section, target, names):
        for name in names.split():
            call(section, "Get" + name, f"{target}, &mut Default::default()")

    for suffix in ("", "I"):
        rect = "&rect" if suffix else "&rectf"
        points = "points" if suffix else "pointsf"
        count = f"{points}.as_ptr(), 4"
        triangle = f"{points}.as_ptr(), 3"

        def coords(*numbers):
            return ", ".join(str(n) if suffix else f"{n}.0" for n in numbers)

        xy = coords(1, 1)
        bounds = coords(1, 1, 8, 8)
        figures = {
            "Ellipse": bounds, "Rectangle": bounds, "Rectangles": f"{rect}, 1",
            "Pie": bounds + ", 0.0, 90.0", "ClosedCurve": count, "Polygon": count,
            "ClosedCurve2": count + ", 0.5",
        }
        outlines = {
            "Arc": bounds + ", 0.0, 90.0", "Line": coords(1, 1, 9, 9),
            "Bezier": coords(1, 1, 9, 1, 9, 9, 1, 9), "Beziers": count,
            "Curve": count, "Curve2": count + ", 0.5", "Curve3": count + ", 0, 2, 0.5",
        }
        for verb, target in (("Draw", "g, pen"), ("AddPath", "drawing"), ("Fill", "g, brush")):
            args = figures.copy()
            if verb == "Fill":
                args["Polygon2"] = count
                args["Polygon"] += ", fill"
                args["ClosedCurve2"] += ", fill"
            else:
                args.update(outlines)
                args["Lines" if verb == "Draw" else "Line2"] = count
            for shape, arguments in args.items():
                call("drawing", verb + shape + suffix, f"{target}, {arguments}")

        for shape, args in {
            "": xy, "Rect": bounds, "Points": triangle,
            "PointRect": f"{xy}, {bounds}, pixel",
            "PointsRect": f"{triangle}, {bounds}, pixel, attrs, 0, null_mut()",
            "RectRect": f"{bounds}, {bounds}, pixel, attrs, 0, null_mut()",
        }.items():
            call("images", "DrawImage" + shape + suffix, "g, img, " + args)

        # GDI+ synchronously enumerates our own drawing.
        for region, src in (("", ""), ("SrcRect", f", {rect}, pixel")):
            for dest, args in (("Point", f"&{points}[0]"), ("Points", triangle), ("Rect", rect)):
                add("metafile", "playback.calls = 0;")
                call("metafile", f"EnumerateMetafile{region}Dest{dest}{suffix}",
                     f"target, metafile, {args}{src}, callback, (&raw mut playback).cast(), null()")
                add("metafile", "assert!(playback.calls > 0 && !playback.failed);")

        for ctor, args, destructor in (
            ("CloneBitmapArea", f"{bounds}, ARGB, bmp", "DisposeImage"),
            ("CreateMatrix3", f"{rect}, {points}.as_ptr()", "DeleteMatrix"),
            ("CreateTexture2", f"img, wrap, {bounds}", "DeleteBrush"),
            ("CreateTextureIA", f"img, attrs, {bounds}", "DeleteBrush"),
            ("CreateLineBrush", f"&{points}[0], &{points}[1], color, WHITE, wrap", "DeleteBrush"),
            ("CreateLineBrushFromRect", f"{rect}, color, WHITE, gp::LinearGradientMode(0), wrap", "DeleteBrush"),
            ("CreateLineBrushFromRectWithAngle", f"{rect}, color, WHITE, 45.0, true, wrap", "DeleteBrush"),
            ("CreatePathGradient", f"{count}, wrap", "DeleteBrush"),
            ("CreatePath2", f"{points}.as_ptr(), types.as_ptr(), 4, fill", "DeletePath"),
            ("CreateRegionRect", rect, "DeleteRegion"),
        ):
            add("constructors", f"take!(Gdip{ctor}{suffix}, owned, {args});",
                f"must!(Gdip{destructor}, owned.cast());")

        for op, args in {
            "SetClipRect": f"g, {bounds}, replace",
            "TranslateClip": f"g, {xy}",
            "GetClipBounds": "g, &mut Default::default()",
            "GetVisibleClipBounds": "g, &mut Default::default()",
            "GetRegionBounds": "region, g, &mut Default::default()",
            "GetPathWorldBounds": "path, &mut Default::default(), m, pen",
            "IsVisiblePoint": f"g, {xy}, &mut visible",
            "IsVisibleRect": f"g, {bounds}, &mut visible",
            "IsVisiblePathPoint": f"path, {xy}, g, &mut visible",
            "IsOutlineVisiblePathPoint": f"path, {xy}, pen, g, &mut visible",
            "IsVisibleRegionPoint": f"region, {xy}, g, &mut visible",
            "IsVisibleRegionRect": f"region, {bounds}, g, &mut visible",
            "CombineRegionRect": f"region, {rect}, replace",
            "TranslateRegion": f"region, {xy}",
            "BeginContainer": f"g, {rect}, {rect}, pixel, &mut state",
        }.items():
            call("visibility", op + suffix, args)
        call("visibility", "EndContainer", "g, state")
        for op, args in (("TransformMatrixPoints", "m"), ("VectorTransformMatrixPoints", "m"),
                         ("TransformPoints", "g, gp::CoordinateSpace(2), gp::CoordinateSpace(0)")):
            add("visibility", f"let mut buffer = {points};")
            call("visibility", op + suffix, f"{args}, buffer.as_mut_ptr(), 4")

    for obj, target in (("World", "g"), ("Texture", "texture"), ("Line", "line"),
                        ("PathGradient", "gradient"), ("Pen", "pen")):
        for verb, args in {"Set": ", m", "Scale": ", 2.0, 2.0, order", "Translate": ", 2.0, 3.0, order",
                           "Rotate": ", 90.0, order", "Multiply": ", m, order",
                           "Get": ", scratch", "Reset": ""}.items():
            call("transforms", verb + obj + "Transform", target + args)

    for obj, target in (("Line", "line"), ("PathGradient", "gradient")):
        for verb, args in {"SetGammaCorrection": "true", "SetWrapMode": "wrap",
                           "SetLinearBlend": "0.5, 0.5", "SetSigmaBlend": "0.5, 1.0",
                           "SetBlend": "factors.as_ptr(), positions.as_ptr(), 3",
                           "GetBlendCount": "&mut n",
                           "GetBlend": "a.as_mut_ptr(), b.as_mut_ptr(), 3",
                           "SetPresetBlend": "colors.as_ptr(), positions.as_ptr(), 3",
                           "GetPresetBlendCount": "&mut n",
                           "GetPresetBlend": "c.as_mut_ptr(), b.as_mut_ptr(), 3"}.items():
            call("blends", verb[:3] + obj + verb[3:], f"{target}, {args}")
            if verb.endswith("Count"):
                add("blends", "assert_eq!(n, 3);")
        get("blends", target, " ".join(obj + attr for attr in ("GammaCorrection", "WrapMode", "Rect", "RectI")))

    for section, target, names in (
        ("image_info", "img", "ImageFlags ImageHorizontalResolution ImageVerticalResolution ImagePixelFormat ImageRawFormat ImageType ImagePaletteSize PropertyCount"),
        ("brush_info", "hatch", "HatchStyle HatchForegroundColor HatchBackgroundColor"),
        ("graphics_info", "g", "CompositingMode CompositingQuality InterpolationMode PageScale PageUnit PixelOffsetMode SmoothingMode TextContrast TextRenderingHint DpiX DpiY"),
        ("pen_info", "styled", "PenColor PenDashCap197819 PenDashOffset PenDashStyle PenEndCap PenFillType PenLineJoin PenMiterLimit PenMode PenStartCap PenUnit PenWidth"),
        ("arrow_info", "arrow", "AdjustableArrowCapFillState AdjustableArrowCapHeight AdjustableArrowCapMiddleInset AdjustableArrowCapWidth"),
        ("cap_info", "cap", "CustomLineCapBaseCap CustomLineCapBaseInset CustomLineCapStrokeJoin CustomLineCapType CustomLineCapWidthScale"),
        ("gradient_info", "gradient", "PathGradientCenterColor PathGradientCenterPoint PathGradientCenterPointI PathGradientPointCount"),
        ("font_info", "font", "FontSize FontStyle FontUnit"),
        ("format_info", "fmt", "StringFormatAlign StringFormatFlags StringFormatHotkeyPrefix StringFormatLineAlign StringFormatTrimming StringFormatMeasurableCharacterRangeCount StringFormatTabStopCount"),
    ):
        get(section, target, names)

    return {name: "\n".join(items) for name, items in sections.items()}
