use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay::Overlay;
use crate::core::overlay_rule::OverlayRule;
use crate::mesh::int::style::IntStrokeStyle;
use i_shape::flat::buffer::FlatContoursBuffer;
use i_shape::int::shape::IntShapes;
use i_shape::source::int::resource::IntShapeResource;

impl<I: OverlayInt> Overlay<I> {
    /// Builds stroke polygons from integer paths, reusing this overlay's internal buffers.
    ///
    /// Each call replaces the previous geometry and keeps the overlay options and solver.
    /// If `closed` is true, each path is closed and line caps are ignored.
    /// A stroke radius of one unit or less produces no geometry.
    ///
    /// Input points, caps, and temporary joins must stay within the
    /// [supported coordinate range](crate::core::integer). For an optional bounds check,
    /// use [`IntStrokeOffset::validate_stroke`](crate::mesh::int::stroke::offset::IntStrokeOffset::validate_stroke).
    ///
    /// Use [`Self::stroke_into`] to reuse the output buffer as well.
    pub fn stroke<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntStrokeStyle<I>,
        closed: bool,
    ) -> IntShapes<I> {
        self.build_stroke(source, style, closed);
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }

    /// Writes the contours of [`Self::stroke`] into a reusable flat buffer.
    ///
    /// Each call replaces the previous geometry and the contents of `output`.
    /// An empty result clears `output`. The same coordinate limits as [`Self::stroke`] apply.
    pub fn stroke_into<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntStrokeStyle<I>,
        closed: bool,
        output: &mut FlatContoursBuffer<I>,
    ) {
        self.build_stroke(source, style, closed);
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output)
    }

    fn build_stroke<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        source: &R,
        style: &IntStrokeStyle<I>,
        closed: bool,
    ) {
        let paths = source.iter_paths().map(|path| path.iter().copied());
        self.build_stroke_iter(paths, style, closed);
    }
}
