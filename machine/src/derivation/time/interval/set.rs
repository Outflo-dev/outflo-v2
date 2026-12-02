// OUTFLŌ — THE MACHINE
// Owner: Temporal coordinate membership and sets.
//
// Interval owns elapsed boundary relationships.
// CoordinateSpan owns discrete coordinate membership.
//
// Open, closed and unbounded input boundaries
// normalize into inclusive canonical membership.
//
// Unbounded means unrestricted within the Clock,
// not mathematical infinity.

use std::ops::Bound;

use super::{Interval, IntervalError};

use super::super::{
    Instant,
    quantity::{TemporalDelta, WideCount},
};

/// Nonempty inclusive span of canonical coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordinateSpan {
    first: Instant,
    last: Instant,
}

impl CoordinateSpan {
    pub fn new(
        first: Instant,
        last: Instant,
    ) -> Result<Self, IntervalError> {
        if first > last {
            return Err(IntervalError::ReversedBoundaries);
        }

        Ok(Self { first, last })
    }

    pub fn from_bounds(
        lower: Bound<Instant>,
        upper: Bound<Instant>,
    ) -> Result<Option<Self>, IntervalError> {
        use Bound::*;

        let lower_coordinate = match lower {
            Included(value) | Excluded(value) => Some(value),
            Unbounded => None,
        };

        let upper_coordinate = match upper {
            Included(value) | Excluded(value) => Some(value),
            Unbounded => None,
        };

        if let (Some(a), Some(b)) =
            (lower_coordinate, upper_coordinate)
        {
            if a > b {
                return Err(IntervalError::ReversedBoundaries);
            }
        }

        let first = match lower {
            Included(value) => Some(value),
            Excluded(value) => value.advance(1),
            Unbounded => Some(Instant::MIN),
        };

        let last = match upper {
            Included(value) => Some(value),
            Excluded(value) => value.retreat(1),
            Unbounded => Some(Instant::MAX),
        };

        match (first, last) {
            (Some(first), Some(last)) if first <= last => {
                Ok(Some(Self { first, last }))
            }

            _ => Ok(None),
        }
    }

    pub const fn first(self) -> Instant {
        self.first
    }

    pub const fn last(self) -> Instant {
        self.last
    }

    pub fn contains(self, instant: Instant) -> bool {
        self.first <= instant && instant <= self.last
    }

    pub fn cardinality(self) -> WideCount {
        let distance = self.first.distance(self.last);

        match distance.checked_add(1) {
            Some(count) => WideCount::from_u128(count),

            // Entire canonical coordinate domain.
            None => WideCount::from_limbs([0, 0, 1, 0]),
        }
    }

    pub fn from_interval(interval: Interval) -> Option<Self> {
        if interval.is_empty() {
            return None;
        }

        Some(Self {
            first: interval.start(),
            last: interval.end().retreat(1)?,
        })
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        let first = self.first.max(other.first);
        let last = self.last.min(other.last);

        if first <= last {
            Some(Self { first, last })
        } else {
            None
        }
    }

    pub fn translated(
        self,
        delta: TemporalDelta,
    ) -> Result<Self, IntervalError> {
        Ok(Self {
            first: delta.apply(self.first)
                .ok_or(IntervalError::OutsideDomain)?,

            last: delta.apply(self.last)
                .ok_or(IntervalError::OutsideDomain)?,
        })
    }
}

/// Normalized collection of coordinate spans.
///
/// Invariants:
/// - Every span is nonempty.
/// - Spans are ordered.
/// - Spans never overlap.
/// - Adjacent spans are merged.
/// - Each coordinate participates at most once.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoordinateSet {
    spans: Vec<CoordinateSpan>,
}

