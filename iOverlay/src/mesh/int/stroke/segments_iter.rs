use core::iter::Chain;
use i_float::int::{number::int::IntNumber, point::IntPoint};

pub(super) struct StrokeSegmentsIter<It, I: IntNumber> {
    iter: Chain<It, core::option::IntoIter<IntPoint<I>>>,
    previous: IntPoint<I>,
}

impl<I: IntNumber, It: Iterator<Item = IntPoint<I>>> StrokeSegmentsIter<It, I> {
    pub(super) fn new(mut iter: It, closed: bool) -> Option<Self> {
        let first = iter.next()?;
        Some(Self {
            iter: iter.chain(closed.then_some(first)),
            previous: first,
        })
    }
}

impl<I: IntNumber, It: Iterator<Item = IntPoint<I>>> Iterator for StrokeSegmentsIter<It, I> {
    type Item = (IntPoint<I>, IntPoint<I>);

    fn next(&mut self) -> Option<Self::Item> {
        let a = self.previous;
        let b = self.iter.find(|&p| p != a)?;
        self.previous = b;
        Some((a, b))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.iter.size_hint().1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_duplicates_but_keeps_collinear_points_and_reversals() {
        let a = IntPoint::new(0, 0);
        let b = IntPoint::new(1, 0);
        let c = IntPoint::new(2, 0);
        let path = [a, a, b, b, c, b, b];
        let iter = StrokeSegmentsIter::new(path.into_iter(), false).unwrap();
        assert!(iter.eq([(a, b), (b, c), (c, b)]));
    }

    #[test]
    fn closes_once_even_with_an_explicit_closing_point() {
        let a = IntPoint::new(0, 0);
        let b = IntPoint::new(1, 0);
        let c = IntPoint::new(1, 1);
        let path = [a, b, c, a, a];
        for n in 3..=5 {
            let iter = StrokeSegmentsIter::new(path[..n].iter().copied(), true).unwrap();
            assert_eq!(iter.size_hint(), (0, Some(n)));
            assert!(iter.eq([(a, b), (b, c), (c, a)]));
        }
    }

    #[test]
    fn skips_paths_without_a_distinct_pair() {
        let path = [IntPoint::new(0, 0); 3];
        for closed in [false, true] {
            for n in 0..=path.len() {
                let iter = StrokeSegmentsIter::new(path[..n].iter().copied(), closed);
                assert!(iter.into_iter().flatten().next().is_none());
            }
        }
    }
}
