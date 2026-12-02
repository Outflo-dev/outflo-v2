// OUTFLŌ — THE MACHINE
// Owner: Canonical temporal interval mathematics.
//
// Intervals use half-open boundaries [start, end).
// Empty intervals retain their boundary coordinate.
// Calendar and civil-time semantics remain separate.
//
// Qualitative relationships:
// Allen, J. F. (1983).
// Maintaining Knowledge about Temporal Intervals.

use super::Instant;

use super::quantity::{
    Duration,
    TemporalDelta,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalError {
    ReversedBoundaries,
    OutsideInterval,
    OutsideDomain,
    InvalidPartition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntervalRelation {
    Before,
    Meets,
    Overlaps,
    Starts,
    During,
    Finishes,
    Equals,
    FinishedBy,
    Contains,
    StartedBy,
    OverlappedBy,
    MetBy,
    After,
}

impl IntervalRelation {
    pub const fn inverse(self) -> Self {
        match self {
            Self::Before => Self::After,
            Self::Meets => Self::MetBy,
            Self::Overlaps => Self::OverlappedBy,
            Self::Starts => Self::StartedBy,
            Self::During => Self::Contains,
            Self::Finishes => Self::FinishedBy,
            Self::Equals => Self::Equals,
            Self::FinishedBy => Self::Finishes,
            Self::Contains => Self::During,
            Self::StartedBy => Self::Starts,
            Self::OverlappedBy => Self::Overlaps,
            Self::MetBy => Self::Meets,
            Self::After => Self::Before,
        }
    }
}

/// Ordered finite temporal boundaries.
///
/// Membership includes start and excludes end.
/// Duration is the exact distance between boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    start: Instant,
    end: Instant,
}

impl Interval {
    pub fn new(
        start: Instant,
        end: Instant,
    ) -> Result<Self, IntervalError> {
        if start > end {
            return Err(IntervalError::ReversedBoundaries);
        }

        Ok(Self { start, end })
    }

    pub fn from_start(
        start: Instant,
        duration: Duration,
    ) -> Result<Self, IntervalError> {
        let end = duration.advance(start)
            .ok_or(IntervalError::OutsideDomain)?;

        Ok(Self { start, end })
    }

    pub fn until(
        end: Instant,
        duration: Duration,
    ) -> Result<Self, IntervalError> {
        let start = duration.retreat(end)
            .ok_or(IntervalError::OutsideDomain)?;

        Ok(Self { start, end })
    }

    pub const fn start(self) -> Instant {
        self.start
    }

    pub const fn end(self) -> Instant {
        self.end
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    pub fn duration(self) -> Duration {
        Duration::between(self.start, self.end)
    }

    pub fn contains(self, instant: Instant) -> bool {
        self.start <= instant && instant < self.end
    }

    /// Set containment.
    ///
    /// The empty set is contained by every interval.
    pub fn contains_interval(self, other: Self) -> bool {
        other.is_empty()
            || (
                self.start <= other.start
                && other.end <= self.end
            )
    }

    /// Allen's thirteen relationships apply to
    /// intervals having strictly positive duration.
    ///
    /// Empty intervals return None.
    pub fn relation(self, other: Self)
        -> Option<IntervalRelation>
    {
        use IntervalRelation::*;

        if self.is_empty() || other.is_empty() {
            return None;
        }

        let (a, b) = (self.start, self.end);
        let (c, d) = (other.start, other.end);

        let relation = if b < c {
            Before
        } else if b == c {
            Meets
        } else if a > d {
            After
        } else if a == d {
            MetBy
        } else if a == c {
            if b < d {
                Starts
            } else if b > d {
                StartedBy
            } else {
                Equals
            }
        } else if b == d {
            if a > c {
                Finishes
            } else {
                FinishedBy
            }
        } else if a < c {
            if b < d {
                Overlaps
            } else {
                Contains
            }
        } else if b < d {
            During
        } else {
            OverlappedBy
        };

        Some(relation)
    }

    /// Positive-duration intersection.
    ///
    /// Meeting boundaries alone do not overlap.
    pub fn intersection(self, other: Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);

        if start < end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.intersection(other).is_some()
    }

    /// Smallest interval containing both sets.
    ///
    /// Empty intervals contribute no membership.
    pub fn hull(self, other: Self) -> Option<Self> {
        match (self.is_empty(), other.is_empty()) {
            (true, true) => None,
            (true, false) => Some(other),
            (false, true) => Some(self),
            (false, false) => Some(Self {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            }),
        }
    }

    /// Exact normalized union.
    ///
    /// Returns zero, one, or two ordered intervals.
    /// Adjacent intervals are merged.
    pub fn union(self, other: Self) -> Vec<Self> {
        if self.is_empty() && other.is_empty() {
            return Vec::new();
        }

        if self.is_empty() {
            return vec![other];
        }

        if other.is_empty() {
            return vec![self];
        }

        let (first, second) =
            if self.start <= other.start {
                (self, other)
            } else {
                (other, self)
            };

        if first.end >= second.start {
            vec![Self {
                start: first.start,
                end: first.end.max(second.end),
            }]
        } else {
            vec![first, second]
        }
    }

    /// Exact set difference: self minus other.
    ///
    /// Returns zero, one, or two ordered intervals.
    pub fn difference(self, other: Self) -> Vec<Self> {
        if self.is_empty() {
            return Vec::new();
        }

        let Some(shared) = self.intersection(other) else {
            return vec![self];
        };

        let mut result = Vec::with_capacity(2);

        if self.start < shared.start {
            result.push(Self {
                start: self.start,
                end: shared.start,
            });
        }

        if shared.end < self.end {
            result.push(Self {
                start: shared.end,
                end: self.end,
            });
        }

        result
    }

    /// Positive-duration unoccupied space between
    /// two nonempty, disjoint intervals.
    pub fn gap(self, other: Self) -> Option<Self> {
        if self.is_empty() || other.is_empty() {
            return None;
        }

        if self.end < other.start {
            Some(Self {
                start: self.end,
                end: other.start,
            })
        } else if other.end < self.start {
            Some(Self {
                start: other.end,
                end: self.start,
            })
        } else {
            None
        }
    }

    /// Translate both boundaries by one exact delta.
    pub fn translated(
        self,
        delta: TemporalDelta,
    ) -> Result<Self, IntervalError> {
        let start = delta.apply(self.start)
            .ok_or(IntervalError::OutsideDomain)?;

        let end = delta.apply(self.end)
            .ok_or(IntervalError::OutsideDomain)?;

        Ok(Self { start, end })
    }

    /// Split at any boundary within the closed
    /// boundary span, including either endpoint.
    pub fn split_at(
        self,
        boundary: Instant,
    ) -> Result<(Self, Self), IntervalError> {
        if boundary < self.start || boundary > self.end {
            return Err(IntervalError::OutsideInterval);
        }

        Ok((
            Self {
                start: self.start,
                end: boundary,
            },
            Self {
                start: boundary,
                end: self.end,
            },
        ))
    }

    /// Resolve one member of a balanced partition.
    ///
    /// No allocation proportional to count.
    ///
    /// The first remainder partitions receive one
    /// additional Outflosecond.
    ///
    /// All members are nonempty.
    /// Their union reconstructs the original interval.
    pub fn partition_at(
        self,
        count: u128,
        index: u128,
    ) -> Result<Self, IntervalError> {
        let length = self.duration().outfloseconds();

        if count == 0 || count > length || index >= count {
            return Err(IntervalError::InvalidPartition);
        }

        let quotient = length / count;
        let remainder = length % count;

        let offset = |i: u128| {
            quotient * i + i.min(remainder)
        };

        let start = self.start.advance(offset(index))
            .ok_or(IntervalError::OutsideDomain)?;

        let end = self.start.advance(offset(index + 1))
            .ok_or(IntervalError::OutsideDomain)?;

        Ok(Self { start, end })
    }
}

mod set;
mod relation;

pub use set::{
    CoordinateSpan,
    CoordinateSet,
};

pub use relation::{
    RelationSet,
    ALL_RELATIONS,
};
