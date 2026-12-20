use super::{
    bounds::stroke_radius, builder_join::JoinBuilder, cap::Cap, section::Section,
    segments_iter::StrokeSegmentsIter,
};
use crate::mesh::int::{
    arc::ArcOptions,
    join::Join,
    math::{backend::MeshMath, integer::IntegerMath},
    style::{IntLineCap, IntLineJoin, IntStrokeStyle},
};
use crate::segm::{boolean::ShapeCountBoolean, segment::Segment};
use alloc::vec::Vec;
use i_float::int::{angle::Angle, number::int::IntNumber, point::IntPoint};

pub(super) struct StrokeBuilder<I: IntNumber, M: MeshMath<I> = IntegerMath> {
    radius: I,
    join: Join<I, M>,
    start: Cap<I, M>,
    end: Cap<I, M>,
    segments_per_join: usize,
    cap_segments: usize,
}
impl<I: IntNumber, M: MeshMath<I>> StrokeBuilder<I, M> {
    pub(super) fn new(style: &IntStrokeStyle<I>) -> Self {
        let outer_edges = match style.join {
            IntLineJoin::Bevel => 1,
            IntLineJoin::Miter(_) => 3,
            IntLineJoin::Round(options) => arc_segments(options, Angle::QUARTER_TURN),
        };
        let inner_edges = 2;
        let inner_splits = 2;
        let cap_segments = |cap: &IntLineCap<I>| match cap {
            IntLineCap::Butt => 1,
            IntLineCap::Square => 3,
            IntLineCap::Round(options) => arc_segments(*options, Angle::HALF_TURN),
            IntLineCap::Custom(points) => points.len() + 1,
        };
        Self {
            radius: stroke_radius(style),
            join: Join::new(style.join, style.miter_min_turn),
            start: Cap::new(&style.start_cap),
            end: Cap::new(&style.end_cap),
            segments_per_join: outer_edges + inner_edges + inner_splits,
            cap_segments: cap_segments(&style.start_cap) + cap_segments(&style.end_cap),
        }
    }

    fn estimated_capacity(&self, remaining: usize, closed: bool) -> usize {
        let ends = if closed {
            self.segments_per_join
        } else {
            self.cap_segments
        };
        2 + remaining * (2 + self.segments_per_join) + ends
    }

    pub(super) fn build(
        &mut self,
        path: impl IntoIterator<Item = IntPoint<I>>,
        closed: bool,
        segments: &mut Vec<Segment<ShapeCountBoolean, I>>,
    ) {
        if self.radius <= I::ONE {
            // Still consume points for the caller's debug range validation.
            #[cfg(debug_assertions)]
            for _ in path {}
            return;
        }
        let Some(iter) = StrokeSegmentsIter::new(path.into_iter(), closed) else {
            return;
        };
        let mut sections = iter.map(|(a, b)| Section::new::<M>(a, b, self.radius));
        let Some(first) = sections.next() else {
            return;
        };
        let remaining = sections.size_hint().1.unwrap_or(0);
        segments.reserve(self.estimated_capacity(remaining, closed));
        first.add(segments);
        let mut previous = first;
        for next in sections {
            next.add(segments);
            self.join.add_join(previous, next, self.radius, segments);
            previous = next;
        }
        if closed {
            self.join.add_join(previous, first, self.radius, segments);
        } else {
            self.add_caps(first, previous, segments);
        }
    }

    fn add_caps(
        &mut self,
        first: Section<I>,
        last: Section<I>,
        segments: &mut Vec<Segment<ShapeCountBoolean, I>>,
    ) {
        let backward = M::normalize(first.a - first.b).unwrap();
        self.start.add(
            first.a,
            first.a_left,
            first.a_right,
            backward,
            self.radius,
            segments,
        );
        self.end
            .add(last.b, last.b_right, last.b_left, last.dir, self.radius, segments);
    }
}

fn arc_segments(options: ArcOptions, sweep: Angle) -> usize {
    (sweep.bits() / options.clamped().max_step.bits()) as usize + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_and_caps_skip_collapsed_edges() {
        for width in [0, 1, 2, 4, 1024] {
            let radius = (width + 1) / 2;
            for cap in [
                IntLineCap::Butt,
                IntLineCap::Square,
                IntLineCap::Round(ArcOptions::default()),
                IntLineCap::Custom(
                    alloc::vec![
                        IntPoint::new(0, -radius),
                        IntPoint::new(0, -radius),
                        IntPoint::new(radius, 0),
                        IntPoint::new(0, radius)
                    ]
                    .into(),
                ),
            ] {
                for join in [
                    IntLineJoin::Bevel,
                    IntLineJoin::Miter(Angle::from_bits(1 << 26)),
                    IntLineJoin::Miter(Angle::from_bits(2_000_000_000)),
                    IntLineJoin::Round(ArcOptions::default()),
                ] {
                    let style = IntStrokeStyle::new(width)
                        .start_cap(cap.clone())
                        .end_cap(cap.clone())
                        .line_join(join);
                    let mut builder = StrokeBuilder::<i32>::new(&style);
                    for closed in [false, true] {
                        for end in [IntPoint::new(10, 10), IntPoint::new(0, 0), IntPoint::new(20, 1)] {
                            let path = [
                                IntPoint::new(0, 0),
                                IntPoint::new(0, 0),
                                IntPoint::new(10, 0),
                                end,
                            ];
                            let mut segments = Vec::new();
                            builder.build(path, closed, &mut segments);
                            assert!(segments.iter().all(|s| s.x_segment.a < s.x_segment.b));
                            if width >= 4 {
                                assert!(!segments.is_empty());
                            }
                        }
                    }
                }
            }
        }
    }
}
