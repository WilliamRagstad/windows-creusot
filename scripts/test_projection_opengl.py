"""Portable controls and a pinned binding audit for the classic GL rules."""

from hashlib import sha256
import os
from pathlib import Path
import re
import unittest

import projection_opengl as gl


def wrapper(name, params, args, result=""):
    dll = "glu32" if name.startswith("glu") else "opengl32"
    sig = f"fn {name}({params})" + (f" -> {result}" if result else "")
    return ("unsafe " + sig, f'windows_core::link!("{dll}.dll" "system" {sig});\n'
            f'    unsafe {{ {name}({args}) }}')


class OpenGLTests(unittest.TestCase):
    def test_direct_and_exact(self):
        sig, body = wrapper("glIsTexture", "texture: u32", "texture", "u8")
        self.assertEqual(gl.clauses(sig, body), ([], [gl.BOOLEAN, "texture@ == 0 ==> result@ == GL_FALSE@"]))
        for old, new in (("opengl32.dll", "custom.dll"), ('"system"', '"C"'), ("texture: u32", "texture: u16"),
                         ("glIsTexture(texture)", "glIsTexture(0)"), ("glIsTexture", "other")):
            self.assertEqual(gl.clauses(sig, body.replace(old, new)), ([], []))
        self.assertEqual(gl.clauses(sig.replace("u8", "u32"), body.replace("u8", "u32")), ([], []))
        self.assertEqual(gl.clauses(*wrapper("glGetError", "", "", "u32")), ([], []))

    def test_vectors(self):
        for name, ty, count, width in [("glVertex3fv", "f32", 3, 4), ("glColor4ubv", "u8", 4, 1),
                                       ("glTexCoord2sv", "i16", 2, 2), ("glRasterPos4dv", "f64", 4, 8)]:
            p, q = gl.clauses(*wrapper(name, f"v: *const {ty}", "v"))
            self.assertEqual(p, [gl.span("v", count, width)])
            self.assertFalse(q)
        self.assertEqual(gl.clauses(*wrapper("glVertex3fv", "v: *const f64", "v")), ([], []))
        p, _ = gl.clauses(*wrapper("glRectdv", "v1: *const f64, v2: *const f64", "v1, v2"))
        self.assertEqual(p, [gl.span("v1", 2, 8), gl.span("v2", 2, 8)])

    def test_light_and_draw_sizes(self):
        p, _ = gl.clauses(*wrapper("glGetLightfv", "light: u32, pname: u32, params: *mut f32",
                                  "light, pname, params as _"))
        for key, n in [("GL_SPOT_DIRECTION", 3), ("GL_POSITION", 4), ("GL_SPOT_EXPONENT", 1)]:
            self.assertTrue(any(key in line and f"+ ({n}) * 4" in line for line in p))
        p, _ = gl.clauses(*wrapper("glDrawElements",
                                  "mode: u32, count: i32, r#type: u32, indices: *const core::ffi::c_void",
                                  "mode, count, r#type, indices"))
        self.assertIn("count@ >= 0", p)
        for key, width in [("BYTE", 1), ("SHORT", 2), ("INT", 4)]:
            self.assertIn(f"r#type@ == GL_UNSIGNED_{key}@ && count@ > 0 ==> "
                          f"({gl.span('indices', 'count@', width)})", p)

    def test_clear_mask(self):
        p, _ = gl.clauses(*wrapper("glClear", "mask: u32", "mask"))
        self.assertEqual(p, ["mask@ % 256 == 0 && mask@ % 16384 < 2048 && mask@ < 32768"])
        for mask in range(65536):
            self.assertEqual(mask % 256 == 0 and mask % 16384 < 2048 and mask < 32768,
                             mask & ~0x4700 == 0)

    def test_display_lists(self):
        p, q = gl.clauses(*wrapper("glGenLists", "range: i32", "range", "u32"))
        self.assertEqual(p, ["range@ >= 0"])
        self.assertEqual(q, ["range@ == 0 ==> result@ == 0", "result@ > 0 ==> result@ + range@ <= u32::MAX@ + 1"])

    def test_glu(self):
        p, q = gl.clauses(*wrapper("gluProject", gl.RESULT_SIGNATURES["gluProject"][0],
                                  "objx, objy, objz, modelmatrix, projmatrix, viewport, winx as _, winy as _, winz as _",
                                  "i32"))
        self.assertEqual(p, [gl.span("viewport", 4, 4), gl.span("modelmatrix", 16, 8),
                             gl.span("projmatrix", 16, 8), *(gl.span("win" + k, 1, 8) for k in "xyz")])
        self.assertEqual(q, [gl.BOOLEAN])


@unittest.skipUnless(os.getenv("WINDOWS_OPENGL_RS"), "set WINDOWS_OPENGL_RS for the locked binding audit")
class PinnedBindings(unittest.TestCase):
    def test_locked_declarations(self):
        from projection import FUNC
        source = Path(os.environ["WINDOWS_OPENGL_RS"]).read_text(encoding="utf-8")
        constants = set(re.findall(r"^pub const (GLU?_\w+):", source, re.M))
        signatures, results = [], set()
        for m in FUNC.finditer(source):
            if m["i"]:
                continue
            pre, post = gl.clauses(m["sig"], m["body"])
            if not pre and not post:
                continue
            name, params, _ = gl.direct(m["sig"], m["body"])
            signatures.append(" ".join(m["sig"].split()))
            if post:
                results.add(name)
            lines = " ".join(pre + post)
            self.assertFalse(set(re.findall(r"\b(GLU?_\w+)@", lines)) - constants, name)
            refs = set(re.findall(r"(?<![:.])\b((?:r#)?[a-z]\w*)(?=@|\.)", lines))
            self.assertFalse(refs - set(params) - {"result"}, name)
        self.assertEqual(results, set(gl.RESULT_SIGNATURES))
        self.assertEqual(len(signatures), 267)
        self.assertEqual(sha256("\n".join(sorted(signatures)).encode()).hexdigest(),
                         "dcfd23400e84ff2a694b6950a62864a5a3247403e480dc8b3e607244ed5cbb1c")


if __name__ == "__main__":
    unittest.main()
