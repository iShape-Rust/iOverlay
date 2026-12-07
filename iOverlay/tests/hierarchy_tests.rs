mod util;
#[cfg(test)]
mod tests {
    use crate::util::overlay::CircleCompare;
    use i_float::int::point::IntPoint;
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::hierarchy::ChildLink;
    use i_overlay::core::overlay::{ContourDirection, IntOverlayOptions, Overlay};
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::string::overlay::StringOverlay;
    use i_overlay::string::rule::StringRule;
    use i_shape::{int_shape, int_shapes};

    fn contour(points: &[[i32; 2]]) -> Vec<IntPoint> {
        points.iter().map(|p| IntPoint::new(p[0], p[1])).collect()
    }

    #[test]
    fn string_hierarchy_links_coincident_holes_and_cutouts() {
        for hole_count in [4, 32] {
            let width = 4 * hole_count + 1;
            let subject = contour(&[[0, 0], [width, 0], [width, 4], [0, 4]]);
            let mut overlay = StringOverlay::from_shape(&subject);
            for index in 0..hole_count {
                let x = 4 * index + 1;
                overlay.add_string_path(&contour(&[[x, 1], [x + 2, 1], [x + 2, 3], [x, 3], [x, 1]]));
            }
            let graph = overlay.build_graph_view(FillRule::NonZero).unwrap();

            for output_direction in [ContourDirection::CounterClockwise, ContourDirection::Clockwise] {
                let options = IntOverlayOptions {
                    output_direction,
                    ..Default::default()
                };
                let hierarchy = graph.extract_shape_hierarchy(StringRule::Slice, options);
                let flat = &hierarchy.shapes;
                assert_eq!(flat.shape_ranges.len(), hole_count as usize + 1);
                assert_eq!(hierarchy.links.len(), hole_count as usize);
                for (index, link) in hierarchy.links.iter().enumerate() {
                    let parent = &flat.shape_ranges[link.parent_shape_index];
                    let child = &flat.shape_ranges[link.child_shape_index];
                    assert_eq!(parent.len(), hole_count as usize + 1);
                    assert_eq!(link.parent_contour_index, parent.start + index + 1);
                    assert_eq!(child.len(), 1);
                    let hole = &flat.points[flat.contour_ranges[link.parent_contour_index].clone()];
                    let cutout = &flat.points[flat.contour_ranges[child.start].clone()];
                    assert_eq!(hole.len(), cutout.len());
                    assert!(hole.iter().all(|point| cutout.contains(point)));
                }
            }
        }
    }

    #[test]
    fn hierarchy_preserves_links_and_honors_collinear_output_option() {
        let subject = vec![
            contour(&[[0, 0], [10, 0], [20, 0], [20, 20], [0, 20]]),
            contour(&[[2, 2], [2, 10], [2, 18], [18, 18], [18, 2]]),
            contour(&[[4, 4], [6, 4], [8, 4], [8, 8], [4, 8]]),
        ];
        for ogc in [false, true] {
            for preserve in [false, true] {
                for direction in [ContourDirection::CounterClockwise, ContourDirection::Clockwise] {
                    let options = IntOverlayOptions {
                        preserve_input_collinear: true,
                        preserve_output_collinear: preserve,
                        output_direction: direction,
                        ogc,
                        ..Default::default()
                    };
                    let mut overlay = Overlay::from_subj_custom(&subject, options, Default::default());
                    let hierarchy = overlay.overlay_hierarchy(OverlayRule::Subject, FillRule::NonZero);
                    let shapes = overlay.overlay(OverlayRule::Subject, FillRule::NonZero);

                    assert_eq!(hierarchy.shapes.to_shapes(), shapes);
                    assert_eq!(hierarchy.shapes.shape_ranges, vec![0..2, 2..3]);
                    assert!(
                        hierarchy
                            .shapes
                            .contour_ranges
                            .iter()
                            .all(|r| r.len() == if preserve { 5 } else { 4 })
                    );
                    assert_eq!(
                        hierarchy.links,
                        vec![ChildLink {
                            parent_shape_index: 0,
                            parent_contour_index: 1,
                            child_shape_index: 1,
                        }]
                    );
                }
            }
        }
    }

