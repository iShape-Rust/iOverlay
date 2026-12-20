use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay_rule::OverlayRule;
use crate::float::overlay::{FloatOverlay, OverlayOptions};
use crate::float::scale::FixedScaleOverlayError;
use crate::mesh::float::style::StrokeStyle;
use i_float::float::compatible::FloatPointCompatible;
use i_float::float::number::FloatNumber;
use i_float::float::rect::FloatRect;
use i_float::int::number::uint::UIntNumber;
use i_float::int::number::wide_int::WideIntNumber;
use i_shape::base::data::Shapes;
use i_shape::flat::float::FloatFlatContoursBuffer;
use i_shape::float::adapter::ResourceToIntIter;
use i_shape::source::float::resource::ShapeResource;

/// Trait for generating stroke outlines from float paths.
///
/// Default methods use the `i32` integer engine. Use the `*_as::<I>` methods when you need to
/// select `i16`, `i32`, or `i64` explicitly.
///
/// # Example
///
/// ```
/// use i_overlay::mesh::float::stroke::offset::StrokeOffset;
/// use i_overlay::mesh::float::style::StrokeStyle;
///
/// let path = [[0.0, 0.0], [10.0, 0.0]];
/// let style = StrokeStyle::new(2.0);
///
/// let result = path.stroke_as::<i64>(style, false);
///
/// assert_eq!(result.len(), 1);
/// ```
pub trait StrokeOffset<P: FloatPointCompatible> {
    /// Generates a stroke shapes for paths, contours, or shapes.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    ///
    /// # Returns
    /// A collection of `Shapes<P>` representing the stroke geometry.
    ///
    /// Note: Outer boundary paths have a counterclockwise order, and holes have a clockwise order.
    fn stroke(&self, style: StrokeStyle<P>, is_closed_path: bool) -> Shapes<P>;

    /// Generates stroke contours directly into a flat buffer.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `output`: Destination buffer that receives resulting contours. Existing contents are replaced.
    fn stroke_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        output: &mut FloatFlatContoursBuffer<P>,
    );

    /// Generates a stroke mesh for paths, contours, or shapes with optional filtering and scaling.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `options`: Adjust custom behavior.
    ///
    /// # Returns
    /// A collection of `Shapes<P>` representing the stroke geometry.
    ///
    /// Note: Outer boundary paths have a **main_direction** order, and holes have an opposite to **main_direction** order.
    fn stroke_custom(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
    ) -> Shapes<P>;

    /// Generates stroke contours directly into a flat buffer with custom overlay options.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `options`: Adjust custom behavior.
    /// - `output`: Destination buffer that receives resulting contours. Existing contents are replaced.
    fn stroke_custom_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    );

    /// Generates a stroke shapes for paths, contours, or shapes with a fixed float-to-integer scale.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `scale`: Fixed float-to-integer scale. Use `scale = 1.0 / grid_size` if you prefer grid size semantics.
    ///
    /// # Returns
    /// A collection of `Shapes<P>` representing the stroke geometry.
    ///
    /// Note: Outer boundary paths have a counterclockwise order, and holes have a clockwise order.
    fn stroke_fixed_scale(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>;

    /// Generates stroke contours directly into a flat buffer with a fixed float-to-integer scale.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `scale`: Fixed float-to-integer scale. Use `scale = 1.0 / grid_size` if you prefer grid size semantics.
    /// - `output`: Destination buffer that receives resulting contours. Existing contents are replaced on success.
    fn stroke_fixed_scale_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>;

    /// Generates a stroke mesh for paths, contours, or shapes with optional filtering and fixed scaling.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `options`: Adjust custom behavior.
    /// - `scale`: Fixed float-to-integer scale. Use `scale = 1.0 / grid_size` if you prefer grid size semantics.
    ///
    /// # Returns
    /// A collection of `Shapes<P>` representing the stroke geometry.
    ///
    /// Note: Outer boundary paths have a **main_direction** order, and holes have an opposite to **main_direction** order.
    fn stroke_custom_fixed_scale(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>;

    /// Generates stroke contours directly into a flat buffer with custom options and fixed scaling.
    ///
    /// - `style`: Defines the stroke properties, including width, line caps, and joins.
    /// - `is_closed_path`: Specifies whether the path is closed (true) or open (false).
    /// - `options`: Adjust custom behavior.
    /// - `scale`: Fixed float-to-integer scale. Use `scale = 1.0 / grid_size` if you prefer grid size semantics.
    /// - `output`: Destination buffer that receives resulting contours. Existing contents are replaced on success.
    fn stroke_custom_fixed_scale_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>;

    /// Same as [`Self::stroke`], but with an explicit integer engine.
    fn stroke_as<I>(&self, style: StrokeStyle<P>, is_closed_path: bool) -> Shapes<P>
    where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_into`], but with an explicit integer engine.
    fn stroke_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_custom`], but with an explicit integer engine.
    fn stroke_custom_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
    ) -> Shapes<P>
    where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_custom_into`], but with an explicit integer engine.
    fn stroke_custom_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_fixed_scale`], but with an explicit integer engine.
    fn stroke_fixed_scale_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_fixed_scale_into`], but with an explicit integer engine.
    fn stroke_fixed_scale_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_custom_fixed_scale`], but with an explicit integer engine.
    fn stroke_custom_fixed_scale_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static;

    /// Same as [`Self::stroke_custom_fixed_scale_into`], but with an explicit integer engine.
    fn stroke_custom_fixed_scale_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static;
}

