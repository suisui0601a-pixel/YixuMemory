//! M0.2 model-independent validation and deterministic, versioned assessment.
use crate::{
    Error, Id, Result, Scope,
    memory_kernel::Category,
    temporal::{Bound, Precision, Validity},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum SourceKind {
    RawEvent,
    ExternalDocument,
    UserStatement,
    ModelOutput,
    FictionalSetting,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum AssertionKind {
    ExtractedFact,
    ModelInference,
    FictionalSetting,
    UserAssertion,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryDomain {
    Ordinary,
    Fiction,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateEvidence {
    pub evidence: Id,
    pub generation: i64,
    pub kind: SourceKind,
    pub completeness: Completeness,
    pub directness: Directness,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum Completeness {
    Partial,
    Complete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum Directness {
    Derived,
    Direct,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
pub struct ExtractionContext<'a> {
    pub scope: Scope,
    pub primary: CandidateEvidence,
    pub material: &'a str,
    pub evidence: &'a [CandidateEvidence],
}
pub struct MemoryCandidate {
    pub scope: Scope,
    pub span: Span,
    pub evidence: Vec<CandidateEvidence>,
    pub assertion: AssertionKind,
    pub assessment: CandidateAssessment,
    pub model_version: String,
    pub prompt_version: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportanceFactors(pub [u8; 7]);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateAssessment {
    pub categories: u8,
    pub classification_state: u8,
    pub confidence: u8,
    pub factors: ImportanceFactors,
    pub retain: bool,
    pub protected: bool,
    pub occurred_at: Option<Bound>,
    pub validity: Validity,
}
impl CandidateAssessment {
    pub const RULE_VERSION: i64 = 1;
    pub fn score(self) -> u8 {
        (self
            .factors
            .0
            .iter()
            .map(|x| u32::from((*x).min(4)))
            .sum::<u32>()
            * 100
            / 28) as u8
    }
    pub fn level(self) -> &'static str {
        match self.score() {
            0..35 => "Low",
            35..70 => "Normal",
            _ => "High",
        }
    }
    pub fn reasons(self) -> u8 {
        self.factors
            .0
            .iter()
            .enumerate()
            .fold(0, |a, (i, x)| a | if *x > 0 { 1 << i } else { 0 })
    }
    pub fn protect(mut self, previous: bool) -> Self {
        self.protected |= previous
            || self.retain
            || (self.score() >= 70 && self.factors.0[3] >= 3 && self.factors.0[6] >= 3);
        self
    }
    pub fn validate(self) -> Result<()> {
        if self.categories > 127
            || self.classification_state > 2
            || self.confidence > 100
            || self.factors.0.iter().any(|x| *x > 4)
            || (self.classification_state == 2 && self.categories != 0)
        {
            return Err(Error::InvalidInput);
        }
        if let Some(b) = self.occurred_at {
            b.validate()?;
        }
        self.validity.validate()
    }
    /// Fixed non-content integer projection; never free-form explanations.
    pub fn integers(self) -> Vec<i64> {
        let mut v = vec![
            Self::RULE_VERSION,
            self.categories.into(),
            self.classification_state.into(),
            self.confidence.into(),
            self.retain.into(),
            self.protected.into(),
        ];
        v.extend(self.factors.0.map(i64::from));
        fn b(v: &mut Vec<i64>, b: Option<Bound>) {
            if let Some(b) = b {
                v.extend([1, b.earliest_ms, b.latest_ms, b.precision.code()]);
            } else {
                v.extend([0, 0, 0, 0]);
            }
        }
        b(&mut v, self.occurred_at);
        match self.validity {
            Validity::Unknown => {
                v.push(0);
                b(&mut v, None);
                b(&mut v, None);
            }
            Validity::Known { from, to } => {
                v.push(1);
                b(&mut v, Some(from));
                b(&mut v, to);
            }
        }
        v
    }
    pub fn from_integers(v: &[i64]) -> Result<Self> {
        if v.len() != 26 || v[0] != 1 {
            return Err(Error::Integrity);
        }
        fn n(x: i64) -> Result<u8> {
            u8::try_from(x).map_err(|_| Error::Integrity)
        }
        fn b(v: &[i64]) -> Result<Option<Bound>> {
            match v[0] {
                0 if v[1..] == [0, 0, 0] => Ok(None),
                1 => Ok(Some(Bound {
                    earliest_ms: v[1],
                    latest_ms: v[2],
                    precision: Precision::from_code(v[3])?,
                })),
                _ => Err(Error::Integrity),
            }
        }
        let a = Self {
            categories: n(v[1])?,
            classification_state: n(v[2])?,
            confidence: n(v[3])?,
            retain: match v[4] {
                0 => false,
                1 => true,
                _ => return Err(Error::Integrity),
            },
            protected: match v[5] {
                0 => false,
                1 => true,
                _ => return Err(Error::Integrity),
            },
            factors: ImportanceFactors([
                n(v[6])?,
                n(v[7])?,
                n(v[8])?,
                n(v[9])?,
                n(v[10])?,
                n(v[11])?,
                n(v[12])?,
            ]),
            occurred_at: b(&v[13..17])?,
            validity: match v[17] {
                0 if b(&v[18..22])?.is_none() && b(&v[22..26])?.is_none() => Validity::Unknown,
                1 => Validity::Known {
                    from: b(&v[18..22])?.ok_or(Error::Integrity)?,
                    to: b(&v[22..26])?,
                },
                _ => return Err(Error::Integrity),
            },
        };
        a.validate()?;
        Ok(a)
    }
}
pub fn category_mask(categories: &[Category]) -> u8 {
    categories.iter().fold(0, |a, c| a | (1 << (*c as u8)))
}
impl MemoryCandidate {
    pub fn validate<'a>(&self, context: &'a ExtractionContext<'_>) -> Result<&'a str> {
        if self.scope != context.scope {
            return Err(Error::AuthorizationDenied);
        }
        self.assessment.validate()?;
        let text = context
            .material
            .get(self.span.start..self.span.end)
            .filter(|s| !s.is_empty())
            .ok_or(Error::InvalidInput)?;
        if self.evidence.is_empty()
            || self.evidence.len() > 16
            || self
                .evidence
                .iter()
                .any(|e| e.generation < 1 || !context.evidence.contains(e))
        {
            return Err(Error::InvalidInput);
        }
        if !self.evidence.contains(&context.primary) {
            return Err(Error::InvalidInput);
        }
        let valid_origin = match self.assertion {
            AssertionKind::UserAssertion => context.primary.kind == SourceKind::UserStatement,
            AssertionKind::ExtractedFact => matches!(
                context.primary.kind,
                SourceKind::RawEvent | SourceKind::ExternalDocument
            ),
            AssertionKind::FictionalSetting => context.primary.kind == SourceKind::FictionalSetting,
            AssertionKind::ModelInference => context.primary.kind != SourceKind::FictionalSetting,
        };
        if !valid_origin {
            return Err(Error::InvalidInput);
        }
        let has = |kind| self.evidence.iter().any(|e| e.kind == kind);
        match self.assertion {
            AssertionKind::ModelInference
                if !has(SourceKind::ModelOutput)
                    || !self.evidence.iter().any(|e| {
                        e.kind != SourceKind::ModelOutput && e.kind != SourceKind::FictionalSetting
                    })
                    || self.model_version.is_empty()
                    || self.prompt_version.is_empty() =>
            {
                return Err(Error::InvalidInput);
            }
            AssertionKind::UserAssertion
                if !has(SourceKind::UserStatement) || has(SourceKind::ModelOutput) =>
            {
                return Err(Error::InvalidInput);
            }
            AssertionKind::ExtractedFact
                if has(SourceKind::ModelOutput)
                    || has(SourceKind::FictionalSetting)
                    || !self.evidence.iter().any(|e| {
                        matches!(e.kind, SourceKind::RawEvent | SourceKind::ExternalDocument)
                    }) =>
            {
                return Err(Error::InvalidInput);
            }
            AssertionKind::FictionalSetting if !has(SourceKind::FictionalSetting) => {
                return Err(Error::InvalidInput);
            }
            _ => {}
        }
        if self.assertion != AssertionKind::FictionalSetting && has(SourceKind::FictionalSetting) {
            return Err(Error::InvalidInput);
        }
        Ok(text)
    }
}
/// Limited UTC syntax, unknown text remains unknown. Calendar buckets preserve uncertain boundaries.
pub fn normalize_time(s: &str) -> Result<Option<Bound>> {
    if let Some(s) = s.strip_prefix('@') {
        return Ok(Some(Bound::exact(
            s.parse().map_err(|_| Error::InvalidInput)?,
        )));
    }
    if let Some(s) = s.strip_prefix('?') {
        let (a, b) = s.split_once(':').ok_or(Error::InvalidInput)?;
        let b = Bound {
            earliest_ms: a.parse().map_err(|_| Error::InvalidInput)?,
            latest_ms: b.parse().map_err(|_| Error::InvalidInput)?,
            precision: Precision::Uncertain,
        };
        b.validate()?;
        return Ok(Some(b));
    }
    if !matches!(s.len(), 4 | 7 | 10) || !s.as_bytes()[0..4].iter().all(u8::is_ascii_digit) {
        return Ok(None);
    }
    let parts = s
        .split('-')
        .map(str::parse::<i64>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| Error::InvalidInput)?;
    let y = parts[0];
    let m = *parts.get(1).unwrap_or(&1);
    let d = *parts.get(2).unwrap_or(&1);
    fn leap(y: i64) -> bool {
        y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
    }
    fn dim(y: i64, m: i64) -> i64 {
        match m {
            2 => {
                if leap(y) {
                    29
                } else {
                    28
                }
            }
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }
    if !(1..=9998).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > dim(y, m) {
        return Err(Error::InvalidInput);
    }
    fn days(y: i64, m: i64, d: i64) -> i64 {
        let y = y - i64::from(m <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = m + if m > 2 { -3 } else { 9 };
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d - 1 - 719468
    }
    let start = days(y, m, d) * 86400000;
    let (end, precision) = match parts.len() {
        1 => (days(y + 1, 1, 1) * 86400000, Precision::Year),
        2 => (
            if m == 12 {
                days(y + 1, 1, 1)
            } else {
                days(y, m + 1, 1)
            } * 86400000,
            Precision::Month,
        ),
        3 => (start + 86400000, Precision::Day),
        _ => return Err(Error::InvalidInput),
    };
    Ok(Some(Bound {
        earliest_ms: start,
        latest_ms: end - 1,
        precision,
    }))
}
pub fn normalize_validity(s: &str) -> Result<Validity> {
    let Some((a, b)) = s.split_once('/') else {
        return Ok(Validity::Unknown);
    };
    let Some(from) = normalize_time(a)? else {
        return Ok(Validity::Unknown);
    };
    let to = if b == "*" {
        None
    } else {
        match normalize_time(b)? {
            Some(b) => Some(b),
            None => return Ok(Validity::Unknown),
        }
    };
    let v = Validity::Known { from, to };
    v.validate()?;
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a() -> CandidateAssessment {
        CandidateAssessment {
            categories: 1,
            classification_state: 0,
            confidence: 80,
            factors: ImportanceFactors([0; 7]),
            retain: false,
            protected: false,
            occurred_at: None,
            validity: Validity::Unknown,
        }
    }
    #[test]
    fn m02_importance_boundaries_reasons_protection_and_codec() {
        let mut x = a();
        assert_eq!(x.score(), 0);
        assert_eq!(x.level(), "Low");
        assert_eq!(x.reasons(), 0);
        for i in 0..7 {
            x.factors.0[i] = 4;
        }
        assert_eq!(x.score(), 100);
        assert_eq!(x.level(), "High");
        assert_eq!(x.reasons(), 127);
        assert!(x.protect(false).protected);
        assert!(a().protect(true).protected);
        let mut r = a();
        r.retain = true;
        assert!(r.protect(false).protected);
        x.factors.0 = [255; 7];
        assert_eq!(x.score(), 100);
        assert!(x.validate().is_err());
        x.factors.0[0] = 5;
        assert!(x.validate().is_err());
        x.factors.0 = [0; 7];
        x.confidence = 101;
        assert!(x.validate().is_err());
        x.confidence = 20;
        x.classification_state = 1;
        assert!(x.validate().is_ok());
        assert_eq!(
            CandidateAssessment::from_integers(&x.integers()).unwrap(),
            x
        );
        x.classification_state = 2;
        assert!(x.validate().is_err());
        x.categories = 0;
        assert!(x.validate().is_ok());
    }
    #[test]
    fn m02_temporal_precision_unknown_and_invalid_ranges() {
        for (s, p) in [
            ("@123", Precision::Millisecond),
            ("2025", Precision::Year),
            ("2025-02", Precision::Month),
            ("2024-02-29", Precision::Day),
            ("?10:20", Precision::Uncertain),
        ] {
            let b = normalize_time(s).unwrap().unwrap();
            assert_eq!(b.precision, p);
            if p != Precision::Millisecond {
                assert!(b.earliest_ms < b.latest_ms);
            }
        }
        assert_eq!(normalize_time("sometime").unwrap(), None);
        assert!(normalize_time("2025-02-29").is_err());
        assert!(normalize_time("?20:10").is_err());
        assert!(normalize_validity("@20/@10").is_err());
        assert!(normalize_validity("2025/2026").is_ok());
        assert_eq!(normalize_validity("unknown").unwrap(), Validity::Unknown);
    }
    #[test]
    fn m02_source_assertions_require_real_input_and_model_evidence() {
        let id = Id::from_bytes([1; 16]);
        let scope = Scope {
            tenant: id,
            space: id,
        };
        let e = |kind| CandidateEvidence {
            evidence: id,
            generation: 1,
            kind,
            completeness: Completeness::Complete,
            directness: Directness::Direct,
        };
        for (kind, assertion) in [
            (SourceKind::RawEvent, AssertionKind::ExtractedFact),
            (SourceKind::ExternalDocument, AssertionKind::ExtractedFact),
            (SourceKind::UserStatement, AssertionKind::UserAssertion),
            (
                SourceKind::FictionalSetting,
                AssertionKind::FictionalSetting,
            ),
        ] {
            let evidence = vec![e(kind)];
            let c = MemoryCandidate {
                scope,
                span: Span { start: 0, end: 1 },
                evidence: evidence.clone(),
                assertion,
                assessment: a(),
                model_version: String::new(),
                prompt_version: String::new(),
            };
            assert!(
                c.validate(&ExtractionContext {
                    scope,
                    primary: evidence[0],
                    material: "x",
                    evidence: &evidence
                })
                .is_ok()
            );
        }
        let evidence = vec![e(SourceKind::ModelOutput)];
        let mut c = MemoryCandidate {
            scope,
            span: Span { start: 0, end: 1 },
            evidence: evidence.clone(),
            assertion: AssertionKind::UserAssertion,
            assessment: a(),
            model_version: "synthetic-model-v1".into(),
            prompt_version: "synthetic-prompt-v1".into(),
        };
        assert!(
            c.validate(&ExtractionContext {
                scope,
                primary: evidence[0],
                material: "x",
                evidence: &evidence
            })
            .is_err()
        );
        c.assertion = AssertionKind::ModelInference;
        assert!(
            c.validate(&ExtractionContext {
                scope,
                primary: evidence[0],
                material: "x",
                evidence: &evidence
            })
            .is_err()
        );
        c.evidence.push(CandidateEvidence {
            evidence: Id::from_bytes([2; 16]),
            ..e(SourceKind::RawEvent)
        });
        assert!(
            c.validate(&ExtractionContext {
                scope,
                primary: c.evidence[0],
                material: "x",
                evidence: &c.evidence
            })
            .is_ok()
        );
        c.evidence.clear();
        assert!(
            c.validate(&ExtractionContext {
                scope,
                primary: evidence[0],
                material: "x",
                evidence: &[]
            })
            .is_err()
        );
    }
    #[test]
    fn m02_calendar_utc_numeric_oracles() {
        for (text, earliest, latest) in [
            ("1970-01-01", 0, 86399999),
            ("2024-02-29", 1709164800000, 1709251199999),
            ("2025-02", 1738368000000, 1740787199999),
            ("2025", 1735689600000, 1767225599999),
        ] {
            let b = normalize_time(text).unwrap().unwrap();
            assert_eq!(b.earliest_ms, earliest);
            assert_eq!(b.latest_ms, latest);
        }
        assert!(normalize_time("1900-02-29").is_err());
        assert!(normalize_time("2000-02-29").is_ok());
    }
}
