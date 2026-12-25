//! Infer inclusive strategy ranges from validated preconditions. Residual
//! constraints still run in the full generated precondition filter.
use std::collections::BTreeMap;

use pearlite_syn::Term;
use syn::{BinOp, Error, Member, Result};

use super::expr::{Kind, integer_literal, is_capacity, length_of, name, peel, projected_integer};

/// Test generation budget in elements per slice, independent of the API limit.
pub const MAX_ELEMENTS: usize = 256;

type Bounds = BTreeMap<String, (i128, i128)>;

pub fn infer(env: &BTreeMap<String, Kind>, requires: &[Term]) -> Result<Bounds> {
    let mut bounds = Bounds::new();
    for (name, kind) in env {
        let domain = match kind {
            Kind::I8 => (i128::from(i8::MIN), i128::from(i8::MAX)),
            Kind::U8 => (0, i128::from(u8::MAX)),
            Kind::U16 => (0, i128::from(u16::MAX)),
            Kind::U32 | Kind::Flags => (0, i128::from(u32::MAX)),
            Kind::I32 | Kind::Status => (i128::from(i32::MIN), i128::from(i32::MAX)),
            Kind::Bytes | Kind::Output | Kind::WideOutput => (0, MAX_ELEMENTS as i128),
        };
        bounds.insert(name.clone(), domain);
    }
    for term in requires {
        narrow(term, &mut bounds)?;
    }
    Ok(bounds)
}

/// Draw one value for each group of unconditionally equal scalars. All
/// members inherit the intersection of their previously inferred intervals.
pub fn unify(
    env: &BTreeMap<String, Kind>,
    requires: &[Term],
    bounds: &mut Bounds,
) -> Result<BTreeMap<String, String>> {
    let mut groups: BTreeMap<_, _> = env.keys().map(|id| (id.clone(), id.clone())).collect();
    for term in requires {
        merge(term, env, bounds, &mut groups)?;
    }
    groups.retain(|name, leader| name != leader);
    Ok(groups)
}

fn merge(
    term: &Term,
    env: &BTreeMap<String, Kind>,
    bounds: &mut Bounds,
    groups: &mut BTreeMap<String, String>,
) -> Result<()> {
    let Term::Binary(b) = peel(term) else {
        return Ok(());
    };
    if matches!(b.op, BinOp::And(_)) {
        merge(&b.left, env, bounds, groups)?;
        return merge(&b.right, env, bounds, groups);
    }
    if !matches!(b.op, BinOp::Eq(_)) {
        return Ok(());
    }
    let (Some(x), Some(y)) = (projection(&b.left), projection(&b.right)) else {
        return Ok(());
    };
    if !matches!(
        env.get(&x),
        Some(Kind::I32 | Kind::U32 | Kind::U16 | Kind::I8 | Kind::U8)
    ) || env.get(&x) != env.get(&y)
    {
        return Ok(());
    }
    let (a, b) = (groups[&x].clone(), groups[&y].clone());
    if a == b {
        return Ok(());
    }
    let (lo, hi) = (
        bounds[&a].0.max(bounds[&b].0),
        bounds[&a].1.min(bounds[&b].1),
    );
    if lo > hi {
        return Err(Error::new_spanned(
            term,
            format!("no feasible values for equal parameters {x} and {y}"),
        ));
    }
    // Keep every edge direct so argument order never affects code generation.
    let leader = (&a).min(&b);
    for (name, group) in groups {
        if *group == a || *group == b {
            group.clone_from(leader);
            bounds.insert(name.clone(), (lo, hi));
        }
    }
    Ok(())
}

