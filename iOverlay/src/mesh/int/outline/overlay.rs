use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay::Overlay;
use crate::core::overlay_rule::OverlayRule;
use crate::mesh::int::style::IntOutlineStyle;
use i_shape::flat::buffer::FlatContoursBuffer;
use i_shape::int::shape::IntShapes;
use i_shape::source::int::resource::IntShapeResource;

impl<I: OverlayInt> Overlay<I> {
    /// Offsets closed integer contours and merges them into shapes.
    ///
    /// Counterclockwise contours define outer boundaries. Clockwise contours define holes.
    /// Positive offsets expand the filled area, and negative offsets shrink it.
    /// A zero offset still cleans and merges contours. Zero-area input contours are ignored.
    /// The minimum output area applies only after the contours have been merged.
    ///
    /// Each call replaces the previous geometry, reuses internal buffers, and keeps the
    /// overlay options and solver. Use [`Self::outline_into`] to reuse the output buffer as well.
    ///
    /// Input points and temporary joins must stay within the
    /// [supported coordinate range](crate::core::integer). Twice the signed area of each
    /// input contour must fit in `I::Wide`. For an optional bounds check, use
    /// [`IntOutlineOffset::validate_outline`](crate::mesh::int::outline::offset::IntOutlineOffset::validate_outline).
    pub fn outline<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntOutlineStyle<I>,
    ) -> IntShapes<I> {
        self.build_outline(source, style, &mut FlatContoursBuffer::default());
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }

    /// Writes the contours of [`Self::outline`] into a reusable flat buffer without grouping holes.
    ///
    /// Each call replaces the previous geometry and uses `output` for both intermediate
    /// contours and the final result. An empty result clears both points and contour ranges.
    /// The same coordinate and area limits as [`Self::outline`] apply.
    ///
    /// ```
    /// use i_float::int::point::IntPoint;
    /// use i_overlay::core::overlay::Overlay;
    /// use i_overlay::mesh::int::style::IntOutlineStyle;
    /// use i_shape::flat::buffer::FlatContoursBuffer;
    ///
    /// let square = [
    ///     IntPoint::new(0_i32, 0), IntPoint::new(8192, 0),
    ///     IntPoint::new(8192, 8192), IntPoint::new(0, 8192),
    /// ];
    /// let mut overlay = Overlay::new(0);
    /// let mut output = FlatContoursBuffer::default();
    /// overlay.outline_into(&square, &IntOutlineStyle::new(1024), &mut output);
    /// assert_eq!(output.ranges.len(), 1);
    ///
    /// overlay.outline_into(&square, &IntOutlineStyle::new(-4096), &mut output);
    /// assert!(output.is_empty());
    /// ```
    pub fn outline_into<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntOutlineStyle<I>,
        output: &mut FlatContoursBuffer<I>,
    ) {
        self.build_outline(source, style, output);
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output);
    }

    fn build_outline<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntOutlineStyle<I>,
        contours: &mut FlatContoursBuffer<I>,
    ) {
        let paths = source.iter_paths().map(|path| path.iter().copied());
        self.build_outline_iter(paths, style, contours);
    }
}
