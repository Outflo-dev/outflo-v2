// OUTFLŌ — THE MACHINE
// Owner: Composition of indexed recurrence results.
//
// Canonical coordinates may coincide.
// Independent occurrence identities remain distinct.
// All evaluation is explicitly bounded.

use std::collections::BTreeMap;

use super::{
    FixedRecurrence,
    RecurrenceError,
};

use super::super::Instant;

#[cfg(feature = "human-civil")]
use super::{
    CivilRecurrence,
    CivilOccurrence,
    CivilRecurrenceError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundOperation {
    Union,
    Intersection,
    Difference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecurrenceSlice {
    Fixed {
        rule: FixedRecurrence,
        start: u128,
        end: u128,
    },

    #[cfg(feature = "human-civil")]
    Civil {
        rule: CivilRecurrence,
        start: i64,
        end: i64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceIndex {
    Fixed(u128),

    #[cfg(feature = "human-civil")]
    Civil(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedOccurrence {
    Fixed(Instant),

    #[cfg(feature = "human-civil")]
    Civil(CivilOccurrence),
}

impl ResolvedOccurrence {
    pub fn selected(self) -> Vec<Instant> {
        match self {
            Self::Fixed(instant) => vec![instant],

            #[cfg(feature = "human-civil")]
            Self::Civil(occurrence) => occurrence.selected(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceEvidence {
    pub branch: usize,
    pub index: OccurrenceIndex,
    pub result: ResolvedOccurrence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundOccurrence {
    pub instant: Instant,
    pub evidence: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundResult {
    pub evidence: Vec<OccurrenceEvidence>,
    pub selected: Vec<CompoundOccurrence>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundError {
    EmptyRules,

    InvalidRange {
        branch: usize,
    },

    BudgetExceeded,

    Fixed {
        branch: usize,
        index: u128,
        error: RecurrenceError,
    },

    #[cfg(feature = "human-civil")]
    Civil {
        branch: usize,
        index: i64,
        error: CivilRecurrenceError,
    },
}

impl RecurrenceSlice {
    fn evaluation_count(
        &self,
        branch: usize,
    ) -> Result<u128, CompoundError> {
        match self {
            Self::Fixed { start, end, .. } => {
                end.checked_sub(*start)
                    .ok_or(
                        CompoundError::InvalidRange { branch }
                    )?
                    .checked_add(1)
                    .ok_or(CompoundError::BudgetExceeded)
            }

            #[cfg(feature = "human-civil")]
            Self::Civil { start, end, .. } => {
                if start > end {
                    return Err(
                        CompoundError::InvalidRange { branch }
                    );
                }

                Ok(
                    (
                        i128::from(*end)
                        - i128::from(*start)
                        + 1
                    ) as u128
                )
            }
        }
    }
}

/// Compose inclusive, explicitly bounded index ranges.
///
/// The budget counts attempted indexes, including skips.
/// Every resolved source occurrence remains inspectable.
/// Selected coordinates are unique and ordered.
///
/// Difference means branch zero minus every other branch.
/// Intersection requires participation from every branch.
/// A failed resolution invalidates the complete operation.
pub fn compose_recurrences(
    rules: &[RecurrenceSlice],
    operation: CompoundOperation,
    max_evaluations: usize,
) -> Result<CompoundResult, CompoundError> {
    if rules.is_empty() {
        return Err(CompoundError::EmptyRules);
    }

    let mut total = 0u128;

    for (branch, rule) in rules.iter().enumerate() {
        total = total.checked_add(
            rule.evaluation_count(branch)?
        ).ok_or(CompoundError::BudgetExceeded)?;

        if total > max_evaluations as u128 {
            return Err(CompoundError::BudgetExceeded);
        }
    }

    let mut evidence: Vec<OccurrenceEvidence> = Vec::new();

    let mut coordinates:
        BTreeMap<Instant, Vec<usize>> =
        BTreeMap::new();

    {
        let mut record = |entry: OccurrenceEvidence| {
            let position = evidence.len();

            for instant in entry.result.selected() {
                coordinates.entry(instant)
                    .or_default()
                    .push(position);
            }

            evidence.push(entry);
        };

        for (branch, slice) in rules.iter().enumerate() {
            match slice {
                RecurrenceSlice::Fixed {
                    rule, start, end,
                } => {
                    for index in *start..=*end {
                        let instant = rule.occurrence(index)
                            .map_err(|error| {
                                CompoundError::Fixed {
                                    branch,
                                    index,
                                    error,
                                }
                            })?;

                        record(OccurrenceEvidence {
                            branch,
                            index: OccurrenceIndex::Fixed(index),
                            result: ResolvedOccurrence::Fixed(
                                instant
                            ),
                        });
                    }
                }

                #[cfg(feature = "human-civil")]
                RecurrenceSlice::Civil {
                    rule, start, end,
                } => {
                    for index in *start..=*end {
                        let occurrence = rule.occurrence(index)
                            .map_err(|error| {
                                CompoundError::Civil {
                                    branch,
                                    index,
                                    error,
                                }
                            })?;

                        record(OccurrenceEvidence {
                            branch,
                            index: OccurrenceIndex::Civil(index),
                            result: ResolvedOccurrence::Civil(
                                occurrence
                            ),
                        });
                    }
                }
            }
        }
    }

    let selected = coordinates.into_iter()
        .filter_map(|(instant, links)| {
            // Evidence is recorded in branch order.
            // Coincident indexes within one branch do
            // not increase its participation count.
            let participants = 1 + links.windows(2)
                .filter(|pair| {
                    evidence[pair[0]].branch
                        != evidence[pair[1]].branch
                })
                .count();

            let include = match operation {
                CompoundOperation::Union => true,

                CompoundOperation::Intersection => {
                    participants == rules.len()
                }

                CompoundOperation::Difference => {
                    participants == 1
                        && evidence[links[0]].branch == 0
                }
            };

            include.then_some(CompoundOccurrence {
                instant,
                evidence: links,
            })
        })
        .collect();

    Ok(CompoundResult {
        evidence,
        selected,
    })
}
