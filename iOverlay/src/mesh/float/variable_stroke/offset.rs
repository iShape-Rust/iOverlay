use crate::core::integer::OverlayInt;
use crate::core::{fill_rule::FillRule, overlay_rule::OverlayRule};
use crate::float::overlay::{FloatOverlay, OverlayOptions};
use crate::float::scale::FixedScaleOverlayError;
use crate::mesh::float::style::angle_from_radians;
use crate::mesh::float::variable_stroke::resource::VariableStrokeSource;
use crate::mesh::float::variable_stroke::style::VariableStrokeStyle;
#[cfg(feature = "variable_stroke_debug")]
use crate::mesh::int::variable_stroke::debug::IntVariableStrokeDebugEdge;
use crate::mesh::int::variable_stroke::{IntStrokeVertex, IntVariableStrokeStyle};
use i_float::float::compatible::FloatPointCompatible;
use i_float::float::number::FloatNumber;
use i_float::float::rect::FloatRect;
use i_float::int::number::uint::UIntNumber;
use i_float::int::number::wide_int::WideIntNumber;
use i_shape::base::data::Shapes;
use i_shape::flat::float::FloatFlatContoursBuffer;

#[cfg(feature = "variable_stroke_debug")]
use crate::mesh::float::variable_stroke::VariableStrokeDebugResult;

