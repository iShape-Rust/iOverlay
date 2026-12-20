use crate::core::integer::OverlayInt;
use crate::core::overlay::Overlay;
use crate::segm::boolean::ShapeCountBoolean;
use crate::segm::segment::Segment;

impl<I: OverlayInt> Overlay<I> {
    #[inline]
    pub(crate) fn add_segments(&mut self, segments: &[Segment<ShapeCountBoolean, I>]) {
        self.segments.extend_from_slice(segments);
    }
}
