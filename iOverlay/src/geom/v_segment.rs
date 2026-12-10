use crate::core::overlay::ContourDirection;
use core::cmp::Ordering;
use i_float::int::number::int::IntNumber;
use i_float::int::number::wide_int::WideIntNumber;
use i_float::int::point::IntPoint;
use i_float::triangle::Triangle;
use i_tree::{Expiration, ExpiredKey};

pub(crate) trait VerticalOrderData: Copy + Ord + Send + Sync {
    fn forward(main_direction: ContourDirection) -> Self;

    #[inline(always)]
    fn rev(self) -> Self {
        self
    }

    #[inline(always)]
    fn cmp_segments<I: IntNumber>(segment: &VSegment<I, Self>, other: &VSegment<I, Self>) -> Ordering {
        segment.is_under_segment_order(other)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct NoOverlap;

impl VerticalOrderData for NoOverlap {
    #[inline(always)]
    fn forward(_main_direction: ContourDirection) -> Self {
        Self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AllowOverlap {
    Lower,
    Upper,
}

impl VerticalOrderData for AllowOverlap {
    #[inline(always)]
    fn forward(main_direction: ContourDirection) -> Self {
        // we wish outer contours will be upper then inner
        match main_direction {
            ContourDirection::Clockwise => Self::Lower,
            ContourDirection::CounterClockwise => Self::Upper,
        }
    }

    #[inline(always)]
    fn rev(self) -> Self {
        match self {
            Self::Lower => Self::Upper,
            Self::Upper => Self::Lower,
        }
    }

    #[inline(always)]
    fn cmp_segments<I: IntNumber>(segment: &VSegment<I, Self>, other: &VSegment<I, Self>) -> Ordering {
        let order = segment.is_under_segment_order(other);
        if order == Ordering::Equal && segment.a.x.max(other.a.x) < segment.b.x.min(other.b.x) {
            segment
                .cmp_by_angle(other)
                .then_with(|| segment.data.cmp(&other.data))
        } else {
            order
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct VSegment<I: IntNumber, D: VerticalOrderData> {
    pub(crate) a: IntPoint<I>,
    pub(crate) b: IntPoint<I>,
    pub(crate) data: D,
}

impl<I: IntNumber, D: VerticalOrderData> VSegment<I, D> {
    #[inline(always)]
    fn is_under_segment_order(&self, other: &Self) -> Ordering {
        match self.a.cmp(&other.a) {
            Ordering::Less => Triangle::clock_order(self.a, other.a, self.b),
            Ordering::Equal => Triangle::clock_order(self.a, other.b, self.b),
            Ordering::Greater => Triangle::clock_order(other.a, other.b, self.a),
        }
    }

    #[inline(always)]
    pub(crate) fn is_under_point_order(&self, p: IntPoint<I>) -> Ordering {
        debug_assert!(self.a.x <= p.x && p.x <= self.b.x);
        debug_assert!(p != self.a && p != self.b);

        Triangle::clock_order(self.a, p, self.b)
    }

    #[inline(always)]
    pub(crate) fn is_under_segment(&self, other: &Self) -> bool {
        match self.a.cmp(&other.a) {
            Ordering::Less => Triangle::is_clockwise(self.a, other.a, self.b),
            Ordering::Equal => Triangle::is_clockwise(self.a, other.b, self.b),
            Ordering::Greater => Triangle::is_clockwise(other.a, other.b, self.a),
        }
    }

    #[inline(always)]
    pub(crate) fn cmp_by_angle(&self, other: &Self) -> Ordering {
        // sort angles counterclockwise
        // debug_assert!(self.a == other.a);
        let v0 = self.b - self.a;
        let v1 = other.b - other.a;
        let cross = v0.cross_product(v1);
        I::Wide::ZERO.cmp(&cross)
    }
}

pub(crate) trait BottomSegment<I: IntNumber, D: VerticalOrderData> {
    fn update_if_under(&mut self, segment: VSegment<I, D>);
}

impl<I: IntNumber, D: VerticalOrderData> BottomSegment<I, D> for Option<VSegment<I, D>> {
    #[inline(always)]
    fn update_if_under(&mut self, segment: VSegment<I, D>) {
        if let Some(best) = self {
            if segment.is_under_segment(best) {
                *best = segment
            }
        } else {
            *self = Some(segment);
        }
    }
}

impl<I: IntNumber, D: VerticalOrderData> PartialOrd<Self> for VSegment<I, D> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<I: IntNumber, D: VerticalOrderData> Ord for VSegment<I, D> {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        D::cmp_segments(self, other)
    }
}

impl<I: IntNumber + Expiration, D: VerticalOrderData> ExpiredKey<I> for VSegment<I, D> {
    #[inline]
    fn expiration(&self) -> I {
        self.b.x
    }
}

#[cfg(test)]
mod tests {
    use crate::geom::v_segment::{NoOverlap, VSegment};
    use core::cmp::Ordering;
    use i_float::int::point::IntPoint;

    #[test]
    fn test_00() {
        let p = IntPoint::new(-10, 10);
        let s = VSegment {
            a: IntPoint::new(-10, -10),
            b: IntPoint::new(10, -10),
            data: NoOverlap,
        };
        let order = s.is_under_point_order(p);
        assert_eq!(order, Ordering::Less);
    }
}
