# Classic OpenGL and GLU contracts

[The projection generator](projection.md) calls [the OpenGL rules](../scripts/projection_opengl.py)
only for uncovered free functions in `Win32_Graphics_OpenGL`. The rules recognize
a matching public Rust signature, a system ABI declaration in `opengl32.dll` or
`glu32.dll` and a direct call with unchanged argument order. The only accepted
cast is the generated `as _` on a mutable pointer. Every function with a return
guarantee also has an explicit expected signature. The binding audit checks the
complete set of matched signatures against the pinned crate.

## Domains and evidence

Use a conforming desktop [OpenGL 1.1](https://registry.khronos.org/OpenGL/specs/gl/glspec11.pdf)
context where required. The rules choose a restricted subset of valid classic
calls, with host pointers and no extension selectors. A selector outside this
subset may still be legal. Limits such as available auxiliary buffers, maximum
texture dimensions and matrix stack depth remain context dependent.

| Rule | Evidence and scope |
| --- | --- |
| Fixed vectors and matrices | The suffix and scalar pointer type determine element width. [glVertex3fv](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3fv) needs three floats. A rectangle has two separate pairs. Load and multiply matrices use sixteen elements. |
| Parameter-dependent output | [glGetLightfv](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetlightfv) and [glGetMaterialfv](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmaterialfv) distinguish scalars, triples and quadruples. The restricted state query table also distinguishes matrices, pairs and other vectors. |
| Counts, modes and strides | [glBegin](https://learn.microsoft.com/en-us/windows/win32/opengl/glbegin) supplies primitive selectors. [glDrawElements](https://learn.microsoft.com/en-us/windows/win32/opengl/gldrawelements) uses unsigned indices of one, two or four bytes. [glMap2f](https://learn.microsoft.com/en-us/windows/win32/opengl/glmap2f) uses two orders, two scalar strides and the target's component count. |
| GLU | [gluPwlCurve](https://learn.microsoft.com/en-us/windows/win32/opengl/glupwlcurve) uses two or three trim coordinates per point. Quadrics use conservative subdivision minima such as three slices for [gluCylinder](https://learn.microsoft.com/en-us/windows/win32/opengl/glucylinder). Renderer, tessellator and quadric arguments must be non-null. |

For a typed span, the caller must supply a non-null, suitably aligned address
with room in the address space for the indicated byte count. The expression
uses mathematical integers and permits the exclusive end to equal one past
the largest representable address. Counted arrays use a positive-count guard
where appropriate. Independently generated native pointer requirements can
still apply. These checks do **not** establish allocation size, provenance,
readability, writability, disjointness or lifetime. Variable-length output
such as evaluator coefficients and pixel map queries may check only the first
element. Pixel storage layout, client array bindings, callbacks and retained
pointers still need separate reasoning.

## Return guarantees

- [glIsTexture](https://learn.microsoft.com/en-us/windows/win32/opengl/glistexture)
  and [glIsList](https://learn.microsoft.com/en-us/windows/win32/opengl/glislist)
  return a GL Boolean and reject name zero. The existence of a resource
  with a nonzero name depends on context state.
- [glGenLists](https://learn.microsoft.com/en-us/windows/win32/opengl/glgenlists)
  returns zero for a zero range. A positive result starts a contiguous range
  representable in the unsigned name space. Zero is also possible on failure.
- [glIsEnabled](https://learn.microsoft.com/en-us/windows/win32/opengl/glisenabled)
  and [glAreTexturesResident](https://learn.microsoft.com/en-us/windows/win32/opengl/glaretexturesresident)
  give a Boolean range. Valid capabilities and live texture names are caller
  responsibilities. No contents are asserted for the residence array.
- [gluProject](https://learn.microsoft.com/en-us/windows/win32/opengl/gluproject)
  and [gluUnProject](https://learn.microsoft.com/en-us/windows/win32/opengl/gluunproject)
  take two 16-double matrices, four viewport integers and three separate
  scalar outputs. Both return a GL Boolean. Neither implies invertibility
  or a successful coordinate transform.

The caller must respect legal begin/end nesting, resource lifetimes, context
ownership and all remaining native API requirements. The rules leave floating
point behavior, rendering effects, stack and object transitions, extension
errors and WGL context management outside the model. Scalar setters accepting
the full Rust argument domain receive no extra restriction for coverage.

## Check the rules

Run the following command at the repository root with the locked crate cached.
Omit the environment variable to run only the portable fixtures.

```sh
WINDOWS_OPENGL_RS="$(python3 -c 'import runpy, pathlib; print(pathlib.Path(runpy.run_path("scripts/check-bindings.py")["packages"]()[0]["manifest_path"]).parent / "src/Windows/Win32/Graphics/OpenGL/mod.rs")')" \
  python3 -B -m unittest discover -s scripts -p 'test_projection_opengl.py'
```