    #[test]
    fn island_touching_hole_boundary_keeps_its_parent() {
        for clockwise in [false, true] {
            for island in [
                [[2, 10], [6, 8], [8, 10], [6, 12]],
                [[10, 2], [12, 6], [10, 8], [8, 6]],
                [[18, 10], [14, 12], [12, 10], [14, 8]],
                [[10, 18], [8, 14], [10, 12], [12, 14]],
            ] {
                let subject = vec![
                    contour(&[[0, 0], [20, 0], [20, 20], [0, 20]]),
                    contour(&[[2, 2], [2, 18], [18, 18], [18, 2]]),
                    contour(&island),
                ];
                let mut overlay = Overlay::from_subj(&subject);
                overlay.options.ogc = true;
                overlay.options.output_direction = if clockwise {
                    ContourDirection::Clockwise
                } else {
                    ContourDirection::CounterClockwise
                };
                let hierarchy = overlay.overlay_hierarchy(OverlayRule::Subject, FillRule::NonZero);
                assert_eq!(
                    hierarchy.shapes.shape_ranges.len(),
                    2,
                    "island={island:?}, clockwise={clockwise}, hierarchy={hierarchy:?}"
                );
                assert_eq!(
                    hierarchy.links.len(),
                    1,
                    "island={island:?}, clockwise={clockwise}, hierarchy={hierarchy:?}"
                );
                let link = hierarchy.links[0];
                let parent = &hierarchy.shapes.shape_ranges[link.parent_shape_index];
                let child = &hierarchy.shapes.shape_ranges[link.child_shape_index];
                assert_eq!(parent.len(), 2);
                assert_eq!(child.len(), 1);
                assert_eq!(link.parent_contour_index, parent.start + 1);
            }
        }
    }
    #[test]
    fn holes_sharing_one_vertex_keep_their_own_islands() {
        let outer = contour(&[[0, 0], [40, 0], [40, 40], [0, 40]]);
        let mut subject = vec![outer];
        for rotation in 0..4 {
            let rotate = |mut p: [i32; 2]| {
                for _ in 0..rotation {
                    p = [40 - p[1], p[0]];
                }
                p
            };
            // Clockwise holes touch at (20,20), with one CCW island per hole.
            subject.push(contour(&[[20, 20], [14, 28], [20, 36], [26, 28]].map(rotate)));
            subject.push(contour(&[[19, 27], [21, 27], [21, 29], [19, 29]].map(rotate)));
        }
        for clockwise in [false, true] {
            for reversed_input_order in [false, true] {
                if reversed_input_order {
                    subject.reverse();
                }
                let mut overlay = Overlay::from_subj(&subject);
                overlay.options.ogc = true;
                overlay.options.output_direction = if clockwise {
                    ContourDirection::Clockwise
                } else {
                    ContourDirection::CounterClockwise
                };
                let hierarchy = overlay.overlay_hierarchy(OverlayRule::Subject, FillRule::NonZero);
                let flat = &hierarchy.shapes;
                assert_eq!(flat.shape_ranges.len(), 5, "{hierarchy:?}");
                assert_eq!(hierarchy.links.len(), 4, "{hierarchy:?}");
                let mut total_area_two = 0_i64;
                for shape in &flat.shape_ranges {
                    for (local, range) in flat.contour_ranges[shape.clone()].iter().enumerate() {
                        let path = &flat.points[range.clone()];
                        let area_two: i64 = path
                            .iter()
                            .zip(path.iter().cycle().skip(1))
                            .map(|(a, b)| i64::from(a.x) * i64::from(b.y) - i64::from(a.y) * i64::from(b.x))
                            .sum();
                        assert_eq!(area_two < 0, clockwise != (local != 0));
                        total_area_two += area_two;
                        let unique: std::collections::BTreeSet<_> = path.iter().map(|p| (p.x, p.y)).collect();
                        assert_eq!(unique.len(), path.len(), "OGC contour repeats a vertex");
                    }
                }
                assert_eq!(total_area_two.abs(), 2 * (1600 - 4 * 96 + 4 * 4));
                let mut owners = std::collections::BTreeSet::new();
                for link in &hierarchy.links {
                    assert!(owners.insert(link.parent_contour_index));
                    let parent = &flat.shape_ranges[link.parent_shape_index];
                    assert_eq!(parent.len(), 5);
                    assert!(
                        link.parent_contour_index > parent.start && link.parent_contour_index < parent.end
                    );
                    let child = &flat.shape_ranges[link.child_shape_index];
                    assert_eq!(child.len(), 1);
                    let child_points = &flat.points[flat.contour_ranges[child.start].clone()];
                    let hole_points = &flat.points[flat.contour_ranges[link.parent_contour_index].clone()];
                    // Every island vertex must lie strictly inside its convex hole.
                    for p in child_points {
                        let crosses: Vec<_> = hole_points
                            .iter()
                            .zip(hole_points.iter().cycle().skip(1))
                            .map(|(a, b)| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x))
                            .collect();
                        assert!(
                            crosses.iter().all(|&c| c > 0) || crosses.iter().all(|&c| c < 0),
                            "wrong hole owner: {hierarchy:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn one_inner_shape() {
        #[rustfmt::skip]
            let mut shapes = int_shapes![
              [
                [[0, 0], [11, 0], [11, 9], [0, 9]],
                [[1, 1], [1, 5], [5, 5], [5, 1]],
                [[6, 1], [6, 5], [10, 5], [10, 1]],
                [[1, 6], [1, 8], [3, 8], [3, 6]],
                [[4, 6], [4, 8], [7, 8], [7, 6]],
                [[8, 6], [8, 8], [10, 8], [10, 6]]
              ],
              [
                [[0, -5], [4, -5], [4, -1], [0, -1]],
                [[1, -4], [3, -4], [3, -2], [1, -2]]
              ],
              [
                [[7, -3], [9, -3], [9, -1], [7, -1]]
              ]
            ];
        let inner_shape = int_shape![[[7, 2], [9, 2], [9, 4], [7, 4]]];
        shapes.push(inner_shape.clone());

        let hierarchy =
            Overlay::from_subj(&shapes).overlay_hierarchy(OverlayRule::Subject, FillRule::NonZero);

        let flat = &hierarchy.shapes;
        assert_eq!(flat.shape_ranges.len(), 4);
        assert_eq!(hierarchy.links.len(), 1);

        let link = hierarchy.links[0];
        let parent = &flat.shape_ranges[link.parent_shape_index];
        let child = &flat.shape_ranges[link.child_shape_index];
        assert!((parent.start + 1..parent.end).contains(&link.parent_contour_index));

        let contour_at = |index: usize| &flat.points[flat.contour_ranges[index].clone()];
        assert!(contour_at(parent.start).are_equal(&shapes[0][0]));
        assert!(contour_at(link.parent_contour_index).are_equal(&shapes[0][2]));
        assert!(contour_at(child.start).are_equal(&inner_shape[0]));
    }
}
