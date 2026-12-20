use crate::build::builder::GraphBuilder;
use crate::core::fill_rule::FillRule;
use crate::core::integer::OverlayInt;
use crate::core::overlay::{IntOverlayOptions, ShapeType, SortBuffer};
use crate::core::solver::Solver;
use crate::geom::x_segment::XSegment;
use crate::segm::build::BuildSegments;
use crate::segm::segment::Segment;
use crate::segm::string::STRING_BACK_CLIP;
use crate::segm::string::STRING_FORWARD_CLIP;
use crate::segm::string::ShapeCountString;
use crate::split::solver::SplitSolver;
use crate::string::clip::ClipRule;
use crate::string::graph::StringGraph;
use crate::string::line::IntLine;
use alloc::vec::Vec;
use core::cmp::Ordering;
use i_float::int::point::IntPoint;
use i_shape::int::path::IntPath;
use i_shape::int::shape::{IntContour, IntShape};
use i_shape::source::int::resource::IntShapeResource;

/// Integer polygon and string overlay builder.
///
/// Polygon and string coordinates must satisfy the
/// [integer coordinate range](crate::core::integer). Bounds are not checked.
pub struct StringOverlay<I: OverlayInt> {
    pub options: IntOverlayOptions<I::WideUInt>,
    pub sort_buffer: Option<SortBuffer<I, ShapeCountString>>,
    pub(super) segments: Vec<Segment<ShapeCountString, I>>,
    pub(crate) split_solver: SplitSolver<I>,
    pub(crate) graph_builder: GraphBuilder<ShapeCountString, Vec<usize>, I>,
}

