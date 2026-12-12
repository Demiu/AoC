use std::ops::{Range, RangeInclusive, Sub};

use arrayvec::ArrayVec;
use num::One;

pub trait Intersect<Rhs: ?Sized = Self>: Sized {
    // associated type defaults are unstable
    // see issue #29661 <https://github.com/rust-lang/rust/issues/29661>
    type Output; // = Self;

    fn intersect_with(&self, other: &Rhs) -> Option<Self::Output>;
}

pub trait Union<Rhs: ?Sized = Self>: Sized {
    // associated type defaults are unstable
    // see issue #29661 <https://github.com/rust-lang/rust/issues/29661>
    type Output; // = Self;

    fn union_with(&self, other: &Rhs) -> Self::Output;
}

// Derived impl for slices of intersectable types
// Returns an Some of Vec of results of all intersections (including None's) or None if there aren't any
impl<T, U> Intersect<[U]> for T
where
    T: Intersect<U>,
{
    type Output = Vec<Option<T::Output>>;

    fn intersect_with(&self, other: &[U]) -> Option<Self::Output> {
        Some(
            other
                .iter()
                .map(|u| self.intersect_with(u))
                .collect::<Vec<_>>(),
        )
        // TODO is this wrong? flip it?
        .filter(Vec::is_empty)
    }
}

impl<const N: usize, T> Intersect for ArrayVec<T, N>
where
    T: PartialEq + Clone,
{
    type Output = Self;

    fn intersect_with(&self, other: &Self) -> Option<Self::Output> {
        let out: Self = self.iter().filter(|x| other.contains(x)).cloned().collect();
        (!out.is_empty()).then_some(out)
    }
}

impl<Idx> Intersect for RangeInclusive<Idx>
where
    Idx: Ord + Copy,
{
    type Output = Self;

    fn intersect_with(&self, other: &Self) -> Option<Self::Output> {
        if self.start() > other.end() || other.start() > self.end() {
            None
        } else {
            let start = *self.start().max(other.start());
            let end = *self.end().min(other.end());
            Some(start..=end)
        }
    }
}

impl<Idx> Intersect<Range<Idx>> for RangeInclusive<Idx>
where
    Idx: Ord + Copy + One + Sub<Output = Idx>,
{
    type Output = Self;

    fn intersect_with(&self, other: &Range<Idx>) -> Option<Self::Output> {
        let start = *self.start().max(&other.start);
        let end = *self.end().min(&(other.end - Idx::one()));
        let range = start..=end;
        if range.is_empty() { None } else { Some(range) }
    }
}

impl<Idx> Union for RangeInclusive<Idx>
where
    Idx: Ord + Copy,
    RangeInclusive<Idx>: Iterator,
{
    type Output = Option<Self>;

    fn union_with(&self, other: &Self) -> Self::Output {
        // Trying to take 3 elems, but but can only take exactly 2
        // so a.end and b.start are touching
        let adjacent = |a: &Self, b: &Self| (*a.end()..=*b.start()).take(3).count() == 2;
        let overlap = self.start() <= other.end() && other.start() <= self.end();
        if !(overlap || adjacent(self, other) || adjacent(other, self)) {
            None
        } else {
            let start = *self.start().min(other.start());
            let end = *self.end().max(other.end());
            Some(start..=end)
        }
    }
}
