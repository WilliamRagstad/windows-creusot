//! Read-only comparison of selected native WinMD rows with a reviewed snapshot.
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;
use windows_metadata::{Type, reader};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REVISION: &str = "ac9f713f12ba61f08ad93636c7b5d602988b8320";
const NAMESPACE: &str = "Windows.Win32";
const X64: i32 = 2;

fn type_name(ty: &Type) -> Result<String> {
    let name = ty
        .type_name()
        .ok_or_else(|| format!("unsupported WinMD type {ty:?}"))?;
    Ok(format!("{}.{}", name.namespace, name.name))
}

fn api_row(index: &reader::Index, binding: &Value, seen: &mut BTreeSet<String>) -> Result<Value> {
    let id = binding["id"].as_str().ok_or("missing binding ID")?;
    let projection = binding["signature"]
        .as_str()
        .ok_or("missing binding signature")?;
    let (_, name) = id.rsplit_once("::").ok_or("invalid binding ID")?;
    // This WinMD has a flat namespace. Never pick the first match on ambiguity.
    if !seen.insert(name.to_owned()) {
        return Err(format!("repeated native name {name}").into());
    }
    let candidates: Vec<_> = index.get_item(NAMESPACE, name).collect();
    let [reader::Item::Fn(method)] = candidates.as_slice() else {
        return Err(format!("expected one native function for {id}").into());
    };
    let import = method
        .impl_map()
        .ok_or_else(|| format!("missing DLL import for {id}"))?;
    let sig = method.signature(&[]);
    let rows = method
        .params_by_sequence(sig.types.len())
        .map_err(|e| format!("{id}: {e:?}"))?;
    let mut parameters = Vec::new();
    for (row, ty) in rows.params().iter().zip(&sig.types) {
        use reader::BufferRelationship::*;
        let param = row.ok_or_else(|| format!("missing parameter row for {id}"))?;
        let buffer = match param.buffer_relationship() {
            None => Value::Null,
            Some(ElementsConst(n)) => json!({"elements": u32::try_from(n)?}),
            Some(rel @ (ElementsParam(i) | BytesParam(i))) => {
                let count = rows
                    .params()
                    .get(usize::try_from(i)?)
                    .copied()
                    .flatten()
                    .ok_or_else(|| format!("invalid buffer count index {i} for {id}"))?;
                let units = if matches!(rel, ElementsParam(_)) {
                    "elements"
                } else {
                    "bytes"
                };
                json!({"count": count.name(), "units": units})
            }
        };
        parameters.push(json!({
            "name": param.name(),
            "type": type_name(ty)?,
            "direction": format!("{:?}", param.direction()),
            "optional": param.is_optional(),
            "buffer": buffer,
        }));
    }
    Ok(json!({
        "id": id, "projection": projection,
        "dll": import.import_scope().name(), "entry": import.import_name(),
        "parameters": parameters, "return": type_name(&sig.return_type)?,
    }))
}

fn inventory(bindings: &Value) -> Result<Value> {
    if bindings["package"] != "windows"
        || bindings["version"] != "0.101.0"
        || bindings["revision"] != REVISION
    {
        return Err("review WinMD and binding pins together".into());
    }
    let apis = bindings["apis"]
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or("no reviewed bindings")?;
    let file =
        reader::File::new(windows_default::WIN32.to_vec()).ok_or("invalid Windows.Win32.winmd")?;
    let index = reader::Index::new_for_architecture(vec![file], X64);
    let mut seen = BTreeSet::new();
    let rows = apis
        .iter()
        .map(|api| api_row(&index, api, &mut seen))
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"namespace": NAMESPACE, "architecture": "x64", "revision": REVISION, "apis": rows}))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let print = match args.as_slice() {
        [] => false,
        [arg] if arg == "--print" => true,
        _ => return Err("usage: winmd-check [--print]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bindings = std::fs::read(root.join("../../metadata/bindings.json"))?;
    let actual = inventory(&serde_json::from_slice(&bindings)?)?;
    if print {
        println!("{}", serde_json::to_string_pretty(&actual)?);
    } else {
        let expected: Value = serde_json::from_slice(&std::fs::read(root.join("snapshot.json"))?)?;
        if actual != expected {
            return Err(
                "WinMD drift: use --print and review the diff against tools/winmd/snapshot.json"
                    .into(),
            );
        }
        println!(
            "Matched {} x64 WinMD imports and projected signatures",
            actual["apis"].as_array().unwrap().len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bindings() -> Value {
        serde_json::from_str(include_str!("../../../metadata/bindings.json")).unwrap()
    }

    #[test]
    fn native_rows_and_projected_signatures_match_review() {
        let reviewed: Value = serde_json::from_str(include_str!("../snapshot.json")).unwrap();
        assert_eq!(inventory(&bindings()).unwrap(), reviewed);
    }

    #[test]
    fn rejects_wrong_revision() {
        let mut input = bindings();
        input["revision"] = json!("wrong");
        assert!(inventory(&input).unwrap_err().to_string().contains("pins"));
    }

    #[test]
    fn rejects_ambiguous_binding_to_native_mapping() {
        let mut input = bindings();
        let mut duplicate = input["apis"][0].clone();
        let name = duplicate["id"]
            .as_str()
            .unwrap()
            .rsplit("::")
            .next()
            .unwrap();
        duplicate["id"] = json!(format!("windows::Win32::Other::{name}"));
        input["apis"].as_array_mut().unwrap().insert(1, duplicate);
        assert!(
            inventory(&input)
                .unwrap_err()
                .to_string()
                .contains("repeated native name")
        );
    }
}
