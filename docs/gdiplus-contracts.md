# GDI+ native contracts

The `proof-win32-gdiplus` feature selects 624 of the 629 native free
functions projected in `Win32::Graphics::GdiPlus` by windows 0.101.0.
These cover all 623 functions returning `Status` and the optional-buffer
`GdipEmfToWmfBits` conversion. The remaining imports are `GdipAlloc`,
`GdipFree`, `GdipCreateHalftonePalette`, `GdiplusShutdown`, and
`GdiplusNotificationUnhook`.

## Contract boundaries

The [pinned SDK](https://github.com/microsoft/win32metadata/tree/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um)
defines the success test in `gdiplustypes.h`. The generator checks every
[Status](https://learn.microsoft.com/windows/win32/api/gdiplustypes/ne-gdiplustypes-status)
name and value against the locked binding. It compares 617 projected
declarations in `gdiplusflat.h`, five in `gdipluseffects.h` and startup
in `gdiplusinit.h`. Success is zero. Failure can include any of the other
21 codes. No general promise of success follows from valid inputs.

Caller obligations describe a documented subset of accepted inputs.
These include concrete pixel formats, flag bits and selectors, geometry
cardinalities, representable byte spans and required release arguments.
The code distinguishes input requirements from non-null implications
conditional on success. A null result slot can still be unsafe to pass.
An implication about a pointer confers no allocation, lifetime, alignment
or read/write authority. The model never reads arbitrary pointees or
assigns output values to them. Generic Param inputs retain their original
bounds. The projection hides their native pointer values.

| Area | Scope and evidence |
| --- | --- |
| Geometry | [Connected Béziers](https://learn.microsoft.com/windows/win32/api/gdipluspath/nf-gdipluspath-graphicspath-addbeziers%28constpointf_int%29) take four points then three per segment. [Warp](https://learn.microsoft.com/windows/win32/api/gdipluspath/nf-gdipluspath-graphicspath-warp) accepts three or four. [Image placement](https://learn.microsoft.com/windows/win32/api/gdiplusgraphics/nf-gdiplusgraphics-graphics-drawimage%28image_constpointf_int%29) uses three. [Compound pens](https://learn.microsoft.com/windows/win32/api/gdipluspen/nf-gdipluspen-pen-setcompoundarray) need pairs. |
| Bitmaps | [LockBits](https://learn.microsoft.com/windows/win32/api/gdiplusheaders/nf-gdiplusheaders-bitmap-lockbits) keeps the optional rectangle distinct from the descriptor. [UnlockBits](https://learn.microsoft.com/windows/win32/api/gdiplusheaders/nf-gdiplusheaders-bitmap-unlockbits) consumes a successful lock on the same bitmap generation. The client supplies snapshots and a descriptor permission. Signed scan-line offsets support both orientations. |
| Histograms | [Format-dependent channels](https://learn.microsoft.com/windows/win32/api/gdiplusheaders/nf-gdiplusheaders-bitmap-gethistogram) override a naive reading of the four SDK output annotations. Every used channel has 256 UINT entries. Unused channels are null. |
| Color and codecs | Reserved adjustment selectors and the [clamp parameter](https://learn.microsoft.com/windows/win32/api/gdiplusimageattributes/nf-gdiplusimageattributes-imageattributes-setwrapmode) are excluded. The minimum byte count of the codec table follows from two GUIDs, four UINTs and seven pointers per descriptor. String and signature storage can increase that count. |
| Text | [Driver text](https://learn.microsoft.com/windows/win32/api/gdiplusgraphics/nf-gdiplusgraphics-graphics-drawdriverstring) accounts for realized advance. [Character ranges](https://learn.microsoft.com/windows/win32/api/gdiplusstringformat/nf-gdiplusstringformat-stringformat-setmeasurablecharacterranges) allow up to 32 entries. [Family names](https://learn.microsoft.com/windows/win32/api/gdiplusheaders/nf-gdiplusheaders-fontfamily-getfamilyname) use a terminated 32-unit output on success. |
| Metafiles | [EmfToWmfBits](https://learn.microsoft.com/windows/win32/api/gdiplusheaders/nf-gdiplusheaders-metafile-emftowmfbits) separates a null query from a nonempty destination. Playback uses two-byte alignment for WMF and four-byte alignment for EMF/EMF+. |
| Startup | [GdiplusStartup](https://learn.microsoft.com/windows/win32/api/gdiplusinit/nf-gdiplusinit-gdiplusstartup) has optional output in the background-thread configuration. The client-side model relates suppression to the two notification callbacks and validates extended startup option bits. |

ReactOS winetests provide useful cross-checks for null receivers, output
slots and optional arguments in [image](https://doxygen.reactos.org/d9/def/modules_2rostests_2winetests_2gdiplus_2image_8c_source.html),
[graphics](https://doxygen.reactos.org/d2/dec/modules_2rostests_2winetests_2gdiplus_2graphics_8c_source.html),
[paths](https://doxygen.reactos.org/dc/dc9/modules_2rostests_2winetests_2gdiplus_2graphicspath_8c_source.html)
and [string formatting](https://doxygen.reactos.org/d3/d74/modules_2rostests_2winetests_2gdiplus_2stringformat_8c_source.html).
In particular, the pinned [line-brush test](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/gdiplus/brush.c#L514-L516)
and [empty-path test](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/gdiplus/graphicspath.c#L1299-L1300)
allow successful no-ops with a null matrix. The [region test](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/gdiplus/region.c#L1497-L1498)
checks a different rule for `GdipTransformRegion`.
Some versions disagree on malformed coordinates, so no exact status is
promised for such calls. The specifications leave rendering, decoder
contents, individual native error causes and callback effects open.

## Verification

Run the following from the repository root. The optional SDK check needs a
local copy of the revision linked above. The default check uses Cargo.lock
and a digest of every projected signature. Regenerate with `--write` after
reviewing any changes.

```sh
python3 scripts/gdiplus_contracts.py
python3 scripts/gdiplus_contracts.py --sdk /path/to/win32metadata/generation/WinSDK/RecompiledIdlHeaders
python3 scripts/gdiplus_checks.py
python3 scripts/check-external.py --consumer --group proof-win32-gdiplus
```

The portable tests exercise the generated clauses and model arithmetic.
The consumer check inspects downstream Creusot attachments. Neither invokes
the Windows graphics runtime.
