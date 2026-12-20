#[cfg(feature = "variable_stroke_debug")]
use super::debug::IntVariableStrokeDebugEdge;
use super::{
    IntStrokeVertex, IntVariableStrokeStyle, builder::VariableStrokeBuilder, math::VariableStrokeMath,
};
use crate::core::{integer::OverlayInt, overlay::Overlay};
use crate::mesh::{
    int::math::{float::FloatMath, integer::IntegerMath},
    math::MathMode,
};
#[cfg(feature = "variable_stroke_debug")]
use alloc::vec::Vec;

impl<I: OverlayInt> Overlay<I> {
    /// Consumes each path once, including float inputs mapped to integer vertices.
    pub(crate) fn build_variable_stroke_iter(
        &mut self,
        paths: impl IntoIterator<Item = impl IntoIterator<Item = IntStrokeVertex<I>>>,
        style: IntVariableStrokeStyle,
        #[cfg(feature = "variable_stroke_debug")] edges: Option<&mut Vec<IntVariableStrokeDebugEdge<I>>>,
    ) {
        self.clear();
        match style.math {
            MathMode::Integer => self.build_variable_stroke_with_math::<IntegerMath>(
                paths,
                style,
                #[cfg(feature = "variable_stroke_debug")]
                edges,
            ),
            MathMode::Float => self.build_variable_stroke_with_math::<FloatMath>(
                paths,
                style,
                #[cfg(feature = "variable_stroke_debug")]
                edges,
            ),
        }
    }

    fn build_variable_stroke_with_math<M: VariableStrokeMath<I>>(
        &mut self,
        paths: impl IntoIterator<Item = impl IntoIterator<Item = IntStrokeVertex<I>>>,
        style: IntVariableStrokeStyle,
        #[cfg(feature = "variable_stroke_debug")] mut edges: Option<&mut Vec<IntVariableStrokeDebugEdge<I>>>,
    ) {
        let mut builder = VariableStrokeBuilder::<I, M>::new(style);
        #[cfg(feature = "variable_stroke_debug")]
        let paths = paths.into_iter().enumerate();
        #[cfg(not(feature = "variable_stroke_debug"))]
        let paths = paths.into_iter();

        for path in paths {
            #[cfg(feature = "variable_stroke_debug")]
            let (_index, path) = path;

            #[cfg(debug_assertions)]
            let path = path.into_iter().inspect(|vertex| {
                debug_assert!(
                    crate::mesh::int::bounds::expanded_is_safe(
                        i_float::int::rect::IntRect::with_point(vertex.point),
                        M::guard_padding(vertex.radius().to_wide()),
                    ),
                    "variable stroke exceeds coordinate range"
                );
            });
            builder.build(
                path,
                &mut self.segments,
                #[cfg(feature = "variable_stroke_debug")]
                edges.as_deref_mut(),
                #[cfg(feature = "variable_stroke_debug")]
                _index,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::offset::IntVariableStrokeOffset;
    use super::*;
    use crate::core::{fill_rule::FillRule, overlay_rule::OverlayRule};
    use alloc::{vec, vec::Vec};
    use core::cell::Cell;
    use i_float::int::point::IntPoint;

    #[test]
    fn paths_and_vertices_are_consumed_once_in_order() {
        let vertex = |x, y, width| IntStrokeVertex::new(IntPoint::new(x, y), width);
        let paths = vec![
            vec![],
            vec![vertex(0, 0, 1000)],
            vec![vertex(0, 0, 200), vertex(0, 0, 400), vertex(4000, 3000, 2000)],
            vec![],
            vec![vertex(0, 0, 0)],
        ];
        for math in [MathMode::Integer, MathMode::Float] {
            let style = IntVariableStrokeStyle::new().math(math);
            let expected = paths.variable_stroke(style).unwrap();
            let visited = Cell::new(0);
            let visited_ref = &visited;
            let mut expected_visited = 0;
            let iter = paths.iter().map(|path| {
                assert_eq!(visited.get(), expected_visited);
                expected_visited += path.len();
                let mut vertices = path.iter().copied();
                core::iter::from_fn(move || {
                    let vertex = vertices.next()?;
                    visited_ref.set(visited_ref.get() + 1);
                    Some(vertex)
                })
            });
            let mut overlay = Overlay::new(1024);
            let segments = overlay.segments.as_ptr();
            overlay.build_variable_stroke_iter(
                iter,
                style,
                #[cfg(feature = "variable_stroke_debug")]
                None,
            );
            assert_eq!(overlay.segments.as_ptr(), segments);
            let actual = overlay.overlay(OverlayRule::Subject, FillRule::Positive);
            assert_eq!(actual, expected);
            assert_eq!(visited.get(), paths.iter().map(Vec::len).sum::<usize>());
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "variable stroke exceeds coordinate range")]
    fn invalid_zero_width_vertex_is_checked_before_geometry() {
        Overlay::new(0).build_variable_stroke_iter(
            [[IntStrokeVertex::new(IntPoint::new(i32::MAX, 0), 0)]],
            IntVariableStrokeStyle::new().math(MathMode::Float),
            #[cfg(feature = "variable_stroke_debug")]
            None,
        );
    }
}