/// Builds variable-width strokes along one or more open paths with round caps and joins.
///
/// Each [vertex](crate::mesh::float::variable_stroke::StrokeVertex) specifies the full
/// width in the same units as its coordinates. Negative widths count as zero.
/// [`VariableStrokeStyle`] controls the arc resolution and construction math.
/// Overlapping strokes merge into the same filled region.
///
/// The default engine uses `i32`. Use the `*_as::<I>` methods to select `i16`, `i32`,
/// or `i64`. For repeated calls, [`FloatOverlay::variable_stroke`] and
/// [`FloatOverlay::variable_stroke_into`] also reuse internal buffers.
///
/// Automatic scaling uses the bounds of all paths, including padding for the
/// widest stroke. These methods panic if the bounds exceed the
/// [coordinate limits](crate::float). Fixed-scale methods return a
/// [`FixedScaleOverlayError`] for invalid bounds or scales.
///
/// # Example
///
/// ```
/// use i_overlay::mesh::float::variable_stroke::{
///     StrokeVertex, VariableStrokeStyle, offset::VariableStrokeOffset,
/// };
///
/// let path = [
///     StrokeVertex::new([0.0, 0.0], 2.0),
///     StrokeVertex::new([10.0, 0.0], 6.0),
/// ];
/// let shapes = path.variable_stroke(VariableStrokeStyle::new());
/// assert_eq!(shapes.len(), 1);
/// ```
pub trait VariableStrokeOffset<P>: VariableStrokeSource<P>
where
    P: FloatPointCompatible + 'static,
{
    /// Returns stroke polygons with holes grouped by outer contour, using automatic scaling.
    fn variable_stroke(&self, style: VariableStrokeStyle<P::Scalar>) -> Shapes<P> {
        self.variable_stroke_custom(style, Default::default())
    }

    /// Writes the contours of [`Self::variable_stroke`] to a flat buffer without grouping holes.
    /// Replaces the contents of `output` and clears it if the result is empty.
    fn variable_stroke_into(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.variable_stroke_custom_into(style, Default::default(), output)
    }

    /// Like [`Self::variable_stroke`], with custom [`OverlayOptions`] for filtering,
    /// contour direction, and cleanup.
    fn variable_stroke_custom(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar>,
    ) -> Shapes<P> {
        self.variable_stroke_custom_as::<i32>(style, options)
    }

    /// Writes the contours of [`Self::variable_stroke_custom`] to `output`,
    /// replacing its previous contents.
    fn variable_stroke_custom_into(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.variable_stroke_custom_into_as::<i32>(style, options, output)
    }

    /// Returns stroke polygons using `scale` integer units per input unit.
    ///
    /// Use `scale = 1.0 / grid_size`. The grid is centered on the padded input bounds.
    /// If every radius rounds to one grid unit or less, the result is empty.
    ///
    /// # Errors
    ///
    /// Returns [`FixedScaleOverlayError`] if the scale is invalid or the padded
    /// bounds exceed the supported range at this scale.
    fn variable_stroke_fixed_scale(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        self.variable_stroke_custom_fixed_scale(style, Default::default(), scale)
    }

    /// Writes the contours of [`Self::variable_stroke_fixed_scale`] to `output`.
    /// An empty result clears the buffer. An error leaves it unchanged.
    fn variable_stroke_fixed_scale_into(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        self.variable_stroke_custom_fixed_scale_into(style, Default::default(), scale, output)
    }

    /// Like [`Self::variable_stroke_fixed_scale`], with custom [`OverlayOptions`].
    /// The minimum output area is measured in squared input units.
    fn variable_stroke_custom_fixed_scale(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        self.variable_stroke_custom_fixed_scale_as::<i32>(style, options, scale)
    }

    /// Writes the contours of [`Self::variable_stroke_custom_fixed_scale`] to `output`.
    /// An empty result clears the buffer. An error leaves it unchanged.
    fn variable_stroke_custom_fixed_scale_into(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        self.variable_stroke_custom_fixed_scale_into_as::<i32>(style, options, scale, output)
    }

    /// Like [`Self::variable_stroke`], using integer engine `I`.
    fn variable_stroke_as<I>(&self, style: VariableStrokeStyle<P::Scalar>) -> Shapes<P>
    where
        I: OverlayInt + 'static,
    {
        self.variable_stroke_custom_as::<I>(style, Default::default())
    }

    /// Like [`Self::variable_stroke_into`], using integer engine `I`.
    fn variable_stroke_into_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static,
    {
        self.variable_stroke_custom_into_as::<I>(style, Default::default(), output)
    }

    /// Like [`Self::variable_stroke_custom`], using integer engine `I`.
    fn variable_stroke_custom_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar, I>,
    ) -> Shapes<P>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0).variable_stroke(self, style)
    }

    /// Like [`Self::variable_stroke_custom_into`], using integer engine `I`.
    fn variable_stroke_custom_into_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar, I>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0)
            .variable_stroke_into(self, style, output)
    }

    /// Like [`Self::variable_stroke_fixed_scale`], using integer engine `I`.
    fn variable_stroke_fixed_scale_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        self.variable_stroke_custom_fixed_scale_as::<I>(style, Default::default(), scale)
    }

    /// Like [`Self::variable_stroke_fixed_scale_into`], using integer engine `I`.
    fn variable_stroke_fixed_scale_into_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        self.variable_stroke_custom_fixed_scale_into_as::<I>(style, Default::default(), scale, output)
    }

    /// Like [`Self::variable_stroke_custom_fixed_scale`], using integer engine `I`.
    fn variable_stroke_custom_fixed_scale_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0)
            .variable_stroke_fixed_scale(self, style, scale)
    }

    /// Like [`Self::variable_stroke_custom_fixed_scale_into`], using integer engine `I`.
    fn variable_stroke_custom_fixed_scale_into_as<I>(
        &self,
        style: VariableStrokeStyle<P::Scalar>,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0)
            .variable_stroke_fixed_scale_into(self, style, scale, output)
    }
}

impl<S, P> VariableStrokeOffset<P> for S
where
    S: VariableStrokeSource<P>,
    P: FloatPointCompatible + 'static,
{
}

