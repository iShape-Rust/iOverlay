use crate::bind::segment::{ContourIndex, IdSegment, IdSegments};
use crate::core::overlay::ContourDirection;
use crate::geom::v_segment::{BottomSegment, VSegment, VerticalOrderData};
use crate::util::log::Int;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::ControlFlow;
use i_float::int::number::int::IntNumber;
use i_float::int::point::IntPoint;
use i_key_sort::sort::key::SortKey;
use i_key_sort::sort::two_keys_cmp::TwoKeysAndCmpSort;
use i_shape::int::path::IntPath;
use i_shape::int::shape::{IntContour, IntShape};
use i_tree::Expiration;
use i_tree::key::exp::KeyExpCollection;
use i_tree::key::list::KeyExpList;
use i_tree::key::tree::KeyExpTree;

pub(crate) struct BindSolution {
    pub(crate) parent_for_child: Vec<usize>,
    pub(crate) children_count_for_parent: Vec<usize>,
}

pub(crate) struct ShapeBinder;

impl ShapeBinder {
    #[inline]
    pub(crate) fn bind_required<I, D>(
        shape_count: usize,
        hole_segments: Vec<IdSegment<I, D>>,
        segments: Vec<IdSegment<I, D>>,
    ) -> BindSolution
    where
        I: IntNumber + Expiration,
        D: VerticalOrderData,
    {
        Self::bind_with_resolver(
            shape_count,
            hole_segments,
            segments,
            Self::resolve_required_parent,
        )
    }

    #[inline]
    pub(crate) fn bind_optional<I, D>(
        shape_count: usize,
        child_segments: Vec<IdSegment<I, D>>,
        segments: Vec<IdSegment<I, D>>,
    ) -> BindSolution
    where
        I: IntNumber + Expiration,
        D: VerticalOrderData,
    {
        Self::bind_with_resolver(
            shape_count,
            child_segments,
            segments,
            Self::resolve_optional_parent,
        )
    }

    fn bind_with_resolver<I, D, F>(
        shape_count: usize,
        child_segments: Vec<IdSegment<I, D>>,
        segments: Vec<IdSegment<I, D>>,
        resolve_parent: F,
    ) -> BindSolution
    where
        I: IntNumber + Expiration,
        D: VerticalOrderData,
        F: Fn(ContourIndex, &[usize]) -> ControlFlow<(), usize>,
    {
        if shape_count < 32 {
            let capacity = segments.len().log2_sqrt().max(4) * 2;
            let list = KeyExpList::new(capacity);
            Self::private_solve::<I, D, KeyExpList<VSegment<I, D>, I, ContourIndex>, F>(
                list,
                shape_count,
                child_segments,
                segments,
                resolve_parent,
            )
        } else {
            let capacity = segments.len().log2_sqrt().max(8);
            let list = KeyExpTree::new(capacity);
            Self::private_solve::<I, D, KeyExpTree<VSegment<I, D>, I, ContourIndex>, F>(
                list,
                shape_count,
                child_segments,
                segments,
                resolve_parent,
            )
        }
    }

    fn private_solve<I, D, S, F>(
        mut scan_list: S,
        shape_count: usize,
        anchors: Vec<IdSegment<I, D>>,
        segments: Vec<IdSegment<I, D>>,
        resolve_parent: F,
    ) -> BindSolution
    where
        I: IntNumber + Expiration,
        D: VerticalOrderData,
        S: KeyExpCollection<VSegment<I, D>, I, ContourIndex>,
        F: Fn(ContourIndex, &[usize]) -> ControlFlow<(), usize>,
    {
        let mut parent_for_child = vec![usize::MAX; anchors.len()];
        let mut children_count_for_parent = vec![0; shape_count];

        let mut j = 0;

        for anchor in anchors.iter() {
            let p = anchor.v_segment.a;

            while j < segments.len() {
                let id_segment = &segments[j];
                if id_segment.cmp_by_a_then_by_angle(anchor) == Ordering::Greater {
                    break;
                }

                if id_segment.v_segment.b.x > p.x {
                    scan_list.insert(id_segment.v_segment, id_segment.contour_index, p.x);
                }
                j += 1
            }

            let target_id = scan_list.first_less(anchor.v_segment.a.x, ContourIndex::EMPTY, anchor.v_segment);
            let ControlFlow::Continue(parent_index) = resolve_parent(target_id, &parent_for_child) else {
                continue;
            };

            let child_index = anchor.contour_index.index();
            debug_assert!(child_index < parent_for_child.len());
            debug_assert!(parent_index < children_count_for_parent.len());

            parent_for_child[child_index] = parent_index;
            children_count_for_parent[parent_index] += 1;
        }

        BindSolution {
            parent_for_child,
            children_count_for_parent,
        }
    }