impl<I> StringOverlay<I>
where
    I: OverlayInt,
{
    /// Constructs a new `StringOverlay` instance, initializing it with a capacity that should closely match the total count of edges from all shapes being processed.
    /// This pre-allocation helps in optimizing memory usage and performance.
    /// - `capacity`: The initial capacity for storing edge data. Ideally, this should be set to the sum of the edges of all shapes to be added to the overlay, ensuring efficient data management.
    #[inline]
    pub fn new(capacity: usize) -> Self {
        Self {
            options: Default::default(),
            sort_buffer: None,
            segments: Vec::with_capacity(capacity),
            split_solver: SplitSolver::new(),
            graph_builder: GraphBuilder::<ShapeCountString, Vec<usize>, I>::new(),
        }
    }

    /// Constructs a new `StringOverlay` instance, initializing it with a capacity that should closely match the total count of edges from all shapes being processed.
    /// This pre-allocation helps in optimizing memory usage and performance.
    /// - `capacity`: The initial capacity for storing edge data. Ideally, this should be set to the sum of the edges of all shapes to be added to the overlay, ensuring efficient data management.
    /// - `options`: Adjust custom behavior.
    pub fn with_options(capacity: usize, options: IntOverlayOptions<I::WideUInt>) -> Self {
        Self {
            options,
            sort_buffer: None,
            segments: Vec::with_capacity(capacity),
            split_solver: SplitSolver::new(),
            graph_builder: GraphBuilder::<ShapeCountString, Vec<usize>, I>::new(),
        }
    }

    /// Creates an overlay from polygon paths, interpreted as closed contours.
    pub fn from_shape<R: IntShapeResource<I> + ?Sized>(shape: &R) -> Self {
        Self::from_shape_custom(shape, Default::default())
    }

    /// Creates a polygon overlay with custom output options.
    pub fn from_shape_custom<R: IntShapeResource<I> + ?Sized>(
        shape: &R,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Self {
        let capacity = shape.iter_paths().map(|path| path.len()).sum();
        let mut overlay = Self::with_options(capacity, options);
        overlay.add_shape_source(shape);
        overlay
    }

    /// Creates an overlay from closed polygon contours and open string paths.
    /// String paths are not implicitly closed, regardless of their storage type.
    pub fn from_shape_and_string<R0, R1>(shape: &R0, string: &R1) -> Self
    where
        R0: IntShapeResource<I> + ?Sized,
        R1: IntShapeResource<I> + ?Sized,
    {
        Self::from_shape_and_string_custom(shape, string, Default::default())
    }

    /// Creates an overlay from closed polygon contours and open strings with custom options.
    pub fn from_shape_and_string_custom<R0, R1>(
        shape: &R0,
        string: &R1,
        options: IntOverlayOptions<I::WideUInt>,
    ) -> Self
    where
        R0: IntShapeResource<I> + ?Sized,
        R1: IntShapeResource<I> + ?Sized,
    {
        let capacity = shape
            .iter_paths()
            .chain(string.iter_paths())
            .map(|path| path.len())
            .sum();
        let mut overlay = Self::with_options(capacity, options);
        overlay.add_shape_source(shape);
        overlay.add_string_source(string);
        overlay
    }

    /// Adds resource paths as closed polygon contours.
    pub fn add_shape_source<R: IntShapeResource<I> + ?Sized>(&mut self, resource: &R) {
        for contour in resource.iter_paths() {
            self.add_shape_contour(contour);
        }
    }

    /// Adds resource paths as open strings, without a closing edge.
    pub fn add_string_source<R: IntShapeResource<I> + ?Sized>(&mut self, resource: &R) {
        for path in resource.iter_paths() {
            self.add_string_path(path);
        }
    }

    /// Adds resource paths as closed strings, including the last-to-first edge.
    pub fn add_string_contour_source<R: IntShapeResource<I> + ?Sized>(&mut self, resource: &R) {
        for contour in resource.iter_paths() {
            self.add_string_contour(contour);
        }
    }

    /// Creates a new `StringOverlay` instance and initializes it with a single shape contour.
    /// - `contour`: An array of points that form a closed path.
    #[inline]
    #[deprecated(note = "Use `from_shape` instead.")]
    pub fn with_shape_contour(contour: &[IntPoint<I>]) -> Self {
        Self::from_shape(contour)
    }

    /// Creates a new `StringOverlay` instance and initializes it with multiple shape contours.
    /// - `contours`: An array of `IntContour<I>` instances to be added to the overlay.
    #[inline]
    #[deprecated(note = "Use `from_shape` instead.")]
    pub fn with_shape_contours(contours: &[IntContour<I>]) -> Self {
        Self::from_shape(contours)
    }

    /// Creates a new `StringOverlay` instance and initializes it with s shape.
    /// - `shape`: An `IntShape<I>` instances to be added to the overlay.
    #[inline]
    #[deprecated(note = "Use `from_shape` instead.")]
    pub fn with_shape(shape: &[IntContour<I>]) -> Self {
        Self::from_shape(shape)
    }

    /// Creates a new `StringOverlay` instance and initializes it with subject and clip shapes.
    /// - `shapes`: An array of `IntShape<I>` instances to be added to the overlay.
    #[inline]
    #[deprecated(note = "Use `from_shape` instead.")]
    pub fn with_shapes(shapes: &[IntShape<I>]) -> Self {
        Self::from_shape(shapes)
    }

    /// Adds a path to the overlay using an iterator, allowing for more flexible path input.
    /// This function is particularly useful when working with dynamically generated paths or
    /// when paths are not directly stored in a collection.
    /// - `iter`: An iterator over references to `IntPoint` that defines the path.
    #[inline]
    pub fn add_shape_contour_iter<It: Iterator<Item = IntPoint<I>>>(&mut self, iter: It) {
        self.segments.append_path_iter(iter, ShapeType::Subject, false);
    }

    /// Adds a single path to the overlay as a shape paths.
    /// - `contour`: An array of points that form a closed path.
    #[inline]
    pub fn add_shape_contour(&mut self, contour: &[IntPoint<I>]) {
        self.add_shape_contour_iter(contour.iter().copied());
    }

    /// Adds multiple paths to the overlay as shape paths.
    /// - `contours`: An array of `IntContour<I>` instances to be added to the overlay.
    #[deprecated(note = "Use `add_shape_source` instead.")]
    pub fn add_shape_contours(&mut self, contours: &[IntContour<I>]) {
        for contour in contours.iter() {
            self.add_shape_contour(contour);
        }
    }

    /// Adds a list of shape to the overlay.
    /// - `shapes`: An array of `IntShape<I>` instances to be added to the overlay.
    #[inline]
    #[deprecated(note = "Use `add_shape_source` instead.")]
    pub fn add_shapes(&mut self, shapes: &[IntShape<I>]) {
        for shape in shapes {
            self.add_shape_source(shape);
        }
    }

    /// Adds a single line (open path) to the overlay.
    /// - `line`: An `IntLine` representing the open line (defined by two points).
    #[inline]
    pub fn add_string_line(&mut self, line: IntLine<I>) {
        let a = line[0];
        let b = line[1];
        let segment = match a.cmp(&b) {
            Ordering::Less => Segment {
                x_segment: XSegment { a, b },
                count: ShapeCountString {
                    subj: 0,
                    clip: STRING_BACK_CLIP,
                },
                data: (),
            },
            Ordering::Greater => Segment {
                x_segment: XSegment { a: b, b: a },
                count: ShapeCountString {
                    subj: 0,
                    clip: STRING_FORWARD_CLIP,
                },
                data: (),
            },
            Ordering::Equal => return,
        };

        self.segments.push(segment);
    }

    /// Adds multiple lines (open paths) to the overlay.
    /// - `lines`: An array of `IntLine` instances to be added.
    #[inline]
    pub fn add_string_lines(&mut self, lines: &[IntLine<I>]) {
        for &line in lines {
            self.add_string_line(line);
        }
    }

    /// Adds a string path to the overlay.
    /// - `path`: A path representing a string line.
    #[inline]
    pub fn add_string_path(&mut self, path: &[IntPoint<I>]) {
        if path.len() < 2 {
            return;
        }
        let mut a = if let Some(&p) = path.first() {
            p
        } else {
            return;
        };
        for &b in path.iter().skip(1) {
            self.add_string_line([a, b]);
            a = b;
        }
    }

    /// Adds a string line contour to the overlay.
    /// - `contour`: A contour representing a string line closed path. This path is interpreted as closed, so it doesn’t require the start and endpoint to be the same for processing.
    #[inline]
    pub fn add_string_contour(&mut self, contour: &[IntPoint<I>]) {
        if contour.len() < 2 {
            return;
        }
        let mut a = if let Some(&p) = contour.last() {
            p
        } else {
            return;
        };
        for &b in contour.iter() {
            self.add_string_line([a, b]);
            a = b;
        }
    }

    /// Adds a string line paths to the overlay.
    /// - `paths`: A collection of paths, each representing a string line.
    #[inline]
    #[deprecated(note = "Use `add_string_source` instead.")]
    pub fn add_string_paths(&mut self, paths: &[IntPath<I>]) {
        for path in paths {
            self.add_string_path(path);
        }
    }

    /// Adds a string line contours to the overlay.
    /// - `contours`: A collection of contours, each representing a string line closed path.
    #[inline]
    #[deprecated(note = "Use `add_string_contour_source` instead.")]
    pub fn add_string_contours(&mut self, contours: &[IntContour<I>]) {
        for contour in contours {
            self.add_string_contour(contour);
        }
    }

    /// Clips lines according to the specified build and clip rules.
    /// - `fill_rule`: Specifies the rule determining the filled areas, influencing the inclusion of line segments.
    /// - `clip_rule`: The rule for clipping, determining how the boundary and inversion settings affect the result.
    /// # Returns
    /// A vector of `IntPath<I>` instances representing the clipped sections of the input lines.
    #[inline]
    pub fn clip_string_lines(self, fill_rule: FillRule, clip_rule: ClipRule) -> Vec<IntPath<I>> {
        self.clip_string_lines_with_solver(fill_rule, clip_rule, Default::default())
    }

    /// Clips lines according to the specified build and clip rules.
    /// - `fill_rule`: Specifies the rule determining the filled areas, influencing the inclusion of line segments.
    /// - `clip_rule`: The rule for clipping, determining how the boundary and inversion settings affect the result.
    /// - `solver`: A solver type to be used for advanced control over the graph building process.
    ///
    /// # Returns
    /// A vector of `IntPath<I>` instances representing the clipped sections of the input lines.
    #[inline]
    pub fn clip_string_lines_with_solver(
        mut self,
        fill_rule: FillRule,
        clip_rule: ClipRule,
        solver: Solver,
    ) -> Vec<IntPath<I>> {
        let sort_buffer = self.sort_buffer.get_or_insert_default();
        self.split_solver
            .split_segments(&mut self.segments, &solver, sort_buffer);
        if self.segments.is_empty() {
            return Vec::new();
        }
        self.graph_builder
            .build_string_clip(
                fill_rule,
                clip_rule,
                &solver,
                &self.segments,
                &mut sort_buffer.ends,
            )
            .into_clip_string_lines()
    }

    /// Builds and returns a lightweight, borrowed view of the overlay graph.
    /// This graph is used for string operations, enabling analysis and manipulation of geometric data.
    /// - `fill_rule`: The rule that defines how to build shapes (e.g., non-zero, even-odd).
    #[inline]
    pub fn build_graph_view(&mut self, fill_rule: FillRule) -> Option<StringGraph<'_, I>> {
        self.build_graph_view_with_solver(fill_rule, Default::default())
    }

    /// Builds and returns a lightweight, borrowed view of the overlay graph.
    /// This graph is used for string operations, enabling analysis and manipulation of geometric data.
    /// - `fill_rule`: The rule that defines how to build shapes (e.g., non-zero, even-odd).
    /// - `solver`: A solver type to be used for advanced control over the graph building process.
    #[inline]
    pub fn build_graph_view_with_solver(
        &mut self,
        fill_rule: FillRule,
        solver: Solver,
    ) -> Option<StringGraph<'_, I>> {
        let sort_buffer = self.sort_buffer.get_or_insert_default();
        self.split_solver
            .split_segments(&mut self.segments, &solver, sort_buffer);
        if self.segments.is_empty() {
            return None;
        }
        Some(
            self.graph_builder
                .build_string_all(fill_rule, &solver, &self.segments, &mut sort_buffer.ends),
        )
    }
}
