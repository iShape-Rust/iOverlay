use crate::segm::segment::Segment;
use alloc::vec::Vec;
use i_float::int::number::int::IntNumber;
use i_key_sort::sort::key::SortKey;
use i_key_sort::sort::two_keys_cmp::TwoKeysAndCmpSort;

pub(crate) trait ShapeSegmentsSort<T> {
    fn sort_by_ab(&mut self, parallel: bool, buffer: &mut Vec<T>);
}

impl<I: IntNumber + SortKey, C: Send + Sync + Copy, D: Send + Sync + Copy> ShapeSegmentsSort<Segment<C, I, D>>
    for [Segment<C, I, D>]
{
    #[inline]
    fn sort_by_ab(&mut self, parallel: bool, buffer: &mut Vec<Segment<C, I, D>>) {
        self.sort_by_two_keys_then_by_and_buffer(
            parallel,
            buffer,
            |s| s.x_segment.a.x,
            |s| s.x_segment.a.y,
            |s0, s1| s0.x_segment.b.cmp(&s1.x_segment.b),
        )
    }
}
