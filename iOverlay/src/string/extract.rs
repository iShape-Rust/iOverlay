use crate::bind::solver::JoinHoles;
use crate::core::hierarchy::FlatShapeHierarchy;
use crate::core::integer::OverlayInt;
use crate::core::nearest_vector::NearestVector;
use crate::core::overlay::{ContourDirection, IntOverlayOptions};
use crate::geom::v_segment::AllowOverlap;
use crate::segm::segment::SUBJ_TOP;
use crate::string::graph::StringGraph;
use crate::string::rule::StringRule;
use crate::string::split::{BinStore, Split};
use alloc::vec;
use alloc::vec::Vec;
use i_shape::int::path::{ContourExtension, IntPath};
use i_shape::int::shape::IntShapes;
use i_shape::int::simple::Simplify;

impl<I: OverlayInt> StringGraph<'_, I> {
    /// Extracts shapes from the graph based on the specified `StringRule`.
    /// - `string_rule`: The rule used to determine how shapes are extracted.
    /// # Shape Representation
    /// The output is a `IntShapes<I>`, where:
    /// - The outer `Vec<IntShape<I>>` represents a set of shapes.
    /// - Each shape `Vec<IntContour<I>>` represents a collection of contours, where the first contour is the outer boundary, and all subsequent contours are holes in this boundary.
    /// - Each path `Vec<IntPoint>` is a sequence of points, forming a closed path.
    ///
    /// Note: Outer boundary paths have a counterclockwise order, and holes have a clockwise order.
    #[inline(always)]
    pub fn extract_shapes(&self, string_rule: StringRule) -> IntShapes<I> {
        self.extract_shapes_custom(string_rule, Default::default())
    }

    /// Extracts shapes from the graph with a minimum area constraint.
    /// - `string_rule`: The rule used to determine how shapes are extracted.
    /// - `main_direction`: Winding direction for the **output** main (outer) contour. All hole contours will automatically use the opposite direction. Impact on **output** only!
    /// - `min_area`: The minimum area that a shape must have to be included in the results. Shapes smaller than this will be excluded.
    /// - Returns: A vector of `IntShape<I>`, representing the geometric result of the applied overlay rule.
    /// # Shape Representation
    /// The output is a `IntShapes<I>`, where:
    /// - The outer `Vec<IntShape<I>>` represents a set of shapes.
    /// - Each shape `Vec<IntContour<I>>` represents a collection of contours, where the first contour is the outer boundary, and all subsequent contours are holes in this boundary.
    /// - Each path `Vec<IntPoint>` is a sequence of points, forming a closed path.
    ///
    /// Note: Outer boundary paths have a **main_direction** order, and holes have an opposite to **main_direction** order.
    pub fn extract_shapes_custom(
        &self,
        string_rule: StringRule,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> IntShapes<I> {
        let mut shapes = self.extract_shapes_with_collinear(string_rule, options);
        if !options.preserve_output_collinear {
            shapes.simplify_contour();
        }
        shapes
    }

    /// Extracts flat shapes and the immediate nesting relationships between them.
    ///
    /// Each link connects a hole contour to a shape directly contained by that
    /// hole. Shapes absent from all links are standalone one-node trees.
    #[inline]
    pub fn extract_shape_hierarchy(
        &self,
        string_rule: StringRule,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> FlatShapeHierarchy<I> {
        let shapes = self.extract_shapes_with_collinear(string_rule, options);
        FlatShapeHierarchy::from_partition(
            shapes,
            options.output_direction,
            options.preserve_output_collinear,
        )
    }

    fn extract_shapes_with_collinear(
        &self,
        string_rule: StringRule,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> IntShapes<I> {
        let clockwise = options.output_direction == ContourDirection::Clockwise;
        let mut fills = self.filter(string_rule);
        let mut shapes = Vec::new();
        let mut holes = Vec::new();

        let mut contour_buffer = Vec::new();
        let mut bin_store = BinStore::new();

        let mut link_index = 0;
        while link_index < fills.len() {
            let fill = fills[link_index];
            if fill == 0 {
                link_index += 1;
                continue;
            }

            let direction = fill & SUBJ_TOP == SUBJ_TOP;
            let paths = self.get_paths(link_index, direction, &mut fills).split_loops(
                options.min_output_area,
                &mut contour_buffer,
                &mut bin_store,
            );

            for mut path in paths.into_iter() {
                let order = path.is_clockwise_ordered();
                let is_hole = order == direction;
                if is_hole {
                    if clockwise == order {
                        // clockwise == direction
                        path.reverse();
                    }
                    holes.push(path);
                } else {
                    if clockwise != order {
                        path.reverse();
                    }
                    shapes.push(vec![path]);
                }
            }
        }

        shapes.join_unsorted_holes::<AllowOverlap>(holes, options.output_direction);
        shapes
    }

    #[inline]
    fn get_paths(&self, start_index: usize, clockwise: bool, fills: &mut [u8]) -> IntPath<I> {
        let start_link = unsafe {
            // SAFETY: start_index originates from iterating the fills array, which mirrors links.
            self.links.get_unchecked(start_index)
        };

        let mut link_id = start_index;
        let mut node_id = start_link.b.id;
        let last_node_id = start_link.a.id;

        let mut path = IntPath::<I>::new();
        path.push(start_link.a.point);

        fills[start_index] = start_link.visit_fill(fills[start_index], start_link.a.id, clockwise);

        // Find a closed tour
        while node_id != last_node_id {
            link_id = self.find_nearest_link_to(link_id, node_id, clockwise, fills);

            let link = unsafe {
                // SAFETY: link_id comes from find_nearest_link_to, which only yields valid link indices.
                self.links.get_unchecked(link_id)
            };
            fills[link_id] = link.visit_fill(fills[link_id], node_id, clockwise);

            node_id = if link.a.id == node_id {
                path.push(link.a.point);
                link.b.id
            } else {
                path.push(link.b.point);
                link.a.id
            };
        }

        path
    }

    fn find_nearest_link_to(
        &self,
        target_index: usize,
        node_id: usize,
        clockwise: bool,
        fills: &[u8],
    ) -> usize {
        let indices = unsafe {
            // SAFETY: node_id comes from an endpoint of an existing link, so it indexes nodes.
            self.nodes.get_unchecked(node_id)
        };
        let mut is_first = true;
        let mut first_index = usize::MAX;
        let mut second_index = usize::MAX;
        let mut pos = 0;
        for (i, &link_index) in indices.iter().enumerate() {
            if link_index == target_index {
                continue;
            }
            let (link, fill) = unsafe {
                // SAFETY: link_index comes from the adjacency list; fills shares the same length as links.
                (
                    self.links.get_unchecked(link_index),
                    *fills.get_unchecked(link_index),
                )
            };
            if link.is_move_possible(fill, node_id, clockwise) {
                if is_first {
                    first_index = link_index;
                    is_first = false;
                } else {
                    second_index = link_index;
                    pos = i;
                    break;
                }
            }
        }

        if first_index == usize::MAX {
            let (link, fill) = unsafe {
                // SAFETY: target_index is the caller's current link id, so it is within bounds for both arrays.
                (
                    self.links.get_unchecked(target_index),
                    *fills.get_unchecked(target_index),
                )
            };
            if link.is_move_possible(fill, node_id, clockwise) {
                return target_index;
            } else {
                panic!("no move found")
            }
        }

        if second_index == usize::MAX {
            return first_index;
        }

        let target = unsafe {
            // SAFETY: target_index is either target_index or first_index; both were validated above.
            self.links.get_unchecked(target_index)
        };
        let (c, a) = if target.a.id == node_id {
            (target.a.point, target.b.point)
        } else {
            (target.b.point, target.a.point)
        };

        // more the one vectors
        let b = unsafe {
            // SAFETY: first_index came from indices, so it indexes links.
            self.links.get_unchecked(first_index)
        }
        .other(node_id)
        .point;
        let mut vector_solver = NearestVector::new(c, a, b, first_index, clockwise);

        // add second vector
        let point = unsafe {
            // SAFETY: second_index is also sourced from indices, matching links' bounds.
            self.links.get_unchecked(second_index)
        }
        .other(node_id)
        .point;
        vector_solver.add(point, second_index);

        // check the rest vectors
        for &link_index in indices.iter().skip(pos + 1) {
            let (link, fill) = unsafe {
                // SAFETY: link_index traverses the same adjacency slice; indices and arrays are aligned.
                (
                    self.links.get_unchecked(link_index),
                    *fills.get_unchecked(link_index),
                )
            };
            if link.is_move_possible(fill, node_id, clockwise) {
                let p = link.other(node_id).point;
                vector_solver.add(p, link_index);
            }
        }

        vector_solver.best_id
    }
}

#[cfg(test)]
mod tests {
    use crate::core::fill_rule::FillRule;
    use crate::core::overlay::{ContourDirection, IntOverlayOptions};
    use crate::string::overlay::StringOverlay;
    use crate::string::rule::StringRule;
    use alloc::vec;
    use i_float::int::point::IntPoint;
    use i_float::int_pnt;
    use i_shape::{int_path, int_shape};

    #[test]
    fn test_0() {
        let paths = vec![vec![
            IntPoint::new(-10, 10),
            IntPoint::new(-10, -10),
            IntPoint::new(10, -10),
            IntPoint::new(10, 10),
        ]];

        let window = vec![
            IntPoint::new(-5, -5),
            IntPoint::new(-5, 5),
            IntPoint::new(5, 5),
            IntPoint::new(5, -5),
        ];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&window);
        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        let r = graph.extract_shapes_custom(StringRule::Slice, Default::default());

        assert_eq!(r.len(), 2);
    }

    #[test]
    fn test_1() {
        let paths = int_shape![[[0, 0], [4, 0], [4, 4], [0, 4]]];

        let window = int_path![[1, 1], [1, 3], [3, 3], [3, 1]];
        let middle_line = [int_pnt![1, 2], int_pnt![3, 2]];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&window);
        overlay.add_string_line(middle_line);

        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        let shapes = graph.extract_shapes_custom(StringRule::Slice, Default::default());
        assert_eq!(shapes.len(), 3);

        let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, Default::default());
        assert_eq!(hierarchy.links.len(), 2);
        assert_eq!(hierarchy.links[0].parent_shape_index, 0);
        assert_eq!(hierarchy.links[0].parent_contour_index, 1);
        assert_eq!(hierarchy.links[0].child_shape_index, 1);

        assert_eq!(hierarchy.links[1].parent_shape_index, 0);
        assert_eq!(hierarchy.links[1].parent_contour_index, 1);
        assert_eq!(hierarchy.links[1].child_shape_index, 2);
    }

    #[test]
    fn test_2() {
        let paths = int_shape![[[0, 0], [8, 0], [8, 8], [0, 8]]];

        let first_window = int_path![[1, 1], [3, 1], [3, 3], [1, 3]];
        let second_window = int_path![[3, 3], [5, 3], [5, 5], [3, 5]];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&first_window);
        overlay.add_string_contour(&second_window);

        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        for output_direction in [ContourDirection::CounterClockwise, ContourDirection::Clockwise] {
            let options = IntOverlayOptions {
                output_direction,
                ..Default::default()
            };
            let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, options);
            assert_eq!(hierarchy.shapes.shape_ranges, [0..3, 3..4, 4..5]);
            assert_eq!(hierarchy.links.len(), 2);
            assert_eq!(hierarchy.links[0].parent_shape_index, 0);
            assert_eq!(hierarchy.links[0].parent_contour_index, 1);
            assert_eq!(hierarchy.links[0].child_shape_index, 2);

            assert_eq!(hierarchy.links[1].parent_shape_index, 0);
            assert_eq!(hierarchy.links[1].parent_contour_index, 2);
            assert_eq!(hierarchy.local_parent_contour_index(hierarchy.links[1]), 2);
            assert_eq!(hierarchy.links[1].child_shape_index, 1);
        }
    }

    #[test]
    fn test_3() {
        let paths = int_shape![[[0, 0], [8, 0], [8, 8], [0, 8]]];

        let outer_window = int_path![[0, 0], [2, 6], [6, 2]];
        let inner_window = int_path![[0, 0], [3, 4], [4, 3]];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&outer_window);
        overlay.add_string_contour(&inner_window);

        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        for output_direction in [ContourDirection::CounterClockwise, ContourDirection::Clockwise] {
            let options = IntOverlayOptions {
                output_direction,
                ..Default::default()
            };
            let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, options);
            assert_eq!(hierarchy.shapes.shape_ranges, [0..2, 2..4, 4..5]);
            assert_eq!(hierarchy.links.len(), 2);
            assert_eq!(hierarchy.links[0].parent_shape_index, 0);
            assert_eq!(hierarchy.links[0].parent_contour_index, 1);
            assert_eq!(hierarchy.links[0].child_shape_index, 1);

            assert_eq!(hierarchy.links[1].parent_shape_index, 1);
            assert_eq!(hierarchy.links[1].parent_contour_index, 3);
            assert_eq!(hierarchy.local_parent_contour_index(hierarchy.links[1]), 1);
            assert_eq!(hierarchy.links[1].child_shape_index, 2);
        }
    }

    #[test]
    fn divided_window_preserves_links_and_honors_collinear_output() {
        let paths = int_shape![[[0, 0], [8, 0], [8, 8], [0, 8]]];

        let window = int_path![[1, 4], [4, 7], [7, 4], [4, 1]];
        let middle_line = [int_pnt![2, 3], int_pnt![6, 3]];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&window);
        overlay.add_string_line(middle_line);

        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        for output_direction in [ContourDirection::CounterClockwise, ContourDirection::Clockwise] {
            for preserve_output_collinear in [false, true] {
                let options = IntOverlayOptions {
                    output_direction,
                    preserve_output_collinear,
                    ..Default::default()
                };
                let shapes = graph.extract_shapes_custom(StringRule::Slice, options);
                let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, options);
                assert_eq!(shapes, hierarchy.shapes.to_shapes());
                assert_eq!(hierarchy.shapes.shape_ranges, [0..2, 2..3, 3..4]);
                assert_eq!(hierarchy.links.len(), 2);
                assert_eq!(hierarchy.links[0].parent_shape_index, 0);
                assert_eq!(hierarchy.links[0].parent_contour_index, 1);
                assert_eq!(hierarchy.links[0].child_shape_index, 1);

                assert_eq!(hierarchy.links[1].parent_shape_index, 0);
                assert_eq!(hierarchy.links[1].parent_contour_index, 1);
                assert_eq!(hierarchy.links[1].child_shape_index, 2);

                let hole = &hierarchy.shapes.contour_ranges[1];
                assert_eq!(hole.len(), if preserve_output_collinear { 6 } else { 4 });
            }
        }
    }

    #[test]
    fn test_5() {
        let paths = int_shape![[[0, 0], [8, 0], [8, 8], [0, 8]]];

        let boundary_cut = int_path![[0, 4], [4, 7], [8, 4], [4, 1]];
        let window = int_path![[1, 6], [2, 6], [2, 7], [1, 7]];

        let mut overlay = StringOverlay::from_shape(&paths);
        overlay.add_string_contour(&boundary_cut);
        overlay.add_string_contour(&window);

        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, Default::default());
        assert_eq!(hierarchy.shapes.shape_ranges, [0..1, 1..3, 3..4, 4..5]);
        assert_eq!(hierarchy.links.len(), 1);
        assert_eq!(hierarchy.links[0].parent_shape_index, 1);
        assert_eq!(hierarchy.links[0].parent_contour_index, 2);
        assert_eq!(hierarchy.links[0].child_shape_index, 3);
    }

    #[test]
    fn test_i64_overlay() {
        let paths = vec![vec![
            IntPoint::<i64>::new(-10, 10),
            IntPoint::new(-10, -10),
            IntPoint::new(10, -10),
            IntPoint::new(10, 10),
        ]];

        let window = vec![
            IntPoint::new(-5, -5),
            IntPoint::new(-5, 5),
            IntPoint::new(5, 5),
            IntPoint::new(5, -5),
        ];

        let mut overlay = StringOverlay::<i64>::from_shape(&paths);
        overlay.add_string_contour(&window);
        let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

        let r = graph.extract_shapes_custom(StringRule::Slice, Default::default());

        assert_eq!(r.len(), 2);
    }
}
