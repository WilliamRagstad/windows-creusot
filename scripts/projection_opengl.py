"""Classic OpenGL/GLU argument domains for direct windows-rs imports.

See docs/projection-opengl.md. No raw pointer is dereferenced. Restrict
client arrays to host storage and selector sets to the documented subset.
"""
import re

WIDTH = {"u8": 1, "i8": 1, "u16": 2, "i16": 2, "i32": 4, "u32": 4, "f32": 4, "f64": 8}
SUFFIX = dict(b="i8", ub="u8", s="i16", us="u16", i="i32", ui="u32", f="f32", d="f64")
FACE = "FRONT BACK FRONT_AND_BACK"
TEX = "TEXTURE_1D TEXTURE_2D"
PRIMITIVES = "POINTS LINES LINE_LOOP LINE_STRIP TRIANGLES TRIANGLE_STRIP TRIANGLE_FAN QUADS QUAD_STRIP POLYGON"
TYPES = "BYTE UNSIGNED_BYTE SHORT UNSIGNED_SHORT INT UNSIGNED_INT FLOAT"
FORMATS = "COLOR_INDEX RED GREEN BLUE ALPHA RGB RGBA LUMINANCE LUMINANCE_ALPHA"
MAPS = "COLOR_4 INDEX NORMAL TEXTURE_COORD_1 TEXTURE_COORD_2 TEXTURE_COORD_3 TEXTURE_COORD_4 VERTEX_3 VERTEX_4"
ARRAYS = "VERTEX_ARRAY NORMAL_ARRAY COLOR_ARRAY INDEX_ARRAY TEXTURE_COORD_ARRAY EDGE_FLAG_ARRAY"
BUFFERS = "FRONT_LEFT FRONT_RIGHT BACK_LEFT BACK_RIGHT FRONT BACK LEFT RIGHT AUX0 AUX1 AUX2 AUX3"
BOOLEAN = "result@ == GL_FALSE@ || result@ == GL_TRUE@"


# Tighten the match on every wrapper for which the rule promises a result.
PROJECT = ("modelmatrix: *const f64, projmatrix: *const f64, viewport: *const i32, ")
RESULT_SIGNATURES = {
    "glAreTexturesResident": ("n: i32, textures: *const u32, residences: *mut u8", "u8"),
    "glGenLists": ("range: i32", "u32"),
    "glIsEnabled": ("cap: u32", "u8"),
    "glIsList": ("list: u32", "u8"),
    "glIsTexture": ("texture: u32", "u8"),
    "gluProject": ("objx: f64, objy: f64, objz: f64, " + PROJECT +
                   "winx: *mut f64, winy: *mut f64, winz: *mut f64", "i32"),
    "gluUnProject": ("winx: f64, winy: f64, winz: f64, " + PROJECT +
                     "objx: *mut f64, objy: *mut f64, objz: *mut f64", "i32"),
}


def select(arg, words, prefix="GL_"):
    return " || ".join(f"{arg}@ == {prefix}{s}@" for s in words.split())


def span(arg, cells, width, alignment=None):
    """The one-past byte address may equal 2^pointer_width."""
    align = width if alignment is None else alignment
    terms = [f"!{arg}.is_null_logic()"]
    if align != 1:
        terms.append(f"{arg}.addr_logic()@ % {align} == 0")
    terms.append(f"{arg}.addr_logic()@ + ({cells}) * {width} <= usize::MAX@ + 1")
    return " && ".join(terms)


def direct(signature, body):
    """Recognize only a direct, unmodified GL or GLU call with matching ABI."""
    sig = " ".join(signature.split())
    m = re.fullmatch(r"unsafe fn (gl\w+)\(([^()]*)\)(?: -> (.+))?", sig)
    if not m:
        return None
    name, args, result = m.groups()
    if name in RESULT_SIGNATURES and RESULT_SIGNATURES[name] != (args, result):
        return None
    dll = "glu32" if name.startswith("glu") else "opengl32"
    params = {}
    actual = []
    for arg in args.split(", ") if args else []:
        key, sep, ty = arg.partition(": ")
        if not sep or key in params:
            return None
        params[key] = ty
        actual.append(key + (" as _" if ty.startswith("*mut ") else ""))
    decl = sig.removeprefix("unsafe ")
    expected = (f'windows_core::link!("{dll}.dll" "system" {decl}); '
                f'unsafe {{ {name}({", ".join(actual)}) }}')
    if " ".join(body.split()).replace(" : ", ": ") != expected:
        return None
    return name, params, result


