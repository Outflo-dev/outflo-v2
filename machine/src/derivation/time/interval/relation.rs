// OUTFLŌ — THE MACHINE
// Owner: Qualitative temporal relationship composition.
//
// Allen interval algebra.
// All thirteen basic relations and their disjunctions.
//
// Derive composition from the existing relation owner.
// Do not maintain an independent hand-written table.

use std::sync::OnceLock;

use super::{Interval, IntervalRelation};
use super::super::Instant;

pub const ALL_RELATIONS: [IntervalRelation; 13] = [
    IntervalRelation::Before,
    IntervalRelation::Meets,
    IntervalRelation::Overlaps,
    IntervalRelation::Starts,
    IntervalRelation::During,
    IntervalRelation::Finishes,
    IntervalRelation::Equals,
    IntervalRelation::FinishedBy,
    IntervalRelation::Contains,
    IntervalRelation::StartedBy,
    IntervalRelation::OverlappedBy,
    IntervalRelation::MetBy,
    IntervalRelation::After,
];

const ALL_BITS: u16 = (1 << 13) - 1;

fn index(relation: IntervalRelation) -> usize {
    ALL_RELATIONS.iter()
        .position(|value| *value == relation)
        .expect("complete basic relation family")
}

fn bit(relation: IntervalRelation) -> u16 {
    1u16 << index(relation)
}

/// Set of possible qualitative interval relationships.
///
/// Thirteen basic relations produce 8192 possible
/// relation sets, including the empty relation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RelationSet(u16);

impl RelationSet {
    pub const EMPTY: Self = Self(0);

    pub const ALL: Self = Self(ALL_BITS);

    pub fn singleton(relation: IntervalRelation) -> Self {
        Self(bit(relation))
    }

    pub fn from_relations(relations: &[IntervalRelation]) -> Self {
        let mut result = Self::EMPTY;

        for &relation in relations {
            result = result.union(Self::singleton(relation));
        }

        result
    }

    pub fn contains(self, relation: IntervalRelation) -> bool {
        self.0 & bit(relation) != 0
    }

    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn relations(self) -> impl Iterator<Item = IntervalRelation> {
        ALL_RELATIONS.into_iter()
            .filter(move |relation| self.contains(*relation))
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub const fn complement(self) -> Self {
        Self(ALL_BITS ^ self.0)
    }

    pub fn inverse(self) -> Self {
        let mut result = Self::EMPTY;

        for relation in self.relations() {
            result = result.union(
                Self::singleton(relation.inverse())
            );
        }

        result
    }

    /// Compose A-to-B with B-to-C.
    ///
    /// The result describes every qualitatively
    /// possible A-to-C relationship.
    ///
    /// It does not assert a specific third relationship
    /// without sufficient additional evidence.
    pub fn compose(self, next: Self) -> Self {
        let table = composition_table();

        let mut result = 0u16;

        for a in self.relations() {
            for b in next.relations() {
                result |= table[index(a)][index(b)];
            }
        }

        Self(result)
    }
}

impl IntervalRelation {
    pub fn compose(self, next: Self) -> RelationSet {
        RelationSet::singleton(self)
            .compose(RelationSet::singleton(next))
    }
}

fn composition_table() -> &'static [[u16; 13]; 13] {
    static TABLE: OnceLock<[[u16; 13]; 13]> = OnceLock::new();

    TABLE.get_or_init(|| {
        let mut table = [[0u16; 13]; 13];

        // Three intervals have six endpoints.
        // Every possible weak ordering of those
        // endpoints fits into six ordered ranks.
        //
        // Enumerating all positive-duration intervals
        // over six ranks therefore covers every
        // possible qualitative composition.

        let mut intervals = Vec::with_capacity(15);

        for start in 0i128..6 {
            for end in start + 1..6 {
                intervals.push(
                    Interval::new(
                        Instant::from_coordinate(start),
                        Instant::from_coordinate(end),
                    ).expect("ordered rank interval")
                );
            }
        }

        for &a in &intervals {
            for &b in &intervals {
                for &c in &intervals {
                    let ab = a.relation(b).unwrap();
                    let bc = b.relation(c).unwrap();
                    let ac = a.relation(c).unwrap();

                    table[index(ab)][index(bc)] |= bit(ac);
                }
            }
        }

        table
    })
}
