"""Reviewed Direct3D 10–12 COM call domains. See docs/projection-d3d.md."""
import re

from projection_inputs import call_arguments

GATES = {f"Win32_Graphics_Direct3D{n}" for n in (10, 11, 12)}
PIPELINE = {
    "10": {"ID3D10Device", "ID3D10Device1"},
    "11": {"ID3D11DeviceContext", "ID3D11DeviceContext1"},
    "12": {"ID3D12GraphicsCommandList"},
}
SHADER = {
    "ConstantBuffers": "COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT",
    "Samplers": "COMMONSHADER_SAMPLER_SLOT_COUNT",
    "ShaderResources": "COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT",
    "UnorderedAccessViews": "PS_CS_UAV_REGISTER_COUNT",
    "ConstantBuffers1": "COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT",
}
RASTER = "VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE"


def limit(signature, actual, capacity, start=False):
    """Match the exact slot and the count forwarded to the native vtable."""
    offset = 1 if start else 0
    if len(actual) <= offset:
        return []
    checks = []
    if start:
        if actual[0] != "startslot" or "startslot: u32," not in signature:
            return []
        checks.append(f"startslot@ < {capacity}@")
    base = "startslot@ + " if start else ""
    expr = actual[offset]
    if expr in ("numbuffers", "numuavs", "numrendertargetdescriptors"):
        if f"{expr}: u32," in signature:
            return checks + [f"{base}{expr}@ <= {capacity}@"]
    opt = re.fullmatch(r"(\w+)\.as_deref\(\)\.map_or\(0, \|slice\| slice\.len\(\)\.try_into\(\)\.unwrap\(\)\)", expr)
    if opt and re.search(rf"\b{opt[1]}: Option<&(?:mut )?\[", signature):
        return checks + [f"match {opt[1]} {{ Some(s) => {base}(*s)@.len() <= {capacity}@, None => true }}"]
    direct = re.fullmatch(r"(\w+)\.len\(\)\.try_into\(\)\.unwrap\(\)", expr)
    if direct and re.search(rf"\b{direct[1]}: &\[", signature):
        return checks + [f"{base}(*{direct[1]})@.len() <= {capacity}@"]
    return []


def clauses(gate, owner, name, signature, body):
    marker = f"(windows_core::Interface::vtable(self).{name})(windows_core::Interface::as_raw(self)"
    if gate not in GATES or body.count(marker) != 1:
        return [], []
    n = gate[-2:]
    prefix = f"D3D{n}_"
    tail = body.partition(marker)[2]
    if name == "GetType" and n in ("10", "11"):
        if owner == f"ID3D{n}Resource" and signature.endswith(f" -> {prefix}RESOURCE_DIMENSION"):
            return [], ["0 <= result.0@ && result.0@ <= 4"]
        if owner == "ID3D11DeviceContext" and signature.endswith(" -> D3D11_DEVICE_CONTEXT_TYPE"):
            return [], ["result.0@ == 0 || result.0@ == 1"]
    if re.fullmatch(r"GetDesc[12]?", name) and re.search(rf"\bpdesc: \*mut {prefix}\w+\)", signature):
        if tail.startswith((", pdesc as _)", ", pdesc)")):
            return ["!pdesc.is_null_logic()", "pdesc.is_aligned_logic()"], []
    if owner not in PIPELINE[n] or not tail.startswith(", "):
        return [], []
    actual = call_arguments(tail[2:])
    if not actual:
        return [], []

    if n == "12" and re.fullmatch(r"Set(Compute|Graphics)Root\w+", name):
        if actual[0] != "rootparameterindex" or "rootparameterindex: u32," not in signature:
            return [], []
        # Every bound root parameter takes at least one DWORD in this profile.
        pre = ["rootparameterindex@ < D3D12_MAX_ROOT_COST@"]
        if actual[1:] == ["srcdata", "destoffsetin32bitvalues"]:
            pre += ["rootparameterindex@ + destoffsetin32bitvalues@ < D3D12_MAX_ROOT_COST@"]
        elif actual[1:] == ["num32bitvaluestoset", "psrcdata", "destoffsetin32bitvalues"]:
            pre += ["rootparameterindex@ + destoffsetin32bitvalues@ + num32bitvaluestoset@ <= D3D12_MAX_ROOT_COST@",
                    "num32bitvaluestoset@ > 0 ==> (!psrcdata.is_null_logic() && psrcdata.addr_logic()@ + num32bitvaluestoset@ * 4 <= usize::MAX@ + 1)"]
        elif name.endswith("ConstantBufferView") and actual[1:] == ["bufferlocation"]:
            pre += ["bufferlocation@ % D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT@ == 0"]
        return pre, []

    shader = re.fullmatch(r"(VS|HS|DS|GS|PS|CS)(?:Set|Get)(\w+)", name)
    if shader and shader[2] in SHADER and n != "12":
        return limit(signature, actual, prefix + SHADER[shader[2]], True), []
    for pattern, constant, start in [
        (r"IA(Set|Get)VertexBuffers", "IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT", True),
        (r"RSSet(Viewports|ScissorRects)", RASTER, False),
        (r"OM(Set|Get)RenderTargets", "SIMULTANEOUS_RENDER_TARGET_COUNT", False),
        (r"SO(Set|Get)Targets", "SO_BUFFER_SLOT_COUNT", n == "12"),
    ]:
        if re.fullmatch(pattern, name):
            return limit(signature, actual, prefix + constant, start), []
    return [], []
