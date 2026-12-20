#[cfg(test)]
mod tests {
    use i_overlay::core::{fill_rule::FillRule, overlay_rule::OverlayRule, solver::Solver};
    use i_overlay::float::overlay::{FloatOverlay, OverlayOptions};
    use i_overlay::mesh::float::{
        outline::offset::OutlineOffset,
        stroke::offset::StrokeOffset,
        style::{OutlineStyle, StrokeStyle},
        variable_stroke::{StrokeVertex, VariableStrokeStyle, offset::VariableStrokeOffset},
    };
    use i_shape::flat::float::FloatFlatContoursBuffer;

    #[test]
    fn mesh_operations_replace_geometry_and_reuse_float_output() {
        let square = [[0.0_f32, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
        let path = [[1000.0, 500.0], [1200.0, 500.0]];
        let vertices = [
            StrokeVertex::new([0.0, 0.0], 0.01),
            StrokeVertex::new([0.1, 0.0], 0.04),
        ];
        let stroke = StrokeStyle::new(2.0);
        let outline = OutlineStyle::new(1.0);
        let variable = VariableStrokeStyle::new();
        let mut overlay = FloatOverlay::<[f32; 2]>::new(0);
        let mut output = FloatFlatContoursBuffer::with_capacity(256, 8);
        let mut expected = FloatFlatContoursBuffer::default();
        let points = output.points.as_ptr();
        let ranges = output.ranges.as_ptr();

        for _ in 0..2 {
            let ring = overlay.stroke(&square[..], &stroke, true);
            assert_eq!(ring[0].len(), 2);
            assert_eq!(ring, square.stroke(stroke.clone(), true));

            overlay.outline_into(&square[..], &outline, &mut output);
            square.outline_into(&outline, &mut expected);
            assert_eq!(output, expected);
            assert_eq!(output.ranges.len(), 1);

            let tapered = overlay.variable_stroke(&vertices[..], variable);
            assert_eq!(tapered.len(), 1);
            assert_eq!(tapered, vertices.variable_stroke(variable));

            overlay.stroke_into(&path, &stroke, false, &mut output);
            path.stroke_into(stroke.clone(), false, &mut expected);
            assert_eq!(output, expected);
            assert_eq!(output.points.len(), 4);

            assert_eq!(overlay.outline(&square, &outline), square.outline(&outline));
            overlay.variable_stroke_into(&vertices, variable, &mut output);
            vertices.variable_stroke_into(variable, &mut expected);
            assert_eq!(output, expected);

            overlay.reinit_with_subj(&square);
            overlay.overlay_into(OverlayRule::Subject, FillRule::NonZero, &mut output);
            assert_eq!(output.points.len(), 4);
            assert_eq!(output.points.as_ptr(), points);
            assert_eq!(output.ranges.as_ptr(), ranges);
        }
    }

    #[test]
    fn empty_and_subpixel_inputs_clear_geometry_and_output() {
        let path = [[0.0, 0.0], [10.0, 0.0]];
        let thin = StrokeStyle::new(0.00001);
        let vertices = path.map(|point| StrokeVertex::new(point, thin.width));
        let empty: Vec<Vec<[f64; 2]>> = vec![];
        let mut overlay = FloatOverlay::<_, i16>::new(0);
        let mut output = FloatFlatContoursBuffer::default();
        for op in 0..5 {
            overlay.stroke_into(&path, &StrokeStyle::new(1.0), false, &mut output);
            assert!(!output.is_empty());
            match op {
                0 => overlay.stroke_into(&path, &thin, false, &mut output),
                1 => overlay.stroke_into(&empty, &thin, false, &mut output),
                2 => overlay.outline_into(&empty, &OutlineStyle::new(1.0), &mut output),
                3 => overlay.variable_stroke_into(&vertices, Default::default(), &mut output),
                _ => overlay.variable_stroke_into(&vertices[..1], Default::default(), &mut output),
            }
            assert!(output.points.is_empty());
            assert!(output.ranges.is_empty());
            assert!(
                overlay
                    .overlay(OverlayRule::Subject, FillRule::Positive)
                    .is_empty()
            );
        }
    }

    #[test]
    fn area_threshold_survives_changes_in_mesh_and_boolean_scale() {
        let mut options = OverlayOptions::<f64, i64>::default();
        options.min_output_area = 2.0;
        let mut overlay = FloatOverlay::new_empty(options, Solver::LIST, 0);
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let big = square.map(|[x, y]| [x * 1e24, y * 1e24]);
        let style = OutlineStyle::new(0.0);
        assert!(overlay.outline(&square, &style).is_empty());
        assert_eq!(overlay.outline(&big, &style).len(), 1);
        assert!(
            overlay
                .stroke(&square[..2], &StrokeStyle::new(1.0), false)
                .is_empty()
        );
        let vertices = square[..2]
            .iter()
            .map(|&p| StrokeVertex::new(p, 0.5))
            .collect::<Vec<_>>();
        assert!(overlay.variable_stroke(&vertices, Default::default()).is_empty());
        overlay.reinit_with_subj(&big);
        overlay.reinit_with_subj_and_clip(&square, &square);
        assert!(overlay.overlay(OverlayRule::Union, FillRule::NonZero).is_empty());
        assert_eq!(overlay.outline(&square, &OutlineStyle::new(1.0)).len(), 1);
    }

    #[test]
    fn fixed_and_automatic_mesh_operations_share_one_overlay() {
        let square = [[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
        let path = &square[..2];
        let vertices = [StrokeVertex::new(path[0], 1.0), StrokeVertex::new(path[1], 2.0)];
        let stroke = StrokeStyle::new(1.0);
        let outline = OutlineStyle::new(0.25);
        let variable = VariableStrokeStyle::new();
        let mut overlay = FloatOverlay::<[f64; 2], i64>::new(0);
        let mut output = FloatFlatContoursBuffer::with_capacity(256, 8);
        let points = output.points.as_ptr();

        for scale in [1.0, 1000.0, 1.0] {
            let coarse = scale == 1.0;
            let shapes = overlay.stroke_fixed_scale(path, &stroke, false, scale).unwrap();
            assert_eq!(shapes.is_empty(), coarse);
            overlay
                .stroke_fixed_scale_into(path, &stroke, false, scale, &mut output)
                .unwrap();
            assert_eq!(
                output.to_contours(),
                shapes.into_iter().flatten().collect::<Vec<_>>()
            );

            let shapes = overlay.outline_fixed_scale(&square, &outline, scale).unwrap();
            assert_eq!(
                shapes[0][0].iter().map(|p| p[0]).fold(0.0, f64::min),
                if coarse { 0.0 } else { -0.25 }
            );
            overlay
                .outline_fixed_scale_into(&square, &outline, scale, &mut output)
                .unwrap();
            assert_eq!(output.to_contours(), shapes[0]);

            let shapes = overlay
                .variable_stroke_fixed_scale(&vertices[..], variable, scale)
                .unwrap();
            assert_eq!(shapes.is_empty(), coarse);
            overlay
                .variable_stroke_fixed_scale_into(&vertices[..], variable, scale, &mut output)
                .unwrap();
            assert_eq!(
                output.to_contours(),
                shapes.into_iter().flatten().collect::<Vec<_>>()
            );
            assert_eq!(output.points.as_ptr(), points);
            assert_eq!(overlay.stroke(path, &stroke, false).len(), 1);
        }
    }

    #[test]
    fn fixed_scale_errors_preserve_the_overlay_and_output() {
        use i_overlay::float::scale::FixedScaleOverlayError;

        let square = [[0.0_f64, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
        let mut overlay = FloatOverlay::<_, i16>::from_subj(&square);
        let mut output = FloatFlatContoursBuffer::default();
        overlay.overlay_into(OverlayRule::Subject, FillRule::NonZero, &mut output);
        let expected = output.clone();
        assert!(!expected.is_empty());

        let empty: Vec<Vec<[f64; 2]>> = vec![];
        assert_eq!(
            overlay.stroke_fixed_scale_into(&empty, &StrokeStyle::new(1.0), false, 0.0, &mut output),
            Err(FixedScaleOverlayError::ScaleNonPositive)
        );
        assert_eq!(
            overlay.outline_fixed_scale_into(&square, &OutlineStyle::new(1.0), 2048.0, &mut output),
            Err(FixedScaleOverlayError::ScaleTooLarge)
        );
        let vertices = [StrokeVertex::new([f64::NAN, 0.0], 1.0)];
        assert!(matches!(
            overlay.variable_stroke_fixed_scale_into(&vertices, Default::default(), 1.0, &mut output),
            Err(FixedScaleOverlayError::InvalidRect(_))
        ));
        assert_eq!(output, expected);
        overlay.overlay_into(OverlayRule::Subject, FillRule::NonZero, &mut output);
        assert_eq!(output, expected);
        overlay
            .stroke_fixed_scale_into(&empty, &StrokeStyle::new(1.0), false, 1.0, &mut output)
            .unwrap();
        assert!(output.points.is_empty() && output.ranges.is_empty());
        assert!(
            overlay
                .overlay(OverlayRule::Subject, FillRule::NonZero)
                .is_empty()
        );
    }

    #[test]
    fn fixed_scale_cleanup_accepts_points_rounded_outside_input_bounds() {
        let square = [[0.0_f32, 0.0], [3.5, 0.0], [3.5, 3.5], [0.0, 3.5]];
        let mut overlay = FloatOverlay::<[f32; 2]>::new(0);
        let style = OutlineStyle::new(0.0);
        let shapes = overlay.outline_fixed_scale(&square, &style, 1.0).unwrap();
        assert!(shapes[0][0].contains(&[-0.25, 3.75]));
        let mut output = FloatFlatContoursBuffer::default();
        overlay
            .outline_fixed_scale_into(&square, &style, 1.0, &mut output)
            .unwrap();
        assert_eq!(output.to_contours(), shapes[0]);
    }
}