def clauses(signature, body):
    matched = direct(signature, body)
    if not matched:
        return [], []
    name, params, result = matched
    pre, post = [], []
    add = pre.append

    def choice(key, words, prefix="GL_"):
        add(select(key, words, prefix))

    def fixed(arg, cells):
        width = WIDTH[params[arg].split()[-1]]
        add(span(arg, cells, width))

    def counted(arg, count, width):
        add(f"{count}@ > 0 ==> ({span(arg, count + '@', width)})")

    def varying(arg, selector, groups):
        choice(selector, " ".join(groups.values()))
        width = WIDTH[params[arg].split()[-1]]
        for length, values in groups.items():
            add(f"({select(selector, values)}) ==> ({span(arg, length, width)})")

    vector = re.fullmatch(r"gl(Color[34]|Normal3|RasterPos[234]|Vertex[234]|TexCoord[1234]|EvalCoord[12]|Index|Rect)(u?[bis]|[fd])v", name)
    if vector:
        kind, suffix = vector.groups()
        keys = (["v1", "v2"] if kind == "Rect" else ["c"] if kind == "Index" else
                ["u"] if kind.startswith("Eval") else ["v"])
        if result or params != {k: "*const " + SUFFIX[suffix] for k in keys}:
            return [], []
        for arg in keys:
            fixed(arg, {"Rect": 2, "Index": 1}.get(kind, kind[-1]))
    elif name in {"glLoadMatrixf", "glLoadMatrixd", "glMultMatrixf", "glMultMatrixd"}:
        fixed("m", 16)
    elif name == "glEdgeFlagv":
        fixed("flag", 1)
    elif name in {"glClipPlane", "glGetClipPlane"}:
        add("GL_CLIP_PLANE0@ <= plane@ && plane@ <= GL_CLIP_PLANE5@")
        fixed("equation", 4)
    elif name in {"glEdgeFlag", "glDepthMask", "glColorMask"}:
        for arg in params:
            choice(arg, "FALSE TRUE")
    elif name in {"glBegin", "glDrawArrays", "glDrawElements"}:
        choice("mode", PRIMITIVES)
        if name == "glDrawArrays":
            add("first@ >= 0 && count@ >= 0 && first@ + count@ <= i32::MAX@ + 1")
        if name == "glDrawElements":
            add("count@ >= 0")
            choice("r#type", "UNSIGNED_BYTE UNSIGNED_SHORT UNSIGNED_INT")
            for width, t in [(1, "UNSIGNED_BYTE"), (2, "UNSIGNED_SHORT"), (4, "UNSIGNED_INT")]:
                add(f"r#type@ == GL_{t}@ && count@ > 0 ==> ({span('indices', 'count@', width)})")
    elif name == "glCallLists":
        add("n@ >= 0")
        choice("r#type", TYPES + " 2_BYTES 3_BYTES 4_BYTES")
        for t, w in [("BYTE UNSIGNED_BYTE", 1), ("SHORT UNSIGNED_SHORT", 2),
                     ("INT UNSIGNED_INT FLOAT", 4), ("2_BYTES", 2), ("3_BYTES", 3), ("4_BYTES", 4)]:
            check = span("lists", "n@", w, 1 if "_BYTES" in t else w)
            add(f"({select('r#type', t)}) && n@ > 0 ==> ({check})")
    elif name in {"glGenTextures", "glDeleteTextures", "glAreTexturesResident", "glPrioritizeTextures"}:
        add("n@ >= 0")
        counted("textures", "n", 4)
        if name == "glPrioritizeTextures":
            counted("priorities", "n", 4)
        if name == "glAreTexturesResident":
            counted("residences", "n", 1)
            post.append(BOOLEAN)
    elif name in {"glSelectBuffer", "glFeedbackBuffer"}:
        add("size@ >= 0")
        counted("buffer", "size", 4)
        if name == "glFeedbackBuffer":
            choice("r#type", "2D 3D 3D_COLOR 3D_COLOR_TEXTURE 4D_COLOR_TEXTURE")
    elif name in {"glGenLists", "glDeleteLists"}:
        add("range@ >= 0")
        if name == "glGenLists":
            post += ["range@ == 0 ==> result@ == 0", "result@ > 0 ==> result@ + range@ <= u32::MAX@ + 1"]
        else:
            add("list@ + range@ <= u32::MAX@ + 1")
    elif name == "glNewList":
        add("list@ != 0")
        choice("mode", "COMPILE COMPILE_AND_EXECUTE")
    elif name in {"glIsList", "glIsTexture", "glIsEnabled"}:
        post.append(BOOLEAN)
        if name == "glIsTexture":
            post.append("texture@ == 0 ==> result@ == GL_FALSE@")
        if name == "glIsList":
            post.append("list@ == 0 ==> result@ == GL_FALSE@")
    elif name in {"glEnable", "glDisable"}:
        choice("cap", "ALPHA_TEST AUTO_NORMAL BLEND COLOR_MATERIAL CULL_FACE DEPTH_TEST DITHER FOG "
               "LIGHTING LINE_SMOOTH LINE_STIPPLE NORMALIZE POINT_SMOOTH POLYGON_SMOOTH "
               "POLYGON_STIPPLE SCISSOR_TEST STENCIL_TEST TEXTURE_1D TEXTURE_2D "
               "TEXTURE_GEN_S TEXTURE_GEN_T TEXTURE_GEN_R TEXTURE_GEN_Q "
               "POLYGON_OFFSET_POINT POLYGON_OFFSET_LINE POLYGON_OFFSET_FILL "
               "LIGHT0 LIGHT1 LIGHT2 LIGHT3 LIGHT4 LIGHT5 LIGHT6 LIGHT7 "
               "CLIP_PLANE0 CLIP_PLANE1 CLIP_PLANE2 CLIP_PLANE3 CLIP_PLANE4 CLIP_PLANE5")
    elif name in {"glEnableClientState", "glDisableClientState"}:
        choice("array", ARRAYS)
    elif name in {"glVertexPointer", "glTexCoordPointer", "glColorPointer", "glIndexPointer",
                  "glNormalPointer", "glEdgeFlagPointer", "glInterleavedArrays"}:
        add("stride@ >= 0")
        if "size" in params:
            minimum = {"glVertexPointer": 2, "glTexCoordPointer": 1, "glColorPointer": 3}[name]
            add(f"{minimum} <= size@ && size@ <= 4")
        if "r#type" in params:
            allowed = {"glNormalPointer": "BYTE SHORT INT FLOAT DOUBLE", "glColorPointer": TYPES + " DOUBLE",
                       "glIndexPointer": "UNSIGNED_BYTE SHORT INT FLOAT DOUBLE"}
            choice("r#type", allowed.get(name, "SHORT INT FLOAT DOUBLE"))
        if "format" in params:
            choice("format", "V2F V3F C4UB_V2F C4UB_V3F C3F_V3F N3F_V3F C4F_N3F_V3F "
                   "T2F_V3F T4F_V4F T2F_C4UB_V3F T2F_C3F_V3F T2F_N3F_V3F T2F_C4F_N3F_V3F T4F_C4F_N3F_V4F")
    elif name == "glGetPointerv":
        choice("pname", " ".join(k + "_POINTER" for k in ARRAYS.split()) + " FEEDBACK_BUFFER_POINTER SELECTION_BUFFER_POINTER")
        add(span("params", 1, "(usize::BITS@ / 8)"))
    elif name in {"glAlphaFunc", "glDepthFunc", "glStencilFunc"}:
        choice("func", "NEVER LESS EQUAL LEQUAL GREATER NOTEQUAL GEQUAL ALWAYS")
    elif name == "glStencilOp":
        for key in ["fail", "zfail", "zpass"]:
            choice(key, "KEEP ZERO REPLACE INCR DECR INVERT")
    elif name == "glClear":
        # Bits 8, 9, 10 and 14.
        add("mask@ % 256 == 0 && mask@ % 16384 < 2048 && mask@ < 32768")
    elif name == "glBlendFunc":
        common = "ZERO ONE SRC_ALPHA ONE_MINUS_SRC_ALPHA DST_ALPHA ONE_MINUS_DST_ALPHA "
        choice("sfactor", common + "DST_COLOR ONE_MINUS_DST_COLOR SRC_ALPHA_SATURATE")
        choice("dfactor", common + "SRC_COLOR ONE_MINUS_SRC_COLOR")
    elif name in {"glViewport", "glScissor", "glBitmap", "glCopyPixels", "glDrawPixels", "glReadPixels"}:
        add("width@ >= 0 && height@ >= 0")
        if name == "glCopyPixels":
            choice("r#type", "COLOR DEPTH STENCIL")
        if "format" in params:
            choice("format", FORMATS + " STENCIL_INDEX DEPTH_COMPONENT")
            choice("r#type", TYPES + " BITMAP")
            add("r#type@ == GL_BITMAP@ ==> (format@ == GL_COLOR_INDEX@ || format@ == GL_STENCIL_INDEX@)")
    elif re.fullmatch(r"gl(?:Get)?(?:Light|Material|LightModel|Fog)[fi]v?", name):
        if "Material" in name:
            choice("face", "FRONT BACK" if "Get" in name else FACE)
            groups = {1: "SHININESS", 3: "COLOR_INDEXES", 4: "AMBIENT DIFFUSE SPECULAR EMISSION"}
            if "Get" not in name:
                groups[4] += " AMBIENT_AND_DIFFUSE"
        elif "LightModel" in name:
            groups = {1: "LIGHT_MODEL_LOCAL_VIEWER LIGHT_MODEL_TWO_SIDE", 4: "LIGHT_MODEL_AMBIENT"}
        elif "Light" in name:
            add("GL_LIGHT0@ <= light@ && light@ <= GL_LIGHT7@")
            groups = {1: "SPOT_EXPONENT SPOT_CUTOFF CONSTANT_ATTENUATION LINEAR_ATTENUATION QUADRATIC_ATTENUATION",
                      3: "SPOT_DIRECTION", 4: "AMBIENT DIFFUSE SPECULAR POSITION"}
        else:
            groups = {1: "FOG_INDEX FOG_DENSITY FOG_START FOG_END FOG_MODE", 4: "FOG_COLOR"}
        if "params" in params:
            varying("params", "pname", groups)
        else:
            choice("pname", groups[1])
            if name == "glMateriali":
                add("0 <= param2@ && param2@ <= 128")
    elif re.fullmatch(r"gl(?:Get)?Tex(?:Env|Gen|Parameter)[dif]v?", name):
        if "TexEnv" in name:
            choice("target", "TEXTURE_ENV")
            groups = {1: "TEXTURE_ENV_MODE", 4: "TEXTURE_ENV_COLOR"}
        elif "TexGen" in name:
            choice("coord", "S T R Q")
            groups = {1: "TEXTURE_GEN_MODE", 4: "OBJECT_PLANE EYE_PLANE"}
        else:
            choice("target", TEX)
            groups = {1: "TEXTURE_MAG_FILTER TEXTURE_MIN_FILTER TEXTURE_WRAP_S TEXTURE_WRAP_T TEXTURE_PRIORITY",
                      4: "TEXTURE_BORDER_COLOR"}
            if "Get" in name:
                groups[1] += " TEXTURE_RESIDENT"
        if "params" in params:
            varying("params", "pname", groups)
        else:
            choice("pname", groups[1])
    elif name in {"glGetTexLevelParameterfv", "glGetTexLevelParameteriv"}:
        choice("target", TEX + " PROXY_TEXTURE_1D PROXY_TEXTURE_2D")
        add("level@ >= 0")
        choice("pname", "TEXTURE_WIDTH TEXTURE_HEIGHT TEXTURE_INTERNAL_FORMAT TEXTURE_BORDER "
               "TEXTURE_RED_SIZE TEXTURE_GREEN_SIZE TEXTURE_BLUE_SIZE TEXTURE_ALPHA_SIZE "
               "TEXTURE_LUMINANCE_SIZE TEXTURE_INTENSITY_SIZE")
        fixed("params", 1)
    elif re.fullmatch(r"gl(?:Copy)?Tex(?:Sub)?Image[12]D", name) or name == "glGetTexImage":
        if name == "glGetTexImage":
            choice("target", TEX)
        else:
            target = "TEXTURE_" + name[-2:]
            choice("target", target + (" PROXY_" + target if name in {"glTexImage1D", "glTexImage2D"} else ""))
        add("level@ >= 0")
        if "border" in params:
            add("border@ == 0 || border@ == 1")
        for axis in ["width", "height"]:
            if axis in params:
                add(axis + ("@ >= 2 * border@" if "border" in params else "@ >= 0"))
        if "format" in params:
            choice("format", FORMATS)
            choice("r#type", TYPES)
    elif name in {"glGetBooleanv", "glGetIntegerv", "glGetDoublev", "glGetFloatv"}:
        varying("params", "pname", {
            1: "MATRIX_MODE MAX_LIGHTS MAX_CLIP_PLANES MAX_TEXTURE_SIZE PACK_ALIGNMENT UNPACK_ALIGNMENT "
               "DEPTH_FUNC SHADE_MODEL CURRENT_INDEX LINE_WIDTH POINT_SIZE",
            2: "DEPTH_RANGE MAX_VIEWPORT_DIMS LINE_WIDTH_RANGE POINT_SIZE_RANGE POLYGON_MODE",
            3: "CURRENT_NORMAL",
            4: "CURRENT_COLOR CURRENT_TEXTURE_COORDS VIEWPORT SCISSOR_BOX COLOR_CLEAR_VALUE FOG_COLOR",
            16: "MODELVIEW_MATRIX PROJECTION_MATRIX TEXTURE_MATRIX"})
    elif name in {"glPixelStorei", "glPixelStoref"}:
        choice("pname", " ".join(f"{prefix}_{s}" for prefix in ("PACK", "UNPACK")
                                 for s in "SWAP_BYTES LSB_FIRST ROW_LENGTH SKIP_PIXELS SKIP_ROWS ALIGNMENT".split()))
        if name.endswith("i"):
            add("param1@ >= 0")
            add("(pname@ == GL_PACK_ALIGNMENT@ || pname@ == GL_UNPACK_ALIGNMENT@) ==> "
                "(param1@ == 1 || param1@ == 2 || param1@ == 4 || param1@ == 8)")
    elif re.fullmatch(r"gl(?:Get)?PixelMap(?:f|ui|us)v", name):
        choice("map", " ".join("PIXEL_MAP_" + k for k in
                              "I_TO_I S_TO_S I_TO_R I_TO_G I_TO_B I_TO_A R_TO_R G_TO_G B_TO_B A_TO_A".split()))
        if "mapsize" in params:
            add("mapsize@ > 0")
            counted("values", "mapsize", WIDTH[params["values"].split()[-1]])
        else:
            fixed("values", 1)
    elif name in {"glMap1f", "glMap1d", "glMap2f", "glMap2d"}:
        dim = name[5]
        for prefix in ([""] if dim == "1" else ["u", "v"]):
            add(f"{prefix}order@ > 0")
        choice("target", MAPS, f"GL_MAP{dim}_")
        for cells, terms in [(1, "INDEX TEXTURE_COORD_1"), (2, "TEXTURE_COORD_2"),
                             (3, "NORMAL VERTEX_3 TEXTURE_COORD_3"), (4, "COLOR_4 VERTEX_4 TEXTURE_COORD_4")]:
            cond = select("target", terms, f"GL_MAP{dim}_")
            width = WIDTH[params["points"].split()[-1]]
            if dim == "1":
                size = f"(order@ - 1) * stride@ + {cells}"
                check = f"stride@ >= {cells}"
            else:
                size = f"(uorder@ - 1) * ustride@ + (vorder@ - 1) * vstride@ + {cells}"
                check = f"ustride@ >= {cells} && vstride@ >= {cells}"
            add(f"({cond}) ==> ({check} && {span('points', size, width)})")
    elif name in {"glGetMapiv", "glGetMapfv", "glGetMapdv"}:
        choice("target", " ".join(f"MAP{d}_{k}" for d in [1, 2] for k in MAPS.split()))
        choice("query", "COEFF ORDER DOMAIN")
        fixed("v", 1)
    elif name in {"glMapGrid1f", "glMapGrid1d", "glMapGrid2f", "glMapGrid2d"}:
        add("un@ > 0")
        if "vn" in params:
            add("vn@ > 0")
    elif name in {"glGetPolygonStipple", "glPolygonStipple"}:
        add("!mask.is_null_logic()")
    elif name == "glHint":
        choice("target", "FOG_HINT LINE_SMOOTH_HINT PERSPECTIVE_CORRECTION_HINT POINT_SMOOTH_HINT POLYGON_SMOOTH_HINT")
        choice("mode", "FASTEST NICEST DONT_CARE")
    elif name == "glPolygonMode":
        choice("face", FACE)
        choice("mode", "POINT LINE FILL")
    elif name == "glColorMaterial":
        choice("face", FACE)
        choice("mode", "AMBIENT DIFFUSE AMBIENT_AND_DIFFUSE SPECULAR EMISSION")
    elif name == "glLineStipple":
        add("1 <= factor@ && factor@ <= 256")
    elif name == "glArrayElement":
        add("i@ >= 0")
    elif name == "glPushAttrib":
        add("mask@ <= GL_ALL_ATTRIB_BITS@")
    elif name == "glPushClientAttrib":
        add("mask@ <= 3 || mask@ == GL_CLIENT_ALL_ATTRIB_BITS@")
    elif name == "glLogicOp":
        add("GL_CLEAR@ <= opcode@ && opcode@ <= GL_SET@")
    elif name in {"glPixelTransferi", "glPixelTransferf"}:
        choice("pname", "MAP_COLOR MAP_STENCIL INDEX_SHIFT INDEX_OFFSET RED_SCALE RED_BIAS GREEN_SCALE "
               "GREEN_BIAS BLUE_SCALE BLUE_BIAS ALPHA_SCALE ALPHA_BIAS DEPTH_SCALE DEPTH_BIAS")
    elif name.startswith("glu"):
        utility(name, params, pre, post)
    else:
        selectors = {
            "glAccum": ("op", "ACCUM LOAD RETURN MULT ADD"),
            "glBindTexture": ("target", TEX),
            "glCullFace": ("mode", FACE),
            "glDrawBuffer": ("mode", BUFFERS + " NONE FRONT_AND_BACK"),
            "glEvalMesh1": ("mode", "POINT LINE"),
            "glEvalMesh2": ("mode", "POINT LINE FILL"),
            "glFrontFace": ("mode", "CW CCW"),
            "glGetString": ("name", "VENDOR RENDERER VERSION EXTENSIONS"),
            "glMatrixMode": ("mode", "MODELVIEW PROJECTION TEXTURE"),
            "glReadBuffer": ("mode", BUFFERS),
            "glRenderMode": ("mode", "RENDER SELECT FEEDBACK"),
            "glShadeModel": ("mode", "FLAT SMOOTH"),
        }
        if name in selectors:
            choice(*selectors[name])
    return pre, post


