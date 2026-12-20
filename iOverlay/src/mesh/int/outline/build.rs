use super::builder::OutlineBuilder;
use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay::{ContourDirection, Overlay};
use crate::core::overlay_rule::OverlayRule;
use crate::mesh::int::join::Join;
use crate::mesh::int::math::{backend::MeshMath, float::FloatMath, integer::IntegerMath};
use crate::mesh::int::style::IntOutlineStyle;
use crate::mesh::math::MathMode;
use i_float::int::number::uint::UIntNumber;
use i_float::int::number::wide_int::WideIntNumber;
use i_float::int::point::IntPoint;
use i_shape::flat::buffer::FlatContoursBuffer;
use i_shape::int::area::IteratorArea;

impl<I: OverlayInt> Overlay<I> {
    /// Cleans each offset contour separately and loads the results as subjects for the final union.
    /// The caller can reuse `contours` for the final output as soon as this method returns.
    pub(crate) fn build_outline_iter(
        &mut self,
        paths: impl IntoIterator<Item = impl ExactSizeIterator<Item = IntPoint<I>> + Clone>,
        style: &IntOutlineStyle<I>,
        contours: &mut FlatContoursBuffer<I>,
    ) {
        contours.clear_and_reserve(0, 0);
        match style.math {
            MathMode::Integer => self.build_outline_with_math::<IntegerMath>(paths, style, contours),
            MathMode::Float => self.build_outline_with_math::<FloatMath>(paths, style, contours),
        }
        self.reinit_with_subj(contours);
    }

    fn build_outline_with_math<M: MeshMath<I>>(
        &mut self,
        paths: impl IntoIterator<Item = impl ExactSizeIterator<Item = IntPoint<I>> + Clone>,
        style: &IntOutlineStyle<I>,
        contours: &mut FlatContoursBuffer<I>,
    ) {
        let mut outer_builder = OutlineBuilder::new(
            style.outer_offset,
            Join::<I, M>::new(style.join, style.miter_min_turn),
        );
        let mut inner_builder = OutlineBuilder::new(
            style.inner_offset,
            Join::<I, M>::new(style.join, style.miter_min_turn),
        );

        let mut extraction = self.boolean_buffer.take().unwrap_or_default();

        for path in paths {
            if path.len() < 3 {
                continue;
            }
            let area = path.clone().area_two();
            if area == I::Wide::ZERO {
                continue;
            }
            let (builder, direction, fill) = if area > I::Wide::ZERO {
                (
                    &mut outer_builder,
                    ContourDirection::CounterClockwise,
                    FillRule::Positive,
                )
            } else {
                (
                    &mut inner_builder,
                    ContourDirection::Clockwise,
                    FillRule::Negative,
                )
            };
            self.clear();
            builder.build(path, &mut self.segments);

            if let Some(mut graph) = self.build_graph_view(fill) {
                graph.set_output_direction(direction);
                // Contours below the threshold can join into a larger surviving result.
                graph.set_min_output_area(I::WideUInt::ZERO);
                graph.append_contours_into(OverlayRule::Subject, &mut extraction, contours);
            }
        }
        self.boolean_buffer = Some(extraction);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::int::outline::offset::IntOutlineOffset;
    use alloc::vec;
    use core::cell::Cell;

    #[test]
    fn cloned_path_iterators_match_resource_outlines() {
        let paths = vec![
            vec![],
            vec![IntPoint::new(0, 0), IntPoint::new(0, 0)],
            vec![
                IntPoint::new(0, 0),
                IntPoint::new(1024, 0),
                IntPoint::new(2048, 0),
            ],
            vec![
                IntPoint::new(0, 0),
                IntPoint::new(0, 0),
                IntPoint::new(8192, 0),
                IntPoint::new(8192, 8192),
                IntPoint::new(0, 8192),
            ],
            vec![
                IntPoint::new(2048, 2048),
                IntPoint::new(2048, 6144),
                IntPoint::new(6144, 6144),
                IntPoint::new(6144, 2048),
            ],
        ];
        let style = IntOutlineStyle::new(1024);
        let expected = paths.outline(&style).unwrap();

        let visited = Cell::new(0);
        let paths_visited = Cell::new(0);
        let iter = paths.iter().map(|path| {
            paths_visited.set(paths_visited.get() + 1);
            path.iter().copied().inspect(|_| {
                visited.set(visited.get() + 1);
            })
        });

        let mut overlay = Overlay::new(0);
        overlay.build_outline_iter(iter, &style, &mut FlatContoursBuffer::default());
        let actual = overlay.overlay(OverlayRule::Subject, FillRule::Positive);
        assert_eq!(actual, expected);
        assert_eq!(paths_visited.get(), paths.len());
        // Short paths are skipped; zero-area paths need only the area pass.
        assert_eq!(
            visited.get(),
            paths[2].len() + 2 * (paths[3].len() + paths[4].len())
        );
    }
}