    #[inline]
    fn resolve_required_parent(
        target_id: ContourIndex,
        parent_for_child: &[usize],
    ) -> ControlFlow<(), usize> {
        ControlFlow::Continue(Self::target_parent(target_id, parent_for_child))
    }

    #[inline]
    fn resolve_optional_parent(
        target_id: ContourIndex,
        parent_for_child: &[usize],
    ) -> ControlFlow<(), usize> {
        if target_id.is_empty() {
            return ControlFlow::Break(());
        }

        let parent_index = Self::target_parent(target_id, parent_for_child);
        if parent_index == usize::MAX {
            // The scan can hit another root child before reaching empty space.
            // Propagate its missing parent: this child is outside as well.
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(parent_index)
        }
    }

    #[inline]
    fn target_parent(target_id: ContourIndex, parent_for_child: &[usize]) -> usize {
        if target_id.is_hole() {
            // index is a child index; at this moment its parent is known
            let child_index = target_id.index();
            debug_assert!(child_index < parent_for_child.len());
            parent_for_child[child_index]
        } else {
            target_id.index()
        }
    }
}

pub(crate) trait JoinHoles<I: IntNumber + Expiration + SortKey> {
    fn join_unsorted_holes<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntContour<I>>,
        main_direction: ContourDirection,
    );
    fn join_sorted_holes<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntContour<I>>,
        anchors: Vec<IdSegment<I, D>>,
        main_direction: ContourDirection,
    );
    fn scan_join<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntPath<I>>,
        hole_segments: Vec<IdSegment<I, D>>,
        main_direction: ContourDirection,
    );
}

impl<I: IntNumber + Expiration + SortKey> JoinHoles<I> for Vec<IntShape<I>> {
    #[inline]
    fn join_unsorted_holes<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntPath<I>>,
        main_direction: ContourDirection,
    ) {
        if self.is_empty() || holes.is_empty() {
            return;
        }

        if self.len() == 1 {
            self[0].reserve(holes.len());
            let mut hole_paths = holes;
            self[0].append(&mut hole_paths);
            return;
        }

        let mut hole_segments: Vec<_> = holes
            .iter()
            .enumerate()
            .map(|(id, path)| IdSegment {
                contour_index: ContourIndex::new_hole(id),
                v_segment: path.left_bottom_segment(main_direction),
            })
            .collect();

        hole_segments.sort_by_a_then_by_angle();

        self.scan_join::<D>(holes, hole_segments, main_direction);
    }

    #[inline]
    fn join_sorted_holes<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntContour<I>>,
        anchors: Vec<IdSegment<I, D>>,
        main_direction: ContourDirection,
    ) {
        if self.is_empty() || holes.is_empty() {
            return;
        }

        if self.len() == 1 {
            let mut hole_paths = holes;
            self[0].append(&mut hole_paths);
            return;
        }
        debug_assert!(is_sorted(&anchors));

        let mut anchors = anchors;
        anchors.add_sort_by_angle();
        self.scan_join::<D>(holes, anchors, main_direction);
    }

    fn scan_join<D: VerticalOrderData>(
        &mut self,
        holes: Vec<IntPath<I>>,
        hole_segments: Vec<IdSegment<I, D>>,
        main_direction: ContourDirection,
    ) {
        let x_min = hole_segments[0].v_segment.a.x;
        let x_max = hole_segments[hole_segments.len() - 1].v_segment.a.x;
        let clockwise = main_direction == ContourDirection::Clockwise;
        let forward_data = D::forward(main_direction);

        let capacity = self.iter().fold(0, |s, it| s + it[0].len()) / 2;
        let mut segments = Vec::with_capacity(capacity);
        for (i, shape) in self.iter().enumerate() {
            for contour in shape {
                contour.append_id_segments(
                    &mut segments,
                    ContourIndex::new_shape(i),
                    x_min,
                    x_max,
                    clockwise,
                    forward_data,
                );
            }
        }

        for (i, hole) in holes.iter().enumerate() {
            hole.append_id_segments(
                &mut segments,
                ContourIndex::new_hole(i),
                x_min,
                x_max,
                clockwise,
                forward_data,
            );
        }

        segments.sort_by_a_then_by_angle();

        let solution = ShapeBinder::bind_required(self.len(), hole_segments, segments);

        for (shape_index, &capacity) in solution.children_count_for_parent.iter().enumerate() {
            self[shape_index].reserve(capacity);
        }

        for (hole_index, hole) in holes.into_iter().enumerate() {
            let shape_index = solution.parent_for_child[hole_index];
            self[shape_index].push(hole);
        }
    }
}

