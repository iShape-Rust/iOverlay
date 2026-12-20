use super::bounds::StrokeBounds;
use crate::core::{
    integer::OverlayInt,
    overlay::{IntOverlayOptions, Overlay},
};
use crate::mesh::int::outline::offset::IntOutlineError;
use crate::mesh::int::style::IntStrokeStyle;
use i_shape::{
    flat::buffer::FlatContoursBuffer, int::shape::IntShapes, source::int::resource::IntShapeResource,
};

pub type IntStrokeError = IntOutlineError;

/// Strokes integer paths with radius `ceil(max(width, 0) / 2)`.
/// Radii at most one produce no geometry.
/// Coordinates, caps and temporary joins must stay in the engine's safe range.
/// Use [`Self::validate_stroke`] for an optional conservative bounds check.
/// For repeated calls, use [`Overlay::stroke`] or [`Overlay::stroke_into`] to reuse internal buffers.
///
/// ```
/// use i_float::int::point::IntPoint;
/// use i_overlay::mesh::int::{stroke::offset::IntStrokeOffset, style::IntStrokeStyle};
/// let path = [IntPoint::new(0, 0), IntPoint::new(8192, 0)];
/// let style = IntStrokeStyle::new(2048);
/// path.validate_stroke(&style).unwrap();
/// assert_eq!(path.stroke(&style, false).unwrap().len(), 1);
/// ```
pub trait IntStrokeOffset<I: OverlayInt>: IntShapeResource<I> {
    fn validate_stroke(&self, style: &IntStrokeStyle<I>) -> Result<(), IntStrokeError> {
        self.validate_stroke_bounds(style)
    }
    fn stroke(&self, style: &IntStrokeStyle<I>, closed: bool) -> Result<IntShapes<I>, IntStrokeError> {
        Ok(Overlay::new(0).stroke(self, style, closed))
    }
    fn stroke_into(
        &self,
        style: &IntStrokeStyle<I>,
        closed: bool,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntStrokeError> {
        Overlay::new(0).stroke_into(self, style, closed, output);
        Ok(())
    }
    fn stroke_custom(
        &self,
        style: &IntStrokeStyle<I>,
        closed: bool,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Result<IntShapes<I>, IntStrokeError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        Ok(overlay.stroke(self, style, closed))
    }
    fn stroke_custom_into(
        &self,
        style: &IntStrokeStyle<I>,
        closed: bool,
        options: IntOverlayOptions<I::WideUInt>,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntStrokeError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        overlay.stroke_into(self, style, closed, output);
        Ok(())
    }
}
impl<I: OverlayInt, S: IntShapeResource<I> + ?Sized> IntStrokeOffset<I> for S {}
