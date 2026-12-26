# Direct3D pipeline domains

Enable `projection-Win32_Graphics_Direct3D10`, `projection-Win32_Graphics_Direct3D11`
or `projection-Win32_Graphics_Direct3D12` to use these contracts. The
[generator](../scripts/projection_d3d.py) checks the owner, slot and count
expression where it applies a range. It takes capacity constants directly
from the pinned Rust namespace.

## Slot arithmetic

A selected shader range with first slot `s`, count `n` and capacity `k`
requires `s < k` and `s + n <= k` in mathematical integers. For example,
the [constant-buffer API](https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-vssetconstantbuffers)
has 14 user slots. Starting at 13 allows one buffer. Two violate the contract
even though both lengths fit the native count. A missing optional slice
contributes zero. The same relation uses different limits for shader
resources, samplers, vertex buffers and the selected UAV profile.

| Pipeline operation | Selected domain |
| --- | --- |
| [Vertex buffers](https://learn.microsoft.com/windows/win32/api/d3d10/nf-d3d10-id3d10device-iasetvertexbuffers) | 16 slots on the D3D10 profile and 32 on the D3D11 and D3D12 profiles |
| [Rasterizer](https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-rssetviewports) | At most 16 viewports or scissor rectangles |
| [Stream output](https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12graphicscommandlist-sosettargets) | At most four targets, including the starting offset on D3D12 |
| [Render targets](https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12graphicscommandlist-omsetrendertargets) | At most eight descriptors, independent of contiguous or individual heap handles |

These are necessary upper bounds for the chosen profiles. The caller still
needs the actual [device limits](https://learn.microsoft.com/windows/win32/direct3d11/overviews-direct3d-11-resources-limits).
A lower feature level can reduce a limit. The compute UAV bound selects
the base D3D11 range and excludes the wider D3D11.1 mode.

## Root arguments and outputs

Use a D3D12 profile in which every root parameter consumes at least one
DWORD. A [root signature](https://learn.microsoft.com/windows/win32/direct3d12/root-signature-limits)
costs at most 64 DWORDs. At parameter index `i` at least `i` are already
occupied. For [multiple constants](https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12graphicscommandlist-setgraphicsroot32bitconstants)
the index, destination offset and count must fit that budget. The source
address interval instead uses four bytes per value. This does not establish
the actual parameter's size, kind, lifetime or the visibility of the GPU
virtual address. Constant-buffer addresses must meet the D3D12 placement
alignment.

For standard conforming objects, the [D3D11 context kind](https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-gettype)
is immediate or deferred. Resource dimensions belong to the five documented
[D3D10](https://learn.microsoft.com/windows/win32/api/d3d10/ne-d3d10-d3d10_resource_dimension)
or [D3D11](https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_resource_dimension)
values, including unknown. Selected `GetDesc` methods require an aligned
non-null output pointer. These constraints do not establish initialization,
render results, or the absence of aliasing and binding hazards.