pub(crate) trait LeftBottomSegment<I: IntNumber, D: VerticalOrderData> {
    fn left_bottom_segment(&self, main_direction: ContourDirection) -> VSegment<I, D>;
    fn left_bottom_segment_from(&self, a: IntPoint<I>, main_direction: ContourDirection) -> VSegment<I, D>;
}

impl<I: IntNumber, D: VerticalOrderData> LeftBottomSegment<I, D> for IntContour<I> {
    fn left_bottom_segment(&self, main_direction: ContourDirection) -> VSegment<I, D> {
        let mut a = *self.first().unwrap();
        for &p in self.iter().skip(1) {
            if p < a {
                a = p;
            }
        }

        self.left_bottom_segment_from(a, main_direction)
    }

    fn left_bottom_segment_from(&self, a: IntPoint<I>, main_direction: ContourDirection) -> VSegment<I, D> {
        let n = self.len();
        let forward_data = D::forward(main_direction);
        let reverse_data = forward_data.rev();
        let mut result: Option<VSegment<I, D>> = None;

        for (i, &p) in self.iter().enumerate() {
            if p != a {
                continue;
            }

            // Self-touching contours can visit the left-bottom point several times.
            // Check every incident edge at that point and keep the lowest anchor edge.
            let next = self[(i + 1) % n];
            let prev = self[(i + n - 1) % n];
            result.update_if_under(VSegment {
                a,
                b: next,
                data: forward_data,
            });
            result.update_if_under(VSegment {
                a,
                b: prev,
                data: reverse_data,
            });
        }

        result.unwrap_or(VSegment {
            a,
            b: a,
            data: reverse_data,
        })
    }
}

#[inline]
fn is_sorted<I: IntNumber, D: VerticalOrderData>(segments: &[IdSegment<I, D>]) -> bool {
    segments
        .windows(2)
        .all(|slice| slice[0].v_segment.a <= slice[1].v_segment.a)
}

impl<I: IntNumber, D: VerticalOrderData> IdSegment<I, D> {
    #[inline]
    fn cmp_by_a_then_by_angle(&self, other: &Self) -> Ordering {
        self.v_segment
            .a
            .cmp(&other.v_segment.a)
            .then_with(|| self.v_segment.cmp_by_angle(&other.v_segment))
    }
}

pub(crate) trait SortByAngle {
    fn sort_by_a_then_by_angle(&mut self);
    fn add_sort_by_angle(&mut self);
}