def utility(name, params, pre, post):
    for arg, ty in params.items():
        if ty in {"*mut GLUtesselator", "*mut GLUquadric", "*mut GLUnurbs"}:
            pre.append(f"!{arg}.is_null_logic()")
    if name in {"gluProject", "gluUnProject", "gluLoadSamplingMatrices", "gluPickMatrix"}:
        pre.append(span("viewport", 4, 4))
        if "modelmatrix" in params:
            width = 4 if name == "gluLoadSamplingMatrices" else 8
            for key in ["modelmatrix", "projmatrix"]:
                pre.append(span(key, 16, width))
        if name in {"gluProject", "gluUnProject"}:
            prefix = "win" if name == "gluProject" else "obj"
            for axis in "xyz":
                pre.append(span(prefix + axis, 1, 8))
            post.append(BOOLEAN)
    elif name == "gluTessVertex":
        pre.append(span("coords", 3, 8))
    elif name in {"gluNurbsProperty", "gluGetNurbsProperty"}:
        pre.append(select("property", "AUTO_LOAD_MATRIX CULLING DISPLAY_MODE SAMPLING_METHOD "
                          "SAMPLING_TOLERANCE PARAMETRIC_TOLERANCE U_STEP V_STEP", "GLU_"))
        if "Get" in name:
            pre.append(span("value", 1, 4))
    elif name in {"gluTessProperty", "gluGetTessProperty"}:
        pre.append(select("which", "TESS_WINDING_RULE TESS_BOUNDARY_ONLY TESS_TOLERANCE", "GLU_"))
        if "Get" in name:
            pre.append(span("value", 1, 8))
    elif name in {"gluSphere", "gluDisk", "gluPartialDisk", "gluCylinder"}:
        pre.append("slices@ >= 3")
        pre.append("stacks@ >= 1" if "stacks" in params else "loops@ >= 1")
    elif name == "gluPwlCurve":
        pre.append("count@ >= 2")
        pre.append(select("r#type", "MAP1_TRIM_2 MAP1_TRIM_3", "GLU_"))
        for size in (2, 3):
            extent = span("array", f"(count@ - 1) * stride@ + {size}", 4)
            pre.append(f"r#type@ == GLU_MAP1_TRIM_{size}@ ==> (stride@ >= {size} && {extent})")
    elif name in {"gluNurbsCurve", "gluNurbsSurface"}:
        for axis in ([""] if name.endswith("Curve") else ["s", "t"]):
            count = f"{axis}knot_count" if axis else "nknots"
            stride = f"{axis}_stride" if axis else "stride"
            pre.append(f"{stride}@ > 0 && {axis}order@ >= 2 && {count}@ >= 2 * {axis}order@")
            pre.append(span(axis + "knot", count + "@", 4))
        pre.append(span("ctlarray", 1, 4))
    elif name in {"gluBuild1DMipmaps", "gluBuild2DMipmaps", "gluScaleImage"}:
        pre.append(select("format", FORMATS))
        if name == "gluScaleImage":
            for suffix in ("in", "out"):
                pre.append(f"width{suffix}@ > 0 && height{suffix}@ > 0")
                pre.append(select("type" + suffix, TYPES))
                pre.append(f"!data{suffix}.is_null_logic()")
        else:
            pre.append(select("target", "TEXTURE_1D" if "1D" in name else "TEXTURE_2D"))
            pre.append(select("r#type", TYPES))
            pre.extend(["1 <= components@ && components@ <= 4", "width@ > 0", "!data.is_null_logic()"])
            if "height" in params:
                pre.append("height@ > 0")
    else:
        selectors = {
            "gluQuadricDrawStyle": ("drawstyle", "POINT LINE FILL SILHOUETTE"),
            "gluQuadricNormals": ("normals", "SMOOTH FLAT NONE"),
            "gluQuadricOrientation": ("orientation", "INSIDE OUTSIDE"),
            "gluQuadricTexture": ("texturecoords", "TRUE FALSE"),
            "gluGetString": ("name", "VERSION EXTENSIONS"),
            "gluNurbsCallback": ("which", "ERROR"),
            "gluQuadricCallback": ("which", "ERROR"),
            "gluTessCallback": ("which", " ".join("TESS_" + k + suffix for k in
                                 "BEGIN END VERTEX EDGE_FLAG ERROR COMBINE".split() for suffix in ["", "_DATA"])),
            "gluNextContour": ("r#type", "CW CCW INTERIOR EXTERIOR UNKNOWN"),
        }
        if name in selectors:
            pre.append(select(*selectors[name], "GLU_"))
