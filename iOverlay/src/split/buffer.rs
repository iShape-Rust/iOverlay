use super::line_mark::LineMark;
use crate::geom::end::End;
use crate::segm::boolean::ShapeCountBoolean;
use crate::segm::segment::Segment;
use alloc::vec::Vec;
use i_float::int::number::int::IntNumber;

/// Reusable storage for sorting segments, intersection marks, and graph endpoints.
/// Set `overlay.sort_buffer` to `None` to release this storage. The next operation
/// that needs it creates a new buffer.
pub struct SortBuffer<I: IntNumber, C = ShapeCountBoolean, D = ()> {
    pub(super) segments: Vec<Segment<C, I, D>>,
    pub(super) marks: Vec<LineMark<I>>,
    pub(crate) ends: Vec<End<I>>,
}

impl<I: IntNumber, C, D> Default for SortBuffer<I, C, D> {
    fn default() -> Self {
        Self {
            segments: Vec::new(),
            marks: Vec::new(),
            ends: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::overlay::Overlay;
    use crate::core::solver::Solver;
    use crate::mesh::int::style::IntStrokeStyle;
    use i_float::int::point::IntPoint;
    use i_shape::flat::buffer::FlatContoursBuffer;

    #[test]
    fn stroke_reuses_sort_storage_and_rebuilds_it_after_reset() {
        let path: Vec<_> = (0..256)
            .map(|i| IntPoint::new(i * 4096, (i % 2) * 4096))
            .collect();
        let style = IntStrokeStyle::new(256);
        let mut overlay = Overlay::new(0);
        let mut expected = FlatContoursBuffer::default();
        let mut output = FlatContoursBuffer::default();
        let capacities = |buffer: &SortBuffer<i32>| {
            [
                buffer.segments.capacity(),
                buffer.marks.capacity(),
                buffer.ends.capacity(),
            ]
        };
        assert!(overlay.sort_buffer.is_none());
        overlay.stroke_into(&path, &style, false, &mut expected);
        let initial = capacities(overlay.sort_buffer.as_ref().unwrap());
        assert!(initial.iter().all(|&capacity| capacity > 0));

        for solver in [Solver::LIST, Solver::TREE, Solver::FRAG] {
            overlay.solver = solver;
            overlay.stroke_into(&path, &style, false, &mut output);
            assert_eq!(output, expected);
            assert_eq!(capacities(overlay.sort_buffer.as_ref().unwrap()), initial);
        }

        overlay.sort_buffer = None;
        overlay.stroke_into(&path, &style, false, &mut output);
        assert_eq!(output, expected);
        assert!(overlay.sort_buffer.is_some());
    }
}