impl<S, P> StrokeOffset<P> for S
where
    S: ShapeResource<P>,
    P: FloatPointCompatible + 'static,
{
    fn stroke(&self, style: StrokeStyle<P>, is_closed_path: bool) -> Shapes<P> {
        self.stroke_custom(style, is_closed_path, Default::default())
    }

    fn stroke_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.stroke_custom_into(style, is_closed_path, Default::default(), output)
    }

    fn stroke_custom(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
    ) -> Shapes<P> {
        self.stroke_custom_as::<i32>(style, is_closed_path, options)
    }

    fn stroke_custom_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.stroke_custom_into_as::<i32>(style, is_closed_path, options, output)
    }

    fn stroke_fixed_scale(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        self.stroke_custom_fixed_scale(style, is_closed_path, Default::default(), scale)
    }

    fn stroke_fixed_scale_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        self.stroke_custom_fixed_scale_into(style, is_closed_path, Default::default(), scale, output)
    }

    fn stroke_custom_fixed_scale(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        self.stroke_custom_fixed_scale_as::<i32>(style, is_closed_path, options, scale)
    }

    fn stroke_custom_fixed_scale_into(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        self.stroke_custom_fixed_scale_into_as::<i32>(style, is_closed_path, options, scale, output)
    }

    fn stroke_as<I>(&self, style: StrokeStyle<P>, is_closed_path: bool) -> Shapes<P>
    where
        I: OverlayInt + 'static,
    {
        self.stroke_custom_as::<I>(style, is_closed_path, Default::default())
    }

    fn stroke_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static,
    {
        self.stroke_custom_into_as::<I>(style, is_closed_path, Default::default(), output)
    }

    fn stroke_custom_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
    ) -> Shapes<P>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0).stroke(self, &style, is_closed_path)
    }

    fn stroke_custom_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        output: &mut FloatFlatContoursBuffer<P>,
    ) where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0).stroke_into(
            self,
            &style,
            is_closed_path,
            output,
        )
    }

    fn stroke_fixed_scale_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        self.stroke_custom_fixed_scale_as::<I>(style, is_closed_path, Default::default(), scale)
    }

    fn stroke_fixed_scale_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        self.stroke_custom_fixed_scale_into_as::<I>(style, is_closed_path, Default::default(), scale, output)
    }

    fn stroke_custom_fixed_scale_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0).stroke_fixed_scale(
            self,
            &style,
            is_closed_path,
            scale,
        )
    }

    fn stroke_custom_fixed_scale_into_as<I>(
        &self,
        style: StrokeStyle<P>,
        is_closed_path: bool,
        options: OverlayOptions<P::Scalar, I>,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError>
    where
        I: OverlayInt + 'static,
    {
        FloatOverlay::<P, I>::new_empty(options, Default::default(), 0).stroke_fixed_scale_into(
            self,
            &style,
            is_closed_path,
            scale,
            output,
        )
    }
}

