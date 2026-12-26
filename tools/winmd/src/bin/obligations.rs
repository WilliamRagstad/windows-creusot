//! Emit native parameter metadata for the pinned x64 Windows API surface.
//!
//! `cargo run --locked --offline --manifest-path tools/winmd/Cargo.toml --bin obligations`
//! prints one JSON document. All positions are zero based. Join to a projection
//! only after verifying import identity and the shape of the argument list.
//! `required_pointer` describes raw pointers with explicit In/Out flags and
//! no Optional or Reserved flag. It makes no claim about pointee initialization,
//! validity under aliasing, length-zero exceptions or API-specific sentinels.
//! `buffer` records direct entry extents only. A null value means unknown.
//! `type` preserves the named type and stars for explicit indirection. For
//! simple native pointer typedefs, `pointer_depth` expands the typedef once.
//! windows-default 0.101.0 publishes a flat Windows.Win32.winmd, including
//! some WDK imports. There is no separate WDK file in this dependency.
use reader::{MethodParam, ParamDirection};
use serde_json::{Value, json};
use std::io::{self, Write};
use windows_metadata::{BufferInfo, BufferSize, HasAttributes, Type, reader};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REVISION: &str = "ac9f713f12ba61f08ad93636c7b5d602988b8320";

fn type_info(ty: &Type) -> (String, usize) {
    match ty {
        Type::PtrMut(t, n) | Type::PtrConst(t, n) => {
            let (name, depth) = type_info(t);
            (format!("{}{name}", "*".repeat(*n)), depth + n)
        }
        _ => (
            ty.type_name().map_or_else(
                || format!("{ty:?}"),
                |name| format!("{}.{}", name.namespace, name.name),
            ),
            0,
        ),
    }
}

fn unique_def<'a>(
    metadata: &'a reader::Index,
    name: &windows_metadata::TypeName,
) -> Option<reader::TypeDef<'a>> {
    let mut defs = metadata.get(&name.namespace, &name.name);
    let def = defs.next()?;
    defs.next().is_none().then_some(def)
}

// A P/LP prefix alone never proves indirection. Require the exact native
// typedef and data-pointer shape as well. In particular HANDLE and PVOID
// have identical layouts, and only the latter is a generic buffer pointer.
fn alias_depth(metadata: &reader::Index, ty: &Type) -> Option<usize> {
    let Type::ValueName(name) = ty else {
        return None;
    };
    if !name.name.starts_with('P') && !name.name.starts_with("LP") {
        return None;
    }
    let def = unique_def(metadata, name)?;
    if def.category() != reader::TypeCategory::Struct
        || !def.has_attribute("NativeTypedefAttribute")
    {
        return None;
    }
    let (Type::PtrMut(t, n) | Type::PtrConst(t, n)) = def.underlying_type()? else {
        return None;
    };
    match *t {
        // A pointer to a pointer still needs an outer slot even when
        // the inner pointer is opaque (e.g. PHANDLE).
        _ if n > 1 => Some(n),
        Type::Void => matches!(
            name.name.as_str(),
            "PVOID" | "LPVOID" | "PCVOID" | "LPCVOID"
        )
        .then_some(n),
        Type::ValueName(target) => {
            let pointee = unique_def(metadata, &target)?;
            // Exclude incomplete records and the conventional DECLARE_HANDLE dummy record.
            (matches!(
                pointee.category(),
                reader::TypeCategory::Struct | reader::TypeCategory::Enum
            ) && pointee.fields().any(|f| f.name() != "unused"))
            .then_some(n)
        }
        Type::Bool
        | Type::Char
        | Type::I8
        | Type::U8
        | Type::I16
        | Type::U16
        | Type::I32
        | Type::U32
        | Type::I64
        | Type::U64
        | Type::F32
        | Type::F64
        | Type::ISize
        | Type::USize => Some(n),
        _ => None,
    }
}

