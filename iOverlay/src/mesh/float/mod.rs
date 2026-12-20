//! Mesh operations on floating-point input geometry.
pub mod outline;
pub mod stroke;
pub mod style;
pub mod variable_stroke;

use crate::core::integer::OverlayInt;
use crate::float::overlay::FloatOverlay;
use crate::float::scale::FixedScaleOverlayError;
use i_float::adapter::FloatPointAdapter;
use i_float::float::compatible::FloatPointCompatible;
use i_float::float::rect::FloatRect;

impl<P: FloatPointCompatible, I: OverlayInt> FloatOverlay<P, I> {
    fn update_mesh_adapter(
        &mut self,
        rect: FloatRect<P::Scalar>,
        scale: Option<P::Scalar>,
    ) -> Result<(), FixedScaleOverlayError> {
        let adapter = match scale {
            Some(scale) => FloatPointAdapter::try_with_scale_conservative(rect, scale)?,
            None => FloatPointAdapter::new_conservative(rect),
        };
        self.update_adapter(adapter);
        Ok(())
    }
}
