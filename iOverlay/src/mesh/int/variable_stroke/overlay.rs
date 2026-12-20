use super::{IntVariableStrokeSource, IntVariableStrokeStyle};
use crate::core::{fill_rule::FillRule, integer::OverlayInt, overlay::Overlay, overlay_rule::OverlayRule};
use i_shape::{flat::buffer::FlatContoursBuffer, int::shape::IntShapes};

impl<I: OverlayInt> Overlay<I> {
    /// Builds variable-width stroke polygons from open integer paths with round caps and joins.
    ///
    /// Each [vertex](crate::mesh::int::variable_stroke::IntStrokeVertex) specifies the full
    /// stroke width in input units. Its radius is `ceil(max(width, 0) / 2)`.
    /// A path produces no geometry if all its radii are at most one unit.
    ///
    /// Each call replaces the previous geometry, reuses internal buffers, and keeps the
    /// overlay options and solver. Use [`Self::variable_stroke_into`] to reuse the output buffer as well.
    ///
    /// Input points, caps, and temporary joins must stay within the
    /// [supported coordinate range](crate::core::integer). For an optional bounds check,
    /// use [`IntVariableStrokeOffset::validate_variable_stroke`](crate::mesh::int::variable_stroke::offset::IntVariableStrokeOffset::validate_variable_stroke).
    ///
    /// ```
    /// use i_float::int::point::IntPoint;
    /// use i_overlay::core::overlay::Overlay;
    /// use i_overlay::mesh::int::variable_stroke::{IntStrokeVertex, IntVariableStrokeStyle};
    /// use i_shape::flat::buffer::FlatContoursBuffer;
    ///
    /// let path = [
    ///     IntStrokeVertex::new(IntPoint::new(0, 0), 1024),
    ///     IntStrokeVertex::new(IntPoint::new(8192, 0), 2048),
    /// ];
    /// let style = IntVariableStrokeStyle::new();
    /// let mut overlay = Overlay::new(0);
    /// let shapes = overlay.variable_stroke(&path, style);
    /// assert_eq!(shapes.len(), 1);
    ///
    /// let mut output = FlatContoursBuffer::default();
    /// overlay.variable_stroke_into(&path, style, &mut output);
    /// assert_eq!(output.ranges.len(), 1);
    /// ```
    pub fn variable_stroke<R: IntVariableStrokeSource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: IntVariableStrokeStyle,
    ) -> IntShapes<I> {
        self.build_variable_stroke(source, style);
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }

    /// Writes the contours of [`Self::variable_stroke`] into a reusable flat buffer.
    ///
    /// Each call replaces the previous geometry and the contents of `output` while keeping
    /// the overlay options and solver. An empty result clears both points and contour ranges.
    /// The same coordinate limits as [`Self::variable_stroke`] apply.
    pub fn variable_stroke_into<R: IntVariableStrokeSource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: IntVariableStrokeStyle,
        output: &mut FlatContoursBuffer<I>,
    ) {
        self.build_variable_stroke(source, style);
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output)
    }

    fn build_variable_stroke<R: IntVariableStrokeSource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: IntVariableStrokeStyle,
    ) {
        let paths = source.iter_variable_paths().map(|path| path.iter().copied());
        self.build_variable_stroke_iter(
            paths,
            style,
            #[cfg(feature = "variable_stroke_debug")]
            None,
        );
    }
}
