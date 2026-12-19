use i_shape::flat::buffer::FlatContoursBuffer;
use i_shape::int::shape::IntShapes;
use i_shape::source::int::resource::IntShapeResource;
use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay::Overlay;
use crate::core::overlay_rule::OverlayRule;
use crate::mesh::int::stroke::build::BuildStrokeOverlay;
use crate::mesh::int::style::IntStrokeStyle;

impl<I: OverlayInt> Overlay<I> {
    pub fn stroke<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        stroke: &R,
        style: &IntStrokeStyle<I>,
        closed: bool,
    ) -> IntShapes<I> {
        stroke.build_stroke_overlay_into(style, closed, self);
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }
    
    pub fn stroke_into<R: IntShapeResource<I> + ?Sized>(
        &mut self,
        stroke: &R,
        style: &IntStrokeStyle<I>,
        closed: bool,
        output: &mut FlatContoursBuffer<I>,
    ) {
        stroke.build_stroke_overlay_into(style, closed, self);
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output)
    }
}