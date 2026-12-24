//! Type-level generators. All ranges are inclusive and checked by codegen.
use proptest::{collection::vec, prelude::*};

pub fn bytes(min: usize, max: usize) -> impl Strategy<Value = Vec<u8>> {
    // Treat the drawn vector length as a byte budget even after shrinking.
    // Complete scalars only, with ASCII padding for the last few bytes.
    let utf8 = vec(any::<char>(), min..=max).prop_map(|chars| {
        let n = chars.len();
        let mut text = String::with_capacity(n);
        for c in chars {
            if c.len_utf8() > n - text.len() {
                break;
            }
            text.push(c);
        }
        let mut bytes = text.into_bytes();
        bytes.resize(n, 0);
        bytes
    });
    prop_oneof![vec(0u8..=127, min..=max), utf8, vec(any::<u8>(), min..=max),]
}

pub fn output(min: usize, max: usize) -> impl Strategy<Value = Option<usize>> {
    let present = prop_oneof![
        1 => Just(min),
        6 => min..=max,
        1 => Just(max),
    ]
    .prop_map(Some);
    if min == 0 {
        // An absent buffer and a present empty one are distinct inputs.
        prop_oneof![
            2 => Just(None),
            1 => Just(Some(max.min(1))),
            8 => present,
        ]
        .boxed()
    } else {
        present.boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{strategy::ValueTree, test_runner::TestRunner};

    #[test]
    fn generation_and_shrinking_preserve_the_inferred_bounds() {
        let mut runner = TestRunner::deterministic();
        for (min, max) in [(0, 0), (0, 1), (1, 1), (0, 8), (2, 9), (12, 12)] {
            let strategy = (bytes(min, max), output(min, max));
            for _ in 0..32 {
                let mut tree = strategy.new_tree(&mut runner).unwrap();
                loop {
                    let (input, capacity) = tree.current();
                    assert!((min..=max).contains(&input.len()));
                    assert!((min..=max).contains(&capacity.unwrap_or(0)));
                    if !tree.simplify() {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn samples_ascii_multibyte_and_unrestricted_bytes() {
        let mut runner = TestRunner::deterministic();
        let strategy = bytes(8, 8);
        let mut seen = [false; 3];
        for _ in 0..128 {
            let b = strategy.new_tree(&mut runner).unwrap().current();
            let bucket = match std::str::from_utf8(&b) {
                Ok(s) if s.is_ascii() => 0,
                Ok(_) => 1,
                Err(_) => 2,
            };
            seen[bucket] = true;
        }
        assert_eq!(seen, [true; 3]);
    }

    #[test]
    fn samples_both_forms_of_zero_and_positive_boundaries() {
        let mut runner = TestRunner::deterministic();
        let strategy = output(0, 256);
        let samples: Vec<_> = (0..256)
            .map(|_| strategy.new_tree(&mut runner).unwrap().current())
            .collect();
        for value in [None, Some(0), Some(1), Some(256)] {
            assert!(samples.contains(&value));
        }
    }
}