/// Debug-only companion to [`VariableStrokeOffset`] that exposes every directed edge submitted
/// to the overlay engine. Enable the `variable_stroke_debug` crate feature to use it.
#[cfg(feature = "variable_stroke_debug")]
pub trait VariableStrokeDebug<P>: VariableStrokeSource<P>
where
    P: FloatPointCompatible + 'static,
{
    /// Returns the final stroke polygons and the directed edges before merging.
    /// Edges appear in insertion order and record their source path and edge type.
    /// Uses automatic scaling and the `i32` engine.
    fn variable_stroke_debug(&self, style: VariableStrokeStyle<P::Scalar>) -> VariableStrokeDebugResult<P> {
        let mut overlay = FloatOverlay::<P>::new(0);
        let mut edges = alloc::vec::Vec::new();
        overlay
            .build_variable_stroke_with_edges(self, style, None, Some(&mut edges))
            .expect("Invalid offset bounds");
        let shapes = overlay.overlay(OverlayRule::Subject, FillRule::Positive);
        let edges = edges
            .into_iter()
            .map(
                |edge| crate::mesh::float::variable_stroke::VariableStrokeDebugEdge {
                    a: overlay.adapter.int_to_float(&edge.a),
                    b: overlay.adapter.int_to_float(&edge.b),
                    kind: edge.kind,
                    path_index: edge.path_index,
                    order: edge.order,
                },
            )
            .collect();
        VariableStrokeDebugResult { edges, shapes }
    }
}

#[cfg(feature = "variable_stroke_debug")]
impl<S, P> VariableStrokeDebug<P> for S
where
    S: VariableStrokeSource<P>,
    P: FloatPointCompatible + 'static,
{
}