// Each supported argument has exactly one numeric projection. The preceding
// type check ensures the projection matches the argument kind.
fn projection(t: &Term) -> Option<String> {
    let base = match peel(t) {
        // A named constant on the left is a bound, never a generated parameter.
        Term::View(_) if projected_integer(t).is_some() => return None,
        Term::View(v) => match peel(&v.term) {
            Term::Field(f) if matches!(&f.member, Member::Unnamed(n) if n.index == 0) => &f.base,
            scalar => scalar,
        },
        Term::MethodCall(_) => length_of(t)?,
        Term::Match(m) if is_capacity(m) => &m.expr,
        _ => return None,
    };
    Some(name(base)?.to_string())
}

fn narrow(term: &Term, bounds: &mut Bounds) -> Result<()> {
    let Term::Binary(b) = peel(term) else {
        return Ok(());
    };
    if matches!(b.op, BinOp::And(_)) {
        narrow(&b.left, bounds)?;
        return narrow(&b.right, bounds);
    }
    let (lhs, rhs, reversed) = if let Some(lhs) = projection(&b.left) {
        (lhs, &b.right, false)
    } else if let Some(lhs) = projection(&b.right) {
        (lhs, &b.left, true)
    } else {
        return Ok(());
    };
    let Ok(value) = integer_literal(rhs) else {
        return Ok(());
    };
    let (lo, hi) = bounds
        .get_mut(&lhs)
        .ok_or_else(|| Error::new_spanned(term, "unknown parameter"))?;
    let empty = || {
        Error::new_spanned(
            term,
            format!("no feasible values for {lhs} within the generation domain"),
        )
    };
    use BinOp::*;
    match (&b.op, reversed) {
        (Eq(_), _) => {
            *lo = (*lo).max(value);
            *hi = (*hi).min(value);
        }
        (Ge(_), false) | (Le(_), true) => *lo = (*lo).max(value),
        (Le(_), false) | (Ge(_), true) => *hi = (*hi).min(value),
        (Gt(_), false) | (Lt(_), true) => *lo = (*lo).max(value.checked_add(1).ok_or_else(empty)?),
        (Lt(_), false) | (Gt(_), true) => *hi = (*hi).min(value.checked_sub(1).ok_or_else(empty)?),
        _ => return Ok(()),
    }
    if *lo > *hi {
        return Err(empty());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(clauses: &[&str]) -> Result<Bounds> {
        let env = BTreeMap::from([
            ("page".into(), Kind::U32),
            ("flags".into(), Kind::Flags),
            ("index".into(), Kind::I32),
            ("src".into(), Kind::Bytes),
            ("dst".into(), Kind::Output),
        ]);
        let terms = clauses
            .iter()
            .map(|s| syn::parse_str(s).unwrap())
            .collect::<Vec<_>>();
        infer(&env, &terms)
    }

    #[test]
    fn infers_scalars_and_lengths_through_parentheses_and_conjunctions() {
        let b = ranges(&[
            "65001 == (page@) && flags.0@ == 8",
            "(-5 < index@ && 12 >= index@) && index@ <= -1",
            "src@.len() > 0 && src@.len() <= i32::MAX@",
            "4 <= (match dst { None => 0, Some(buf) => (*buf)@.len() })",
            "(match dst { Some(b) => (*b)@.len(), None => 0 }) < 12",
        ])
        .unwrap();
        assert_eq!(b["page"], (65001, 65001));
        assert_eq!(b["flags"], (8, 8));
        assert_eq!(b["index"], (-4, -1));
        assert_eq!(b["src"], (1, MAX_ELEMENTS as i128));
        assert_eq!(b["dst"], (4, 11));
    }

    #[test]
    fn named_limits_intersect_with_the_original_input_domain() {
        let b = ranges(&[
            "u16::MAX@ == page@",
            "i8::MIN@ <= index@ && index@ < i16::MAX@",
            "src@.len() <= u32::MAX@",
        ])
        .unwrap();
        let fixed = i128::from(u16::MAX);
        assert_eq!(b["page"], (fixed, fixed));
        assert_eq!(b["index"], (i128::from(i8::MIN), i128::from(i16::MAX) - 1));
        assert_eq!(b["src"], (0, MAX_ELEMENTS as i128));
        assert!(ranges(&["u32::MAX@ < page@"]).is_err());
        assert!(ranges(&["index@ < i32::MIN@"]).is_err());
    }

    #[test]
    fn comparisons_keep_the_same_endpoints_when_reversed() {
        let (min, max) = ranges(&[]).unwrap()["index"];
        for (direct, reverse, expected) in [
            ("index@ < -2", "-2 > index@", (min, -3)),
            ("index@ <= -2", "-2 >= index@", (min, -2)),
            ("index@ > -2", "-2 < index@", (-1, max)),
            ("index@ >= -2", "-2 <= index@", (-2, max)),
            ("index@ == -2", "-2 == index@", (-2, -2)),
        ] {
            for clause in [direct, reverse] {
                assert_eq!(ranges(&[clause]).unwrap()["index"], expected, "{clause}");
            }
        }
    }

    #[test]
    fn leaves_disjunctions_implications_and_relational_guards_to_filter() {
        let b = ranges(&[
            "page@ == 12 || page@ == 19",
            "page@ == 12 ==> flags.0@ != 0",
            "index@ >= src@.len()",
            "flags.0@ != 0",
        ])
        .unwrap();
        assert_eq!(b, ranges(&[]).unwrap());
    }

    #[test]
    fn rejects_empty_or_unrepresentable_domains_without_overflow() {
        for clause in [
            "src@.len() > 256",
            "index@ >= 1 && index@ <= 0",
            "flags.0@ < 0",
            "page@ == 4294967296",
            "index@ > 170141183460469231731687303715884105727",
            "-170141183460469231731687303715884105728 > index@",
        ] {
            assert!(ranges(&[clause]).is_err(), "{clause}");
        }
    }

    fn unified(clauses: &[&str]) -> Result<(Bounds, BTreeMap<String, String>)> {
        let env = BTreeMap::from([
            ("x".into(), Kind::I32),
            ("y".into(), Kind::I32),
            ("z".into(), Kind::I32),
            ("a".into(), Kind::U32),
            ("b".into(), Kind::U32),
            ("flags".into(), Kind::Flags),
        ]);
        let requires = clauses
            .iter()
            .map(|s| syn::parse_str(s).unwrap())
            .collect::<Vec<_>>();
        let mut bounds = infer(&env, &requires)?;
        let groups = unify(&env, &requires, &mut bounds)?;
        Ok((bounds, groups))
    }

    #[test]
    fn equality_groups_have_one_representative_and_shared_bounds() {
        let (bounds, groups) = unified(&[
            "z@ == y@",
            "(y@ == x@) && (x@ == z@ && x@ == x@)",
            "z@ > -3 && x@ < 8",
            "b@ == a@ && b@ == 11",
        ])
        .unwrap();
        assert_eq!(
            groups,
            BTreeMap::from([
                ("y".into(), "x".into()),
                ("z".into(), "x".into()),
                ("b".into(), "a".into()),
            ])
        );
        for id in ["x", "y", "z"] {
            assert_eq!(bounds[id], (-2, 7));
        }
        assert_eq!(bounds["a"], (11, 11));
        assert_eq!(bounds["b"], (11, 11));
    }

    #[test]
    fn conditional_and_mixed_type_equalities_stay_in_the_filter() {
        let result = unified(&[
            "x@ == y@ || x@ == z@",
            "y@ == z@ ==> a@ == b@",
            "!(x@ == y@)",
            "x@ == a@",
            "flags.0@ == b@",
        ])
        .unwrap();
        assert_eq!(result, unified(&[]).unwrap());
    }

    #[test]
    fn disjoint_ranges_cannot_be_unified_transitively() {
        assert!(unified(&["x@ < 1", "z@ > 0", "y@ == z@ && y@ == x@"]).is_err());
    }
}
