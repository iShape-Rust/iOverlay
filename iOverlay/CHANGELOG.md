## [9.5.0] - 2026-12-24

### Added

- Optional `godot` feature, which toggles `godot` support in `i_float`

## [9.4.0] - 2026-12-20

### Added

- `Overlay::outline`, `Overlay::stroke`, and `Overlay::variable_stroke` let you reuse one `Overlay` instance for integer geometry. Their `*_into` variants also reuse the output `FlatContoursBuffer`.
- `FloatOverlay::new` creates a reusable overlay for floating-point geometry. Use `outline`, `stroke`, and `variable_stroke` for automatic scaling or pass a scale to their `*_fixed_scale` variants. Both support `*_into` methods that reuse a `FloatFlatContoursBuffer`.

### Changed

- Repeated buffering and offset operations now require fewer allocations because `Overlay` reuses internal buffers for sorting and contour extraction.
- `FloatOverlay` reuses its integer contour buffer across mesh and boolean operations.

### Fixed

- `FloatOverlay` now preserves the original `min_output_area` when the scale changes, including after `new_empty`.
- Cleaning `FloatOverlay` results in debug builds no longer panics when rounding to a coarse grid moves points outside the input bounds.

## [9.3.0] - 2026-12-07

### Added

- `StringGraph::extract_shape_hierarchy` returns sliced shapes and links each nested shape to the hole that directly contains it.
- `FlatShapeHierarchy::from_partition` builds the same hierarchy from an existing polygon partition.
- Integer and floating-point hierarchies now provide `local_parent_contour_index` to find a linked hole's contour index within its parent shape.

### Fixed

- Polygon slicing now removes redundant collinear vertices when `preserve_output_collinear` is disabled.

## [9.2.1] - 2026-11-27

### Fixed

- OGC extraction now assigns holes to the correct polygon when a sibling hole touches the outer shell. [#104](https://github.com/iShape-Rust/iOverlay/issues/104)

## [9.2.0] - 2026-11-15

### Changed

- Intersections near a grid node now round to that node. The threshold starts at half a grid unit and halves on each subsequent pass. This can change vertex positions or the number of components or holes in thin geometry.

## [9.1.0] - 2026-10-14
### Changed
- Improved performance for Tree Solver.

### Fixed
- Corrected buffer preallocation in fragment splitting and parallel intersection-mark merging to avoid unnecessary reallocations.
 
## [9.0.0] - 2026-09-19
### Added
- Integer APIs for outlines, strokes, and variable-width strokes.
- Selectable integer and floating-point construction math through `MathMode`.

### Changed
- Moved buffering APIs into `mesh::int` and `mesh::float`.
- Upgraded to `i_float` and `i_shape` 5.x.

### Fixed
- Fragment splitting at column borders.
- Hole binding, OGC contour traversal, and minimum-area filtering.
- Degenerate stroke geometry and miter joins near parallel segments.
- Simplification with positive and negative fill rules.

### Removed
- Removed the `core::divide` API.

## [9.0.1] - 2026-10-08
### Fixed
- Corrected inner stroke joins by connecting offset edges through the join anchor.

## [8.1.0] - 2026-08-16
### Added
- Variable-width strokes.
- Flat shape hierarchy.
- Batch point-location API.

### Fixed
- Stroke and inner-butt edge cases.

## [8.0.0] - 2026-08-02
### Changed
- Introduced the unified `OverlayInt` trait.
- Upgraded to `i_float` and `i_shape` 4.x.
- Improved handling of empty and degenerate geometry.

## [7.0.0] - 2026-06-01
### Added
- Generic integer API supporting `i16`, `i32`, and `i64`.
- Edge attributes and provenance.
- Selectable integer engines for floating-point operations.

## [6.0.0] - 2026-05-02
### Changed
- Simplified the floating-point API using the associated `Scalar` type in `FloatPointCompatible`.
- Upgraded to `i_float` and `i_shape` 2.x.

## [5.0.0] - 2026-04-22
### Changed
- Established Rust 1.88 as the minimum supported Rust version.
- Adopted a SemVer-based release policy.
- Improved performance and moved multithreaded sorting behind a feature.

## [4.0.0] - 2025-05-26
### Changed
- Added `no_std` support.
- Disabled multithreading by default.
- Significantly refactored the public API and internal buffers.

## [3.0.0] - 2025-04-17
### Changed
- Changed the default contour orientation to counterclockwise for outer contours and clockwise for holes.
- Reworked splitting, hole binding, and simplification.

## [2.0.0] - 2025-02-20
### Added
- Stroke, outline, and buffering APIs.
- Multiple `LineCap` and `LineJoin` styles.

## [1.10.0] - 2025-02-02
### Changed
- snap by radius can now grow without limit.
- enum Precision converted to struct
### Added
- New SimplifyShape API `simplify_shape_with_solver` which allow to set Solver.

## [1.9.4] - 2025-01-10
### Fixed
- hole path builder uses clockwise edge priority, which is more topologically natural.
- holes-builder now uses edge orientation and not only its position.

## [1.9.0] - 2024-11-20
### Changed
- new fragment solver for splitting big data set
- multithreading splitting
### Removed
- f32/f64 deprecated api removed
## [1.8.2] - 2024-11-13
### Fixed
- Small fix hole bind for degenerate contours.
## [1.8.1] - 2024-11-12
### Fixed
- Fixed bug bind holes not correct shape index.
## [1.8.0] - 2024-11-11
### Added
- New Float API. A new template-based Float API that uses an iterator, eliminating data cloning. This API can work directly with user-defined Point structures. The previous F32/F64 API is now deprecated. 
- new Single Boolean Operation `overlay`, which work without creating `OverlayGraph`, and can be 10-20% faster in some cases.
### Changed
- The String Line API is now officially supported
- The clip operation now keep the original path order.
### Fixed
- Hole Solver is reworked and connect holes more carefully

## [1.7.4] - 2024-11-06
### Fixed
- Fixed bug bind holes same hole point and contour x_segment.a.
 
## [1.7.3] - 2024-11-05
### Fixed
- Fixed bug min_area filter not work. (thx Azorlogh)

## [1.7.2] - 2024-10-24
### Fixed
- Fixed bug joining holes to shapes when holes were unsorted.

## [1.7.1] - 2024-10-14
### Changed
- Updated `clip_string_lines` methods to output `Vec<IntPath>` instead of `Vec<IntLine>`.

## [1.7.0] - 2024-10-07
### Added
- New `FillRule` options: `Positive` and `Negative`.
- Experimental Line String API:
  - `StringOverlay`, `StringGraph`, `F32StringOverlay`, `F32OverlayGraph`, `F64StringOverlay`,`F64OverlayGraph`
  - `slice` API for slicing polygons and line strings.
  - `clip` API for clipping line strings against shapes.
