//! A decision describes exactly the code emitted for one external function.
//! A missing adapter or precondition blocks the call. Only guarantees can be partial.
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Reason {
    pub code: &'static str,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clause: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Decision {
    pub id: String,
    pub status: &'static str,
    pub backend: Option<&'static str>,
    /// Original, one-based indices. Never renumber after skipping a clause.
    pub checked_ensures: Vec<usize>,
    pub reasons: Vec<Reason>,
}

impl Decision {
    pub fn new(id: String) -> Self {
        Self {
            id,
            status: "verification-only",
            backend: None,
            checked_ensures: vec![],
            reasons: vec![],
        }
    }

    pub fn block(&mut self, code: &'static str, detail: impl ToString) {
        self.reasons.push(Reason {
            code,
            detail: detail.to_string(),
            clause: None,
        });
    }

    pub fn unsupported(&mut self, clause: &'static str, index: usize, detail: impl ToString) {
        self.reasons.push(Reason {
            code: if clause == "requires" {
                "unsupported-requires"
            } else {
                "unsupported-ensures"
            },
            detail: detail.to_string(),
            clause: Some(format!("{clause}[{}]", index + 1)),
        });
    }

    /// Keep a whole postcondition or none of it, including any implication guard.
    pub fn checks<T>(
        &mut self,
        backend: &'static str,
        lowered: impl Iterator<Item = syn::Result<T>>,
    ) -> Vec<T> {
        let mut checks = vec![];
        for (index, check) in lowered.enumerate() {
            match check {
                Ok(check) => {
                    self.checked_ensures.push(index + 1);
                    checks.push(check);
                }
                Err(error) => self.unsupported("ensures", index, error),
            }
        }
        if !checks.is_empty() {
            self.backend = Some(backend);
            self.status = if self.reasons.is_empty() {
                "executable"
            } else {
                "partial"
            };
        }
        checks
    }
}
