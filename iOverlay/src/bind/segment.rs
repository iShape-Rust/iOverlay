use crate::geom::v_segment::{VSegment, VerticalOrderData};
use crate::vector::edge::DataVectorPath;
use alloc::vec::Vec;
use i_float::int::number::int::IntNumber;
use i_float::int::point::IntPoint;
use i_shape::int::path::IntPath;

#[derive(Debug, Clone, Copy)]
pub(crate) struct ContourIndex {
    data: usize,
}

impl ContourIndex {
    pub(crate) const EMPTY: ContourIndex = ContourIndex { data: usize::MAX };

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.data == usize::MAX
    }

    #[inline]
    pub(crate) fn is_hole(&self) -> bool {
        self.data & 1 == 1
    }

    #[inline]
    pub(crate) fn index(&self) -> usize {
        self.data >> 1
    }

    #[inline]
    pub(crate) fn new_hole(index: usize) -> Self {
        Self {
            data: (index << 1) | 1,
        }
    }

    #[inline]
    pub(crate) fn new_shape(index: usize) -> Self {
        Self { data: index << 1 }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct IdSegment<I: IntNumber, D: VerticalOrderData> {
    pub(crate) contour_index: ContourIndex,
    pub(crate) v_segment: VSegment<I, D>,
}

impl<I: IntNumber, D: VerticalOrderData> IdSegment<I, D> {
    #[inline]
    fn new(contour_index: ContourIndex, a: IntPoint<I>, b: IntPoint<I>, data: D) -> Self {
        Self::with_segment(contour_index, VSegment { a, b, data })
    }

    #[inline]
    pub(crate) fn with_segment(contour_index: ContourIndex, v_segment: VSegment<I, D>) -> Self {
        Self {
            contour_index,
            v_segment,
        }
    }
}

pub(crate) trait IdSegments<I: IntNumber, D: VerticalOrderData> {
    fn append_id_segments(
        &self,
        buffer: &mut Vec<IdSegment<I, D>>,
        id_data: ContourIndex,
        x_min: I,
        x_max: I,
        clockwise: bool,
        forward_data: D,
    );
}

impl<I: IntNumber, D: VerticalOrderData> IdSegments<I, D> for IntPath<I> {
    #[inline]
    fn append_id_segments(
        &self,
        buffer: &mut Vec<IdSegment<I, D>>,
        id_data: ContourIndex,
        x_min: I,
        x_max: I,
        clockwise: bool,
        forward_data: D,
    ) {
        fn inner<I: IntNumber, D: VerticalOrderData, It: Iterator<Item = IntPoint<I>>>(
            mut iter: It,
            buffer: &mut Vec<IdSegment<I, D>>,
            id_data: ContourIndex,
            x_min: I,
            x_max: I,
            order_data: D,
        ) {
            let first = iter.next().unwrap();
            let mut b = first;
            for a in iter {
                if a.x < b.x && x_min < b.x && a.x <= x_max {
                    buffer.push(IdSegment::new(id_data, a, b, order_data));
                }
                b = a;
            }
            let a = first;
            if a.x < b.x && x_min < b.x && a.x <= x_max {
                buffer.push(IdSegment::new(id_data, a, b, order_data));
            }
        }

        if clockwise {
            inner(
                self.iter().copied(),
                buffer,
                id_data,
                x_min,
                x_max,
                forward_data.rev(),
            );
        } else {
            inner(
                self.iter().rev().copied(),
                buffer,
                id_data,
                x_min,
                x_max,
                forward_data,
            );
        }
    }
}

impl<I: IntNumber, VD: VerticalOrderData, D> IdSegments<I, VD> for DataVectorPath<I, D> {
    #[inline]
    fn append_id_segments(
        &self,
        buffer: &mut Vec<IdSegment<I, VD>>,
        id_data: ContourIndex,
        x_min: I,
        x_max: I,
        clockwise: bool,
        forward_data: VD,
    ) {
        fn inner<I: IntNumber, D: VerticalOrderData, It: Iterator<Item = (IntPoint<I>, IntPoint<I>)>>(
            iter: It,
            buffer: &mut Vec<IdSegment<I, D>>,
            id_data: ContourIndex,
            x_min: I,
            x_max: I,
            order_data: D,
        ) {
            for (a, b) in iter {
                if a.x < b.x && x_min < b.x && a.x <= x_max {
                    buffer.push(IdSegment::new(id_data, a, b, order_data));
                }
            }
        }

        if clockwise {
            // Reversing edge order does not reverse their endpoints.
            inner(
                self.iter().map(|edge| (edge.b, edge.a)),
                buffer,
                id_data,
                x_min,
                x_max,
                forward_data.rev(),
            );
        } else {
            inner(
                self.iter().map(|edge| (edge.a, edge.b)),
                buffer,
                id_data,
                x_min,
                x_max,
                forward_data,
            );
        }
    }
}