impl CoordinateSet {
    pub fn new(mut spans: Vec<CoordinateSpan>) -> Self {
        spans.sort_unstable_by_key(|span| span.first);

        let mut normalized: Vec<CoordinateSpan> =
            Vec::with_capacity(spans.len());

        for span in spans {
            if let Some(previous) = normalized.last_mut() {
                let touches =
                    span.first <= previous.last
                    || previous.last.advance(1)
                        == Some(span.first);

                if touches {
                    previous.last =
                        previous.last.max(span.last);

                    continue;
                }
            }

            normalized.push(span);
        }

        Self {
            spans: normalized,
        }
    }

    pub fn full() -> Self {
        Self {
            spans: vec![CoordinateSpan {
                first: Instant::MIN,
                last: Instant::MAX,
            }],
        }
    }

    pub fn from_intervals(intervals: &[Interval]) -> Self {
        Self::new(
            intervals.iter()
                .copied()
                .filter_map(CoordinateSpan::from_interval)
                .collect()
        )
    }

    pub fn spans(&self) -> &[CoordinateSpan] {
        &self.spans
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    pub fn contains(&self, instant: Instant) -> bool {
        let index = self.spans.partition_point(|span| {
            span.first <= instant
        });

        index != 0
            && self.spans[index - 1].contains(instant)
    }

    /// Exact coordinate cardinality.
    ///
    /// Cardinality is not elapsed duration.
    pub fn cardinality(&self) -> WideCount {
        if self.spans.len() == 1 {
            return self.spans[0].cardinality();
        }

        // Multiple normalized spans necessarily
        // leave at least one coordinate unoccupied.
        // Their total cardinality fits in u128.
        let total = self.spans.iter()
            .map(|span| {
                span.first.distance(span.last) + 1
            })
            .sum::<u128>();

        WideCount::from_u128(total)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self::new(
            self.spans.iter()
                .chain(other.spans.iter())
                .copied()
                .collect()
        )
    }

    /// Linear sweep over two normalized collections.
    pub fn intersection(&self, other: &Self) -> Self {
        let mut result = Vec::new();

        let mut i = 0;
        let mut j = 0;

        while i < self.spans.len() && j < other.spans.len() {
            let a = self.spans[i];
            let b = other.spans[j];

            if let Some(shared) = a.intersection(b) {
                result.push(shared);
            }

            if a.last <= b.last {
                i += 1;
            }

            if b.last <= a.last {
                j += 1;
            }
        }

        Self { spans: result }
    }

    /// Linear subtraction over normalized collections.
    pub fn difference(&self, other: &Self) -> Self {
        let mut result = Vec::new();
        let mut j = 0;

        for &a in &self.spans {
            while j < other.spans.len()
                && other.spans[j].last < a.first
            {
                j += 1;
            }

            let mut cursor = Some(a.first);

            while j < other.spans.len()
                && other.spans[j].first <= a.last
            {
                let b = other.spans[j];

                let Some(first) = cursor else {
                    break;
                };

                if b.first > first {
                    result.push(CoordinateSpan {
                        first,

                        last: b.first.retreat(1)
                            .expect("ordered subtraction boundary"),
                    });
                }

                if b.last >= a.last {
                    cursor = None;
                    break;
                }

                cursor = b.last.advance(1);
                j += 1;
            }

            if let Some(first) = cursor {
                result.push(CoordinateSpan {
                    first,
                    last: a.last,
                });
            }
        }

        Self { spans: result }
    }

    pub fn symmetric_difference(&self, other: &Self) -> Self {
        self.difference(other)
            .union(&other.difference(self))
    }

    pub fn complement(&self) -> Self {
        Self::full().difference(self)
    }

    pub fn is_subset(&self, other: &Self) -> bool {
        self.difference(other).is_empty()
    }

    pub fn is_disjoint(&self, other: &Self) -> bool {
        self.intersection(other).is_empty()
    }

    pub fn translated(
        &self,
        delta: TemporalDelta,
    ) -> Result<Self, IntervalError> {
        let spans = self.spans.iter()
            .map(|span| span.translated(delta))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { spans })
    }
}
