//! Integer outline construction used directly and by the float adapter.
use super::bounds::OutlineBounds;
use crate::core::integer::OverlayInt;
use crate::core::overlay::{IntOverlayOptions, Overlay};
use crate::mesh::int::style::IntOutlineStyle;
use i_shape::flat::buffer::FlatContoursBuffer;
use i_shape::int::shape::IntShapes;
use i_shape::source::int::resource::IntShapeResource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntOutlineError {
    /// The conservative expanded input bounds fail the coordinate-range check.
    /// Returned by optional mesh validation, not by construction.
    CoordinateOutOfRange,
}

impl core::fmt::Display for IntOutlineError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CoordinateOutOfRange => f.write_str("mesh coordinate exceeds the integer engine range"),
        }
    }
}

impl core::error::Error for IntOutlineError {}

/// Offsets integer contours with CCW outer boundaries and CW holes.
///
/// Positive offsets expand filled geometry; negative offsets shrink it. Zero
/// offset still runs contour cleanup and union. Degenerate zero-area contours
/// are ignored. As with float outline, input winding determines outer/hole roles.
/// Input and constructed coordinates must satisfy
/// [`IntRect::is_in_safe_range`](i_float::int::rect::IntRect::is_in_safe_range).
/// Use [`Self::validate_outline`] for an optional conservative bounds check.
/// Construction trusts the caller to satisfy this precondition.
/// Contour signed double areas must also fit in `I::Wide`
/// (including repeated winding).
///
/// Construction arithmetic is selected by [`IntOutlineStyle::math`].
/// Integer math is deterministic; float math may produce different rounded vertices.
/// For repeated calls, use [`Overlay::outline`] or [`Overlay::outline_into`] to reuse internal buffers.
///
/// ```
/// use i_overlay::i_float::int::point::IntPoint;
/// use i_overlay::mesh::int::style::IntOutlineStyle;
/// use i_overlay::mesh::int::outline::offset::IntOutlineOffset;
///
/// let contour = [
///     IntPoint::new(0_i32, 0), IntPoint::new(16_384, 0),
///     IntPoint::new(16_384, 16_384), IntPoint::new(0, 16_384),
/// ];
/// let style = IntOutlineStyle::new(1_024);
/// contour.validate_outline(&style)?; // Optional bounds check before construction.
/// let result = contour.outline(&style)?;
/// assert_eq!(result.len(), 1);
/// # Ok::<(), i_overlay::mesh::int::outline::offset::IntOutlineError>(())
/// ```
pub trait IntOutlineOffset<I: OverlayInt>: IntShapeResource<I> {
    /// Checks the coordinate range of the prospective operation.
    ///
    /// Computes input bounds, expands by the maximum outer/inner join padding,
    /// and checks `IntRect::is_in_safe_range`. Padding uses absolute offsets even
    /// for shrinking outlines, since temporary edges must also stay in range.
    /// The estimate is conservative and may reject geometry whose actual points
    /// would fit. Empty input passes. This does not validate
    /// winding, topology, or the accumulated area of repeated winding.
    fn validate_outline(&self, style: &IntOutlineStyle<I>) -> Result<(), IntOutlineError> {
        self.validate_outline_bounds(style)
    }

    /// Offsets the contours and merges them into shapes using the default overlay options.
    fn outline(&self, style: &IntOutlineStyle<I>) -> Result<IntShapes<I>, IntOutlineError> {
        self.outline_custom(style, Default::default())
    }

    /// Writes the contours of [`Self::outline`] into a reusable flat buffer.
    /// An empty result clears `output`. Errors leave it unchanged.
    fn outline_into(
        &self,
        style: &IntOutlineStyle<I>,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntOutlineError> {
        self.outline_custom_into(style, Default::default(), output)
    }

    /// Applies [`Self::outline`] with custom overlay options.
    /// The minimum output area applies after the contours have been merged.
    fn outline_custom(
        &self,
        style: &IntOutlineStyle<I>,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Result<IntShapes<I>, IntOutlineError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        Ok(overlay.outline(self, style))
    }

    /// Writes the contours of [`Self::outline_custom`] into a reusable flat buffer.
    /// An empty result clears `output`. Errors leave it unchanged.
    fn outline_custom_into(
        &self,
        style: &IntOutlineStyle<I>,
        options: IntOverlayOptions<I::WideUInt>,
        output: &mut FlatContoursBuffer<I>,
    ) -> Result<(), IntOutlineError> {
        let mut overlay = Overlay::new_custom(0, options, Default::default());
        overlay.outline_into(self, style, output);
        Ok(())
    }
}

impl<I: OverlayInt, S: IntShapeResource<I> + ?Sized> IntOutlineOffset<I> for S {}