impl<P, I> FloatOverlay<P, I>
where
    P: FloatPointCompatible,
    I: OverlayInt,
{
    pub fn stroke<S: ShapeResource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: &StrokeStyle<P>,
        closed: bool,
    ) -> Shapes<P> {
        self.build_stroke(source, style, closed, None)
            .expect("Invalid offset bounds");
        self.overlay(OverlayRule::Subject, FillRule::Positive)
    }

    pub fn stroke_into<S: ShapeResource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: &StrokeStyle<P>,
        closed: bool,
        output: &mut FloatFlatContoursBuffer<P>,
    ) {
        self.build_stroke(source, style, closed, None)
            .expect("Invalid offset bounds");
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output)
    }

    pub fn stroke_fixed_scale<S: ShapeResource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: &StrokeStyle<P>,
        closed: bool,
        scale: P::Scalar,
    ) -> Result<Shapes<P>, FixedScaleOverlayError> {
        FixedScaleOverlayError::validate_scale(scale)?;
        self.build_stroke(source, style, closed, Some(scale))?;
        Ok(self.overlay(OverlayRule::Subject, FillRule::Positive))
    }

    pub fn stroke_fixed_scale_into<S: ShapeResource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: &StrokeStyle<P>,
        closed: bool,
        scale: P::Scalar,
        output: &mut FloatFlatContoursBuffer<P>,
    ) -> Result<(), FixedScaleOverlayError> {
        FixedScaleOverlayError::validate_scale(scale)?;
        self.build_stroke(source, style, closed, Some(scale))?;
        self.overlay_into(OverlayRule::Subject, FillRule::Positive, output);
        Ok(())
    }

    fn build_stroke<S: ShapeResource<P> + ?Sized>(
        &mut self,
        source: &S,
        style: &StrokeStyle<P>,
        closed: bool,
        scale: Option<P::Scalar>,
    ) -> Result<(), FixedScaleOverlayError> {
        if source.iter_paths().next().is_none() {
            self.clear();
            return Ok(());
        }

        let mut rect = FloatRect::with_iter(source.iter_paths().flatten())?.unwrap_or(FloatRect::zero());
        rect.add_offset(style.padding())?;
        self.update_mesh_adapter(rect, scale)?;

        let r = P::Scalar::from_float(0.5 * style.width.to_f64());
        if self.adapter.round_len_to_int(r).to_wide().unsigned_abs() <= I::WideUInt::ONE {
            self.clear();
            return Ok(());
        }

        let paths = source.iter_int_paths(&self.adapter);
        let style = style.to_int(&self.adapter);
        self.overlay.build_stroke_iter(paths, &style, closed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::mesh::float::stroke::offset::StrokeOffset;
    use crate::mesh::float::style::{LineCap, LineJoin, StrokeStyle};
    use alloc::rc::Rc;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::f32::consts::PI;
    use i_shape::flat::float::FloatFlatContoursBuffer;

    #[test]
    fn test_custom_cap_extent_is_included_in_stroke_bounds() {
        let path = [[0.0_f64, 0.0], [10.0, 0.0]];
        // The template has zero width and height, but extends 100 radii
        // from the endpoint after rotation and translation.
        let cap = LineCap::Custom(Rc::from(vec![[100.0, 0.0]]));
        let style = StrokeStyle::new(2.0).start_cap(cap.clone()).end_cap(cap);

        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].len(), 1);
        let contour = &shapes[0][0];
        assert_eq!(contour.len(), 6);
        for point in [
            [-100.0, 0.0],
            [0.0, -1.0],
            [10.0, -1.0],
            [110.0, 0.0],
            [10.0, 1.0],
            [0.0, 1.0],
        ] {
            assert!(contour.contains(&point), "missing cap/stroke vertex: {point:?}");
        }
    }

    #[test]
    fn test_doc() {
        let path = [
            [2.0, 1.0],
            [5.0, 1.0],
            [8.0, 4.0],
            [11.0, 4.0],
            [11.0, 1.0],
            [8.0, 1.0],
            [5.0, 4.0],
            [2.0, 4.0],
        ];

        let style = StrokeStyle::new(1.0)
            .line_join(LineJoin::Miter(1.0))
            .start_cap(LineCap::Round(0.1))
            .end_cap(LineCap::Square);

        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 2);
    }

    #[test]
    fn test_simple() {
        let path = [[0.0, 0.0], [10.0, 0.0]];

        let style = StrokeStyle::new(2.0);
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);
    }

    #[test]
    fn test_simple_as() {
        let path = [[0.0, 0.0], [10.0, 0.0]];

        let style = StrokeStyle::new(2.0);
        let shapes = path.stroke_as::<i64>(style, false);

        assert_eq!(shapes.len(), 1);
    }

    #[test]
    fn test_bevel_join() {
        let path = [[-10.0, 0.0], [0.0, 0.0], [0.0, 10.0]];

        let style = StrokeStyle::new(2.0);
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 1);

        let path = shape.first().unwrap();
        assert_eq!(path.len(), 7);
    }

    #[test]
    fn test_round_join() {
        let path = [[-10.0, 0.0], [0.0, 0.0], [0.0, 10.0]];

        let style = StrokeStyle::new(2.0).line_join(LineJoin::Round(0.25 * PI));
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 1);
    }

    #[test]
    fn test_miter_join_turn_right() {
        let path = [[-6.0, -12.0], [0.0, 0.0], [6.0, -12.0]];

        let style = StrokeStyle::new(2.0).line_join(LineJoin::Miter(5.0 * PI / 180.0));
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 1);
    }

    #[test]
    fn test_simple_closed() {
        let path = [[-5.0, -5.0], [-5.0, 5.0], [5.0, 5.0], [5.0, -5.0]];

        let style = StrokeStyle::new(2.0);

        let shapes = path.stroke_custom(style, true, Default::default());
        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 2);

        assert_eq!(shape[0].len(), 8);
        assert_eq!(shape[1].len(), 4);
    }

    #[test]
    fn test_miter_0() {
        let path = [
            [550.0, 225.0],
            [500.0, 250.0],
            [450.0, 275.0],
            [500.0, 300.0],
            [550.0, 325.0],
        ];

        let style = StrokeStyle::new(10.0).line_join(LineJoin::Miter(0.1));

        let shapes = path.stroke_custom(style, false, Default::default());
        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 1);
    }

    #[test]
    fn test_miter_1() {
        let path = [[100.0, 100.0], [200.0, 200.0], [150.0, 250.0]];

        let style = StrokeStyle::new(10.0).line_join(LineJoin::Miter(0.1));

        let shapes = path.stroke_custom(style, false, Default::default());
        assert_eq!(shapes.len(), 1);

        let shape = shapes.first().unwrap();
        assert_eq!(shape.len(), 1);
    }

    #[test]
    fn test_degenerate_0() {
        let path: Vec<[f64; 2]> = Vec::new();

        let style = StrokeStyle::new(2.0);
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 0);
    }

    #[test]
    fn test_degenerate_1() {
        let path = [[0.0, 0.0]];

        let style = StrokeStyle::new(2.0);
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 0);
    }

    #[test]
    fn test_degenerate_2() {
        let path = [[0.0, 0.0]];

        let style = StrokeStyle::new(2.0).end_cap(LineCap::Round(0.25 * PI));
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 0);
    }

    #[test]
    fn test_degenerate_3() {
        let path = [[0.0, 0.0]];

        let style = StrokeStyle::new(2.0)
            .start_cap(LineCap::Butt)
            .end_cap(LineCap::Round(0.25 * PI));
        let shapes = path.stroke(style, false);

        assert_eq!(shapes.len(), 0);
    }

    #[test]
    fn test_zero_width_returns_empty_geometry() {
        let path = [[0.0, 0.0], [10.0, 0.0]];

        let shapes = path.stroke(StrokeStyle::new(0.0), false);

        assert!(shapes.is_empty());
    }

    #[test]
    fn test_near_zero_width_returns_empty_geometry_at_fixed_scale() {
        let path = [[0.0, 0.0], [10.0, 0.0]];

        let shapes = path
            .stroke_fixed_scale(StrokeStyle::new(0.1), false, 10.0)
            .unwrap();

        assert!(shapes.is_empty());
    }

    #[test]
    fn test_repeated_points_do_not_change_stroke_geometry() {
        let path = [[0.0, 0.0], [0.0, 0.0], [10.0, 0.0], [10.0, 0.0]];
        let expected_path = [[0.0, 0.0], [10.0, 0.0]];
        let style = StrokeStyle::new(2.0);

        let shapes = path.stroke_fixed_scale(style.clone(), false, 10.0).unwrap();
        let expected = expected_path.stroke_fixed_scale(style, false, 10.0).unwrap();

        assert_eq!(shapes, expected);
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].len(), 1);
        assert_eq!(shapes[0][0].len(), 4);
    }

    #[test]
    fn test_many_paths() {
        let paths = [vec![[0.0, 0.0], [5.0, 0.0]], vec![[0.0, 0.0], [5.0, -5.0]]];

        let style = StrokeStyle::new(2.0)
            .start_cap(LineCap::Butt)
            .end_cap(LineCap::Butt);
        let shapes = paths.stroke(style, false);

        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].len(), 1);
        assert_eq!(shapes[0][0].len(), 8);
    }

    #[test]
    fn test_stroke_fixed_scale_ok() {
        let path = [[0.0, 0.0], [10.0, 0.0]];
        let style = StrokeStyle::new(2.0);

        let shapes = path.stroke_fixed_scale(style, false, 10.0).unwrap();

        assert_eq!(shapes.len(), 1);
    }

    #[test]
    fn test_stroke_into_ok() {
        let path = [[0.0, 0.0], [10.0, 0.0]];
        let style = StrokeStyle::new(2.0);
        let mut output = FloatFlatContoursBuffer::default();

        path.stroke_into(style, false, &mut output);

        assert!(!output.is_empty());
        assert!(!output.ranges.is_empty());
    }

    #[test]
    fn test_stroke_fixed_scale_into_ok() {
        let path = [[0.0, 0.0], [10.0, 0.0]];
        let style = StrokeStyle::new(2.0);
        let mut output = FloatFlatContoursBuffer::default();

        path.stroke_fixed_scale_into(style, false, 10.0, &mut output)
            .unwrap();

        assert!(!output.is_empty());
        assert!(!output.ranges.is_empty());
    }

    #[test]
    fn test_stroke_fixed_scale_invalid() {
        let path = [[0.0, 0.0], [10.0, 0.0]];
        let style = StrokeStyle::new(2.0);

        assert!(path.stroke_fixed_scale(style.clone(), false, 0.0).is_err());
        assert!(path.stroke_fixed_scale(style.clone(), false, -1.0).is_err());
        assert!(path.stroke_fixed_scale(style.clone(), false, f64::NAN).is_err());
        assert!(
            path.stroke_fixed_scale(style.clone(), false, f64::INFINITY)
                .is_err()
        );
    }
}