impl<P, I> FloatOverlay<P, I>
where
    P: FloatPointCompatible,
    I: OverlayInt,
{
    /// Builds variable-width stroke polygons from open paths with round caps and joins.
    ///
    /// Each [vertex](crate::mesh::float::variable_stroke::StrokeVertex) gives the full
    /// stroke width in input units. Negative widths count as zero. The overlay chooses
    /// a scale for all paths based on their bounds and the largest radius.
    ///
    /// Each call replaces the previous geometry and reuses internal buffers while
    /// keeping the options and solver. Use [`Self::variable_stroke_into`] to reuse
    /// the output buffer as well.
    ///
    /// # Panics
    ///
    /// Panics if the input or padded bounds violate the [coordinate limits](crate::float).
    pub fn variable_stroke<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
    ) -> Shapes<P> {
        self.build_variable_stroke(source, style, None)
            .expect("Invalid offset bounds");
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }

    /// Writes the contours of [`Self::variable_stroke`] to a reusable flat buffer.
    ///
    /// Replaces the previous geometry and writes points and contour ranges without
    /// grouping holes. An empty result clears both points and ranges.
    ///
    /// # Panics
    ///
    /// Panics if the input or padded bounds violate the [coordinate limits](crate::float).
    pub fn variable_stroke_into<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.build_variable_stroke(source, style, None)
            .expect("Invalid offset bounds");
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output)
    }

    /// Builds the polygons of [`Self::variable_stroke`] at a scale supplied for this call.
    ///
    /// The grid spacing is `1.0 / scale`. Each call centers the grid on the padded
    /// bounds of `source`, so the origin can change even when the scale stays the same.
    /// If every radius rounds to one grid unit or less, the result is empty.
    ///
    /// # Errors
    ///
    /// Returns [`FixedScaleOverlayError`] if `scale` is nonpositive, nonfinite, has a
    /// nonfinite reciprocal, or is too large for the padded bounds. Invalid input
    /// or padded bounds also return an error. Errors preserve the previous geometry.
    pub fn variable_stroke_fixed_scale<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        FixedScaleOverlayError::validate_scale(scale)?;
        self.build_variable_stroke(source, style, Some(scale))?;
        Ok(self.overlay(OverlayRule::Subject, FillRule::Positive))
    }

    /// Writes the contours of [`Self::variable_stroke_fixed_scale`] to a reusable flat buffer.
    ///
    /// Success replaces the previous geometry and the contents of `output`.
    /// An empty result clears both points and contour ranges.
    ///
    /// # Errors
    ///
    /// Invalid bounds or scales return [`FixedScaleOverlayError`] and leave both the
    /// previous geometry and `output` unchanged.
    ///
    /// # Example
    ///
    /// ```
    /// use i_overlay::float::overlay::FloatOverlay;
    /// use i_overlay::i_shape::flat::float::FloatFlatContoursBuffer;
    /// use i_overlay::mesh::float::variable_stroke::{StrokeVertex, VariableStrokeStyle};
    ///
    /// let path = [
    ///     StrokeVertex::new([0.0, 0.0], 1.0),
    ///     StrokeVertex::new([10.0, 0.0], 2.0),
    /// ];
    /// let style = VariableStrokeStyle::new();
    /// let mut overlay = FloatOverlay::<[f64; 2]>::new(0);
    /// let mut output = FloatFlatContoursBuffer::default();
    ///
    /// overlay.variable_stroke_fixed_scale_into(&path, style, 1000.0, &mut output)?;
    /// assert_eq!(output.ranges.len(), 1);
    ///
    /// overlay.variable_stroke_fixed_scale_into(&path, style, 1.0, &mut output)?;
    /// assert!(output.is_empty());
    /// # Ok::<(), i_overlay::float::scale::FixedScaleOverlayError>(())
    /// ```
    pub fn variable_stroke_fixed_scale_into<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        FixedScaleOverlayError::validate_scale(scale)?;
        self.build_variable_stroke(source, style, Some(scale))?;
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output);
        Ok(())
    }

    fn build_variable_stroke<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
        scale: Option<P::Scalar>,
    ) -> Result<(), FixedScaleOverlayError> {
        self.build_variable_stroke_with_edges(
            source,
            style,
            scale,
            #[cfg(feature = "variable_stroke_debug")]
            None,
        )
    }

    fn build_variable_stroke_with_edges<S: VariableStrokeSource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: VariableStrokeStyle<P::Scalar>,
        scale: Option<P::Scalar>,
        #[cfg(feature = "variable_stroke_debug")] edges: Option<
            &mut alloc::vec::Vec<IntVariableStrokeDebugEdge<I>>,
        >,
    ) -> Result<(), FixedScaleOverlayError> {
        let mut max_radius = P::Scalar::ZERO;
        let mut points_count = 0;
        let mut rect: Option<FloatRect<P::Scalar>> = None;

        for path in source.iter_variable_paths() {
            points_count += path.len();
            for vertex in path {
                max_radius = max_radius.max(vertex.radius());
                if let Some(rect) = rect.as_mut() {
                    rect.add_point(&vertex.point)?;
                } else {
                    rect = Some(FloatRect::with_point(vertex.point)?);
                }
            }
        }

        let Some(mut rect) = rect.filter(|_| points_count >= 2 && max_radius > P::Scalar::ZERO) else {
            self.clear();
            return Ok(());
        };
        rect.add_offset(P::Scalar::from_float(1.1) * max_radius)?;
        self.update_mesh_adapter(rect, scale)?;
        if self.adapter.round_len_to_int(max_radius).to_wide().unsigned_abs() <= I::WideUInt::ONE {
            self.clear();
            return Ok(());
        }

        let style = style.normalized();
        let style = IntVariableStrokeStyle {
            math: style.math,
            arc: crate::mesh::int::arc::ArcOptions {
                max_step: angle_from_radians(style.round_angle),
                ..Default::default()
            },
        };
        let adapter = &self.adapter;
        let paths = source.iter_variable_paths().map(|path| {
            path.iter().map(|v| {
                let radius = adapter.round_len_to_int(v.radius()).to_wide();
                IntStrokeVertex::new(adapter.float_to_int(&v.point), I::from_wide(radius + radius))
            })
        });
        self.overlay.build_variable_stroke_iter(
            paths,
            style,
            #[cfg(feature = "variable_stroke_debug")]
            edges,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::VariableStrokeOffset;
    use crate::float::overlay::OverlayOptions;
    use crate::mesh::float::stroke::offset::StrokeOffset;
    use crate::mesh::float::style::{LineCap, LineJoin, StrokeStyle};
    use crate::mesh::float::variable_stroke::{StrokeVertex, VariableStrokeStyle};
    use alloc::vec;
    use alloc::vec::Vec;
    use i_shape::flat::float::FloatFlatContoursBuffer;
    use i_shape::float::area::Area;

    #[cfg(feature = "variable_stroke_debug")]
    use crate::mesh::float::variable_stroke::{VariableStrokeDebug, VariableStrokeDebugEdgeKind};

    #[cfg(feature = "variable_stroke_debug")]
    #[test]
    fn debug_trace_preserves_order_and_edge_categories() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0], 10.0),
            StrokeVertex::new([100.0, 0.0], 40.0),
            StrokeVertex::new([100.0, -100.0], 10.0),
        ]];
        let result = paths.variable_stroke_debug(VariableStrokeStyle::new().round_angle(0.2));

        assert!(!result.shapes.is_empty());
        assert!(!result.edges.is_empty());
        assert!(
            result
                .edges
                .iter()
                .any(|edge| edge.kind == VariableStrokeDebugEdgeKind::SectionBoundary)
        );
        assert!(
            result
                .edges
                .iter()
                .any(|edge| edge.kind == VariableStrokeDebugEdgeKind::JoinArc)
        );
        assert!(
            result
                .edges
                .iter()
                .any(|edge| edge.kind == VariableStrokeDebugEdgeKind::CapArc)
        );
        assert!(
            result
                .edges
                .iter()
                .enumerate()
                .all(|(order, edge)| edge.order == order)
        );
    }

    #[test]
    fn equal_width_builds_round_stroke() {
        let path = vec![
            StrokeVertex::new([0.0, 0.0], 4.0),
            StrokeVertex::new([10.0, 0.0], 4.0),
        ];
        let shapes = path.variable_stroke(VariableStrokeStyle::new());
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].len(), 1);
    }

    #[test]
    fn supports_i64_engine() {
        let path = [
            StrokeVertex::new([0.0, 0.0], 2.0),
            StrokeVertex::new([10.0, 0.0], 6.0),
        ];
        let shapes = path.variable_stroke_as::<i64>(VariableStrokeStyle::new());
        assert!(!shapes.is_empty());
    }

    #[test]
    fn zero_width_is_empty() {
        let path = [
            StrokeVertex::new([0.0, 0.0], 0.0),
            StrokeVertex::new([10.0, 0.0], 0.0),
        ];
        let shapes = path.variable_stroke(VariableStrokeStyle::new());
        assert!(shapes.is_empty());
    }

    fn assert_flat_output_matches(
        shapes: Vec<Vec<Vec<[f32; 2]>>>,
        output: &FloatFlatContoursBuffer<[f32; 2]>,
    ) {
        let contours: Vec<_> = shapes.into_iter().flatten().collect();
        assert_eq!(output.to_contours(), contours);
    }

    #[test]
    fn flat_output_variants_match_allocating_variants() {
        let path = [
            StrokeVertex::new([0.0_f32, 0.0], 4.0),
            StrokeVertex::new([10.0, 2.0], 8.0),
            StrokeVertex::new([20.0, -1.0], 5.0),
        ];
        let style = VariableStrokeStyle::new().round_angle(0.2);
        let mut output = FloatFlatContoursBuffer::default();

        let expected = path.variable_stroke(style);
        path.variable_stroke_into(style, &mut output);
        assert_flat_output_matches(expected, &output);

        let mut options = OverlayOptions::<f32>::default();
        options.preserve_output_collinear = true;
        let expected = path.variable_stroke_custom(style, options);
        path.variable_stroke_custom_into(style, options, &mut output);
        assert_flat_output_matches(expected, &output);

        let expected = path.variable_stroke_fixed_scale(style, 1_000.0).unwrap();
        path.variable_stroke_fixed_scale_into(style, 1_000.0, &mut output)
            .unwrap();
        assert_flat_output_matches(expected, &output);

        let expected = path
            .variable_stroke_custom_fixed_scale(style, options, 1_000.0)
            .unwrap();
        path.variable_stroke_custom_fixed_scale_into(style, options, 1_000.0, &mut output)
            .unwrap();
        assert_flat_output_matches(expected, &output);

        let expected = path.variable_stroke_as::<i64>(style);
        path.variable_stroke_into_as::<i64>(style, &mut output);
        assert_flat_output_matches(expected, &output);

        let mut options_i64 = OverlayOptions::<f32, i64>::default();
        options_i64.preserve_output_collinear = true;
        let expected = path.variable_stroke_custom_as::<i64>(style, options_i64);
        path.variable_stroke_custom_into_as::<i64>(style, options_i64, &mut output);
        assert_flat_output_matches(expected, &output);

        let expected = path
            .variable_stroke_fixed_scale_as::<i64>(style, 1_000.0)
            .unwrap();
        path.variable_stroke_fixed_scale_into_as::<i64>(style, 1_000.0, &mut output)
            .unwrap();
        assert_flat_output_matches(expected, &output);

        let expected = path
            .variable_stroke_custom_fixed_scale_as::<i64>(style, options_i64, 1_000.0)
            .unwrap();
        path.variable_stroke_custom_fixed_scale_into_as::<i64>(style, options_i64, 1_000.0, &mut output)
            .unwrap();
        assert_flat_output_matches(expected, &output);
    }

    #[test]
    fn empty_and_subpixel_inputs_clear_flat_output() {
        let drawable = [
            StrokeVertex::new([0.0_f32, 0.0], 4.0),
            StrokeVertex::new([10.0, 0.0], 6.0),
        ];
        let empty: [StrokeVertex<[f32; 2]>; 0] = [];
        let single = [StrokeVertex::new([0.0_f32, 0.0], 4.0)];
        let style = VariableStrokeStyle::new();
        let mut output = FloatFlatContoursBuffer::default();

        drawable.variable_stroke_into(style, &mut output);
        assert!(!output.points.is_empty());
        empty.variable_stroke_into(style, &mut output);
        assert!(output.points.is_empty());
        assert!(output.ranges.is_empty());

        drawable.variable_stroke_into(style, &mut output);
        single
            .variable_stroke_custom_fixed_scale_into_as::<i64>(
                style,
                OverlayOptions::default(),
                1_000.0,
                &mut output,
            )
            .unwrap();
        assert!(output.points.is_empty());
        assert!(output.ranges.is_empty());

        let paths = vec![vec![], drawable.to_vec()];
        assert!(!paths.variable_stroke(style).is_empty());

        assert!(
            drawable
                .variable_stroke_fixed_scale(style, 0.1)
                .unwrap()
                .is_empty()
        );
        drawable
            .variable_stroke_fixed_scale_into(style, 0.1, &mut output)
            .unwrap();
        assert!(output.points.is_empty());
        assert!(output.ranges.is_empty());
    }

    #[test]
    fn constant_width_matches_static_round_stroke_area() {
        let points = [[0.0f64, 0.0], [10.0, 0.0], [15.0, 8.0]];
        let path = points.map(|point| StrokeVertex::new(point, 4.0));
        let angle = 0.1;
        let actual = path
            .variable_stroke_fixed_scale(VariableStrokeStyle::new().round_angle(angle), 1_000.0)
            .unwrap();
        let expected = points
            .stroke_fixed_scale(
                StrokeStyle::new(4.0)
                    .start_cap(LineCap::Round(angle))
                    .end_cap(LineCap::Round(angle))
                    .line_join(LineJoin::Round(angle)),
                false,
                1_000.0,
            )
            .unwrap();

        let delta = (actual.area() - expected.area()).abs();
        assert!(delta < 0.1, "area delta: {delta}");
    }

    #[test]
    fn reversing_regular_path_preserves_area() {
        let path = vec![
            StrokeVertex::new([0.0f64, 0.0], 2.0),
            StrokeVertex::new([10.0, 3.0], 7.0),
            StrokeVertex::new([18.0, -2.0], 4.0),
        ];
        let mut reversed = path.clone();
        reversed.reverse();
        let style = VariableStrokeStyle::new().round_angle(0.08);
        let forward = path.variable_stroke_fixed_scale(style, 10_000.0).unwrap();
        let backward = reversed.variable_stroke_fixed_scale(style, 10_000.0).unwrap();

        assert!((forward.area() - backward.area()).abs() < 0.01);
    }

    #[test]
    fn variable_tangent_outline_does_not_leave_center_notch() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0_f32], 6.0_f32),
            StrokeVertex::new([46.829_998_f32, 14.88_f32], 18.0_f32),
            StrokeVertex::new([70.0_f32, 0.0_f32], 42.0_f32),
            StrokeVertex::new([105.0_f32, 25.0_f32], 15.0_f32),
            StrokeVertex::new([140.0_f32, 15.0_f32], 30.0_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);
        let join = paths[0][1].point;
        let has_center_notch = result
            .iter()
            .flatten()
            .flatten()
            .any(|point| (point[0] - join[0]).abs() < 0.001 && (point[1] - join[1]).abs() < 0.001);

        assert!(!has_center_notch);
    }

    #[test]
    fn reversed_tangent_order_builds_outline() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0_f32], 4.5_f32),
            StrokeVertex::new([45.32_f32, 9.559_999_f32], 13.5_f32),
            StrokeVertex::new([91.299_995_f32, 0.89_f32], 31.5_f32),
            StrokeVertex::new([102.88_f32, -2.44_f32], 11.25_f32),
            StrokeVertex::new([140.0_f32, 15.0_f32], 22.5_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn near_u_turn_preserves_both_edge_widths() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0_f32], 6.0_f32),
            StrokeVertex::new([96.93_f32, 0.669_999_96_f32], 18.0_f32),
            StrokeVertex::new([70.0_f32, 0.0_f32], 42.0_f32),
            StrokeVertex::new([105.0_f32, 25.0_f32], 15.0_f32),
            StrokeVertex::new([140.0_f32, 15.0_f32], 30.0_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn u_turn_keeps_round_outline_at_reversal_vertex() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0_f32], 8.0_f32),
            StrokeVertex::new([60.0_f32, 0.0_f32], 20.0_f32),
            StrokeVertex::new([12.309_999_f32, 5.91_f32], 10.0_f32),
            StrokeVertex::new([65.0_f32, 20.0_f32], 16.0_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);
        let min_y_near_reversal = result
            .iter()
            .flatten()
            .flatten()
            .filter(|point| point[0] > 50.0)
            .map(|point| point[1])
            .fold(f32::MAX, f32::min);

        assert_eq!(result.len(), 1);
        assert!(
            min_y_near_reversal < -9.5,
            "round outline at the reversal vertex was lost: y={min_y_near_reversal}"
        );
    }

    #[test]
    fn wide_turn_preserves_outer_radius() {
        let paths = vec![vec![
            StrokeVertex::new([-11.599_999_f32, 35.16_f32], 6.0_f32),
            StrokeVertex::new([149.599_99_f32, 86.88_f32], 18.0_f32),
            StrokeVertex::new([70.0_f32, 0.0_f32], 42.0_f32),
            StrokeVertex::new([107.149_994_f32, 27.82_f32], 15.0_f32),
            StrokeVertex::new([156.72_f32, -34.079_998_f32], 30.0_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn covered_open_taper_uses_larger_vertex_as_round_start() {
        let paths = vec![vec![
            StrokeVertex::new([0.0_f32, 0.0_f32], 6.0_f32),
            StrokeVertex::new([3.86_f32, 0.28_f32], 18.0_f32),
            StrokeVertex::new([75.06_f32, 40.12_f32], 42.0_f32),
            StrokeVertex::new([145.72_f32, 11.719_999_f32], 15.0_f32),
            StrokeVertex::new([159.519_99_f32, 60.34_f32], 30.0_f32),
        ]];
        let style = VariableStrokeStyle::new().round_angle(0.179_999_99_f32);
        let result = paths.variable_stroke(style);

        assert_eq!(result.len(), 1);

        let center = paths[0][1].point;
        let next = paths[0][2].point;
        let vector = [next[0] - center[0], next[1] - center[1]];
        let length = (vector[0] * vector[0] + vector[1] * vector[1]).sqrt();
        let direction = [vector[0] / length, vector[1] / length];
        let min_projection = result
            .iter()
            .flatten()
            .flatten()
            .map(|point| (point[0] - center[0]) * direction[0] + (point[1] - center[1]) * direction[1])
            .fold(f32::MAX, f32::min);

        assert!(
            min_projection < -8.5,
            "round start does not cover the larger circle: projection={min_projection}"
        );
    }
}