fn extent(info: BufferInfo, position: usize, rows: &[Option<MethodParam<'_>>]) -> Option<Value> {
    let units = if info.bytes { "bytes" } else { "elements" };
    match info.count {
        BufferSize::Constant(n) => Some(json!({"units":units, "constant":n})),
        BufferSize::Parameter(index) => {
            let index = usize::from(index);
            if position == index {
                return None;
            }
            let target = (*rows.get(index)?)?;
            Some(json!({"units":units, "index":index, "count":target.name()}))
        }
        BufferSize::Dereference(_) => None,
    }
}

fn direct_buffer(
    param: MethodParam<'_>,
    position: usize,
    rows: &[Option<MethodParam<'_>>],
) -> Option<Value> {
    let mut buffer = None;
    for attr in param
        .attributes()
        .filter(|a| a.namespace() == "Windows.Win32.Metadata" && a.name() == "BufferAttribute")
    {
        let info = BufferInfo::from_values(&attr.value())?;
        if buffer.as_ref().is_some_and(|old| *old != info) {
            return None;
        }
        buffer = Some(info);
    }
    extent(buffer?, position, rows)
}

fn parameter(
    metadata: &reader::Index,
    index: usize,
    ty: &Type,
    rows: &[Option<MethodParam<'_>>],
) -> Value {
    let (name, raw_depth) = type_info(ty);
    let pointer_depth = alias_depth(metadata, ty).unwrap_or(raw_depth);
    let param = rows[index];
    let direction = match param
        .map(|p| p.direction())
        .unwrap_or(ParamDirection::Unspecified)
    {
        ParamDirection::Input => "In",
        ParamDirection::Output => "Out",
        ParamDirection::InputOutput => "InOut",
        ParamDirection::Unspecified => "Unspecified",
    };
    let optional = param.map(|p| p.is_optional());
    let reserved = param.map(|p| p.is_reserved());
    let required = pointer_depth > 0
        && direction != "Unspecified"
        && optional == Some(false)
        && reserved == Some(false);
    json!({
        "index":index, "name":param.map(|p|p.name().to_owned()), "type":name,
        "direction":direction, "optional":optional, "reserved":reserved,
        "pointer_depth":pointer_depth, "required_pointer":required,
        "buffer":param.and_then(|p| direct_buffer(p,index,rows)),
    })
}

fn api(metadata: &reader::Index, namespace: &str, method: reader::MethodDef<'_>) -> Result<Value> {
    let name = method.name();
    let import = method.impl_map();
    let sig = method.signature(&[]);
    let rows = method
        .params_by_sequence(sig.types.len())
        .map_err(|e| format!("{namespace}.{name}: {e}"))?;
    let parameters: Vec<_> = sig
        .types
        .iter()
        .enumerate()
        .map(|(index, ty)| parameter(metadata, index, ty, rows.params()))
        .collect();
    Ok(json!({
        "namespace":namespace, "name": name,
        "dll":import.map(|i|i.import_scope().name().to_owned()),
        "entry":import.map(|i|i.import_name().to_owned()),
        "parameters":parameters, "return": type_info(&sig.return_type).0,
    }))
}

fn inventory(index: &reader::Index) -> Result<Value> {
    let mut methods = index
        .iter_items()
        .filter_map(|(namespace, name, item)| match item {
            reader::Item::Fn(method) => Some((namespace, name, method)),
            _ => None,
        })
        .collect::<Vec<_>>();
    // Stable sort preserves source order for duplicate names in this file.
    methods.sort_by_key(|(namespace, name, _)| (*namespace, *name));
    let apis = methods
        .into_iter()
        .map(|(namespace, _, method)| api(index, namespace, method))
        .collect::<Result<Vec<_>>>()?;
    let mut doc = json!({"schema":1,"architecture":"x64","revision":REVISION,
        "source":"windows-default-0.101.0/Windows.Win32.winmd"});
    doc["apis"] = Value::Array(apis);
    Ok(doc)
}

fn metadata() -> Result<reader::Index> {
    let file =
        reader::File::new(windows_default::WIN32.to_vec()).ok_or("invalid Windows.Win32.winmd")?;
    Ok(reader::Index::new_for_architecture(vec![file], 2))
}

fn main() -> Result<()> {
    if std::env::args_os().len() != 1 {
        return Err("usage: obligations > obligations.json".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    serde_json::to_writer(&mut out, &inventory(&metadata()?)?)?;
    writeln!(out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn imports() -> &'static [Value] {
        static EXPORT: OnceLock<Value> = OnceLock::new();
        EXPORT.get_or_init(|| inventory(&metadata().unwrap()).unwrap())["apis"]
            .as_array()
            .unwrap()
    }

    fn args(name: &str, dll: &str) -> &'static [Value] {
        let api = imports().iter().find(|row| row["name"] == name).unwrap();
        assert_eq!(api["entry"], name);
        assert_eq!(api["dll"], dll);
        api["parameters"].as_array().unwrap()
    }

    #[test]
    fn pinned_inventory_has_stable_positions_and_direct_counts() {
        let apis = imports();
        assert_eq!(apis.len(), 15_790);
        assert!(
            apis.windows(2)
                .all(|pair| pair[0]["name"].as_str().unwrap() < pair[1]["name"].as_str().unwrap())
        );
        let mut totals = [0; 5];
        for api in apis {
            assert_eq!(api["namespace"], "Windows.Win32");
            assert!(api["dll"].is_string() && api["entry"].is_string());
            let params = api["parameters"].as_array().unwrap();
            for (i, p) in params.iter().enumerate() {
                totals[0] += 1;
                assert_eq!(p["index"], i);
                if p["required_pointer"] == true {
                    totals[1] += 1;
                    assert!(p["pointer_depth"].as_u64().unwrap() > 0);
                    assert_eq!(p["optional"], false);
                    assert_eq!(p["reserved"], false);
                    assert_ne!(p["direction"], "Unspecified");
                }
                if p["reserved"] == true {
                    totals[2] += 1;
                }
                let b = &p["buffer"];
                if b.is_null() {
                    continue;
                }
                assert!(b["units"] == "bytes" || b["units"] == "elements");
                if let Some(idx) = b["index"].as_u64() {
                    totals[3] += 1;
                    let j = usize::try_from(idx).unwrap();
                    assert_ne!(i, j);
                    assert_eq!(b["count"], params[j]["name"]);
                    assert_eq!(params[j]["pointer_depth"], 0);
                    assert!(b["constant"].is_null());
                } else {
                    totals[4] += 1;
                    assert!(b["constant"].is_u64() && b["count"].is_null());
                }
            }
        }
        assert_eq!(totals, [53_111, 14_129, 501, 2_665, 236]);
    }

    #[test]
    fn explicit_raw_and_typedef_pointers_retain_direction() {
        let times = args("FileTimeToSystemTime", "KERNEL32.dll");
        assert_eq!(times[0]["type"], "*Windows.Win32.FILETIME");
        assert_eq!(times[0]["direction"], "In");
        assert_eq!(times[1]["type"], "Windows.Win32.LPSYSTEMTIME");
        assert_eq!(times[1]["direction"], "Out");
        assert!(times.iter().all(|p| p["required_pointer"] == true));
        let nt = args("NtOpenFile", "ntdll.dll");
        assert_eq!(nt[0]["type"], "Windows.Win32.PHANDLE");
        assert_eq!(nt[0]["pointer_depth"], 2);
        assert_eq!(nt[0]["required_pointer"], true);
        let computer = args("GetComputerNameW", "KERNEL32.dll");
        assert_eq!(computer[1]["direction"], "InOut");
        assert_eq!(computer[1]["required_pointer"], true);
        assert!(computer[0]["buffer"].is_null()); // indirect count
    }

    #[test]
    fn does_not_upgrade_reserved_optional_opaque_or_unspecified_arguments() {
        let reg = args("RegQueryValueExW", "ADVAPI32.dll");
        assert_eq!(reg[0]["pointer_depth"], 0);
        assert_eq!(reg[2]["name"], "lpReserved");
        assert_eq!(reg[2]["reserved"], true);
        assert_eq!(reg[2]["required_pointer"], false);
        let times = args("SetFileTime", "KERNEL32.dll");
        assert_eq!(times[0]["pointer_depth"], 0);
        assert_eq!(times[1]["optional"], true);
        assert_eq!(times[1]["required_pointer"], false);
        let init = args("RtlInitUnicodeString", "ntdll.dll");
        assert_eq!(init[0]["pointer_depth"], 1);
        assert_eq!(init[0]["direction"], "Unspecified");
        assert_eq!(init[0]["required_pointer"], false);
    }

    #[test]
    fn preserves_units_and_optional_buffers() {
        let read = args("ReadFile", "KERNEL32.dll");
        assert_eq!(read[1]["optional"], true);
        assert_eq!(
            read[1]["buffer"],
            json!({"index":2,"count":"nNumberOfBytesToRead","units":"bytes"})
        );
        let filename = args("GetModuleFileNameW", "KERNEL32.dll");
        assert_eq!(
            filename[1]["buffer"],
            json!({"index":2,"count":"nSize","units":"elements"})
        );
        let ramp = args("GetDeviceGammaRamp", "GDI32.dll");
        assert_eq!(ramp[1]["buffer"], json!({"constant":1536,"units":"bytes"}));
    }

    #[test]
    fn unknown_rows_and_unsupported_extents_are_not_guesses() {
        let missing = parameter(
            &reader::Index::new(vec![]),
            0,
            &Type::PtrMut(Box::new(Type::U8), 1),
            &[None],
        );
        assert!(missing["optional"].is_null() && missing["reserved"].is_null());
        assert_eq!(missing["required_pointer"], false);
        for count in [
            BufferSize::Parameter(0),
            BufferSize::Parameter(1),
            BufferSize::Parameter(2),
            BufferSize::Dereference(1),
        ] {
            assert!(extent(BufferInfo { count, bytes: true }, 0, &[None, None]).is_none());
        }
    }
}