impl<I: IntNumber + SortKey, D: VerticalOrderData> SortByAngle for [IdSegment<I, D>] {
    #[inline]
    fn sort_by_a_then_by_angle(&mut self) {
        self.sort_by_two_keys_then_by(
            false,
            |s| s.v_segment.a.x,
            |s| s.v_segment.a.y,
            |s0, s1| s0.v_segment.cmp_by_angle(&s1.v_segment),
        );
    }

    #[inline]
    fn add_sort_by_angle(&mut self) {
        // there is a very small chance that sort is required that's why we don't use regular sort

        let mut start = 0;
        while start < self.len() {
            let a = self[start].v_segment.a;
            let mut end = start + 1;

            while end < self.len() && self[end].v_segment.a == a {
                end += 1;
            }

            if end > start + 1 {
                self[start..end].sort_by(|s0, s1| s0.v_segment.cmp_by_angle(&s1.v_segment));
            }

            start = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::bind::solver::{JoinHoles, LeftBottomSegment};
    use crate::core::overlay::ContourDirection;
    use crate::geom::v_segment::{AllowOverlap, NoOverlap, VSegment};
    use alloc::vec;
    use core::cmp::Ordering;
    use i_float::int::point::IntPoint;

    #[test]
    fn test_0() {
        let mut shapes = vec![
            vec![vec![
                IntPoint::new(-1, 2),
                IntPoint::new(-1, 4),
                IntPoint::new(-3, 4),
                IntPoint::new(-3, 2),
            ]],
            vec![vec![
                IntPoint::new(6, 0),
                IntPoint::new(6, 6),
                IntPoint::new(3, 6),
                IntPoint::new(2, 3),
                IntPoint::new(3, 0),
            ]],
            vec![vec![
                IntPoint::new(0, -1),
                IntPoint::new(0, -2),
                IntPoint::new(10, -2),
                IntPoint::new(10, -1),
            ]],
        ];

        let holes = vec![
            vec![IntPoint::new(2, 3), IntPoint::new(4, 4), IntPoint::new(4, 3)],
            vec![IntPoint::new(2, 3), IntPoint::new(4, 2), IntPoint::new(3, 1)],
        ];

        shapes.join_unsorted_holes::<NoOverlap>(holes, ContourDirection::CounterClockwise);

        assert_eq!(shapes[0].len(), 1);
        assert_eq!(shapes[1].len(), 3);
    }

    #[test]
    fn left_bottom_segment_preserves_edge_direction() {
        let a = IntPoint::new(0, 0);
        let b = IntPoint::new(4, 0);
        let c = IntPoint::new(4, 3);
        let d = IntPoint::new(0, 3);
        let forward = vec![a, b, c, d];
        let reverse = vec![a, d, c, b];

        for (main_direction, forward_data, reverse_data) in [
            (
                ContourDirection::CounterClockwise,
                AllowOverlap::Upper,
                AllowOverlap::Lower,
            ),
            (
                ContourDirection::Clockwise,
                AllowOverlap::Lower,
                AllowOverlap::Upper,
            ),
        ] {
            assert_eq!(
                forward.left_bottom_segment(main_direction),
                VSegment {
                    a,
                    b,
                    data: forward_data,
                },
            );
            assert_eq!(
                reverse.left_bottom_segment(main_direction),
                VSegment {
                    a,
                    b,
                    data: reverse_data,
                },
            );
        }
    }

    #[test]
    fn test_sort() {
        let s0 = VSegment {
            a: IntPoint::new(0, -2),
            b: IntPoint::new(10, -2),
            data: NoOverlap,
        };
        let s1 = VSegment {
            a: IntPoint::new(2, 3),
            b: IntPoint::new(3, 0),
            data: NoOverlap,
        };
        let by_a = s0.a.cmp(&s1.a);
        let long_result = match by_a {
            Ordering::Equal => s0.cmp_by_angle(&s1),
            _ => by_a,
        };

        let short_result = s0.a.cmp(&s1.b).then_with(|| s0.cmp_by_angle(&s1));

        assert_eq!(short_result, long_result);
        assert_eq!(Ordering::Less, long_result);
    }
}
