use super::{IntVariableStrokeSource, IntVariableStrokeStyle};
#[cfg(feature = "variable_stroke_debug")]
use crate::core::{fill_rule::FillRule, overlay_rule::OverlayRule};
use crate::core::{
    integer::OverlayInt,
    overlay::{IntOverlayOptions, Overlay},
};
use crate::mesh::int::{
    math::{backend::MeshMath, float::FloatMath},
    outline::offset::IntOutlineError,
};
#[cfg(feature = "variable_stroke_debug")]
use alloc::vec::Vec;
use i_float::int::rect::IntRect;
use i_shape::{flat::buffer::FlatContoursBuffer, int::shape::IntShapes};

pub type IntVariableStrokeError = IntOutlineError;

/// Integer variable-width strokes with round caps and joins. Widths and
/// coordinates are in input units. Call validation separately when necessary;
/// release construction trusts the coordinate-range precondition.
/// For repeated calls, use [`Overlay::variable_stroke`] or [`Overlay::variable_stroke_into`]
/// to reuse internal buffers.
///
/// ```
/// use i_float::int::point::IntPoint;
/// use i_overlay::mesh::int::variable_stroke::{IntStrokeVertex, IntVariableStrokeStyle,
///     offset::IntVariableStrokeOffset};
/// let path = [IntStrokeVertex::new(IntPoint::new(0, 0), 2048),
///     IntStrokeVertex::new(IntPoint::new(8192, 0), 4096)];
/// path.validate_variable_stroke().unwrap();
/// assert_eq!(path.variable_stroke(IntVariableStrokeStyle::new()).unwrap().len(), 1);
/// ```
pub trait IntVariableStrokeOffset<I: OverlayInt>: IntVariableStrokeSource<I> {
    /// Uses conservative padding valid for either construction math mode.
    fn validate_variable_stroke(&self) -> Result<(), IntVariableStrokeError> {
        let radius = self
            .iter_variable_paths()
            .flatten()
            .map(|v| v.radius())
            .max()
            .unwrap_or(I::ZERO);
        if let Some(rect) = IntRect::with_iter(self.iter_variable_paths().flatten().map(|v| &v.point)) {
            let padding = <FloatMath as MeshMath<I>>::guard_padding(radius.to_wide());
            if !crate::mesh::int::bounds::expanded_is_safe(rect, padding) {
                return Err(IntVariableStrokeError::CoordinateOutOfRange);
            }
        }
        Ok(())
    }
    fn variable_stroke(&self, style: IntVariableStrokeStyle) -> Result<IntShapes<I>, IntVariableStrokeError> {
        self.variable_stroke_custom(style, Default::default())
    }
    fn variable_stroke_into(
        &self,
        style: IntVariableStrokeStyle,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntVariableStrokeError> {
        self.variable_stroke_custom_into(style, Default::default(), output)
    }
    fn variable_stroke_custom(
        &self,
        style: IntVariableStrokeStyle,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Result<IntShapes<I>, IntVariableStrokeError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        Ok(overlay.variable_stroke(self, style))
    }
    fn variable_stroke_custom_into(
        &self,
        style: IntVariableStrokeStyle,
        options: IntOverlayOptions<I::WideUInt>,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntVariableStrokeError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        overlay.variable_stroke_into(self, style, output);
        Ok(())
    }
    #[cfg(feature = "variable_stroke_debug")]
    fn variable_stroke_debug(
        &self,
        style: IntVariableStrokeStyle,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Result<super::debug::IntVariableStrokeDebugResult<I>, IntVariableStrokeError> {
        let mut edges = Vec::new();
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        overlay.build_variable_stroke_iter(
            self.iter_variable_paths().map(|path| path.iter().copied()),
            style,
            Some(&mut edges),
        );
        Ok(super::debug::IntVariableStrokeDebugResult {
            edges,
            shapes: overlay.overlay(OverlayRule::Subject, FillRule::Positive),
        })
    }
}
impl<I: OverlayInt, S: IntVariableStrokeSource<I> + ?Sized> IntVariableStrokeOffset<I> for S {}
