use crate::app::design::Design;
use crate::app::main::{AppMessage, EditorApp};
use crate::data::hierarchy::HierarchyResource;
use crate::draw::shape::ShapeWidget;
use crate::geom::camera::Camera;
use crate::sheet::{state::SheetState, widget::SheetWidget};
use eframe::egui;
use i_overlay::core::{
    fill_rule::FillRule,
    hierarchy::{ChildLink, FlatShapeHierarchy},
    overlay::ContourDirection,
};
use i_overlay::i_float::int::{point::IntPoint, rect::IntRect};
use i_overlay::i_shape::int::{path::IntPath, shape::IntShapes};
use std::ops::Range;

pub(super) struct HierarchyState {
    pub(super) test: usize,
    shapes: IntShapes<i32>,
    shape_ranges: Vec<Range<usize>>,
    links: Vec<ChildLink>,
    selected_link: Option<usize>,
    camera: Camera,
    sheet: SheetState,
}

#[derive(Debug, Clone)]
pub(crate) enum HierarchyMessage {
    TestSelected(usize),
}

impl EditorApp {
    pub(super) fn hierarchy_update(&mut self, message: HierarchyMessage) {
        match message {
            HierarchyMessage::TestSelected(index) => {
                self.state
                    .hierarchy
                    .set_test(index, &mut self.app_resource.hierarchy);
            }
        }
    }

    pub(super) fn hierarchy_move_test(&mut self, offset: isize) {
        if let Some(index) = self.state.hierarchy.test.checked_add_signed(offset) {
            self.hierarchy_update(HierarchyMessage::TestSelected(index));
        }
    }

    pub(super) fn hierarchy_content(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("hierarchy_tests")
            .exact_size(150.0)
            .resizable(false)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for index in 0..self.app_resource.hierarchy.count {
                        let number = self.app_resource.hierarchy.test_number(index);
                        let response = ui.selectable_label(
                            self.state.hierarchy.test == index,
                            format!("test_{number}"),
                        );
                        if response.clicked() {
                            response.surrender_focus();
                            self.update(AppMessage::Hierarchy(HierarchyMessage::TestSelected(
                                index,
                            )));
                        }
                    }
                });
            });
        let state = &mut self.state.hierarchy;
        egui::Panel::left("hierarchy_links")
            .exact_size(215.0)
            .resizable(false)
            .show_inside(ui, |ui| {
                ui.heading("ChildLink");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (index, link) in state.links.iter().enumerate() {
                        let label = format!(
                            "Shape {} · Contour {} → Shape {}",
                            link.parent_shape_index,
                            link.parent_contour_index,
                            link.child_shape_index
                        );
                        let response =
                            ui.selectable_label(state.selected_link == Some(index), label);
                        if response.clicked() {
                            response.surrender_focus();
                            state.selected_link = Some(index);
                        }
                    }
                });
            });
        egui::CentralPanel::default().show_inside(ui, |ui| state.workspace(ui));
    }
}

impl HierarchyState {
    pub(super) fn new(resource: &mut HierarchyResource) -> Self {
        let mut state = Self {
            test: usize::MAX,
            shapes: Vec::new(),
            shape_ranges: Vec::new(),
            links: Vec::new(),
            selected_link: None,
            camera: Camera::empty(),
            sheet: SheetState::default(),
        };
        state.set_test(0, resource);
        state
    }

    fn set_test(&mut self, test: usize, resource: &mut HierarchyResource) {
        if test == self.test {
            return;
        }
        let Some(fixture) = resource.load(test) else {
            return;
        };

        let shapes: IntShapes<i32> = fixture
            .into_iter()
            .map(|shape| {
                shape
                    .into_iter()
                    .map(|contour| contour.into_iter().map(IntPoint::from).collect())
                    .collect()
            })
            .collect();
        let hierarchy =
            FlatShapeHierarchy::from_partition(shapes, ContourDirection::CounterClockwise, true);

        self.test = test;
        self.shapes = hierarchy.shapes.to_shapes();
        self.shape_ranges = hierarchy.shapes.shape_ranges;
        self.links = hierarchy.links;
        self.selected_link = None;
        self.camera = Camera::empty();
        self.sheet = SheetState::default();
    }

    fn parent_contour(&self, link: ChildLink) -> &IntPath<i32> {
        let first_contour = self.shape_ranges[link.parent_shape_index].start;
        &self.shapes[link.parent_shape_index][link.parent_contour_index - first_contour]
    }

    fn workspace(&mut self, ui: &mut egui::Ui) {
        let size = ui.available_size().max(egui::Vec2::splat(1.0));
        if self.camera.is_empty() {
            if let Some(bounds) = IntRect::with_iter(self.shapes.iter().flatten().flatten()) {
                self.camera = Camera::new(bounds, size);
            }
        }
        self.camera.size = size;

        let (painter, _) = SheetWidget::show(
            ui,
            &mut self.camera,
            &[],
            &mut self.sheet,
            &mut Default::default(),
        );
        let selected = self.selected_link.map(|index| self.links[index]);
        for (index, shape) in self.shapes.iter().enumerate() {
            let (color, fill, width) = match selected {
                Some(link) if index == link.parent_shape_index => (Design::clip_color(), 0.24, 2.5),
                Some(link) if index == link.child_shape_index => {
                    (Design::solution_color(), 0.32, 2.5)
                }
                _ => (Design::negative_color().gamma_multiply(0.52), 0.16, 1.5),
            };
            ShapeWidget::with_paths(
                shape,
                self.camera,
                Some(FillRule::NonZero),
                Some(color.gamma_multiply(fill)),
                Some(color),
                width,
            )
            .paint(&painter);
        }

        if let Some(link) = selected {
            ShapeWidget::with_contour(
                self.parent_contour(link),
                self.camera,
                Design::accent_color(),
                3.5,
            )
            .paint(&painter);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::app::main::{tests::editor, MainAction, MainMessage};

    fn frame(
        app: &mut EditorApp,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                events,
                ..Default::default()
            },
            |ui| app.view(ui),
        )
    }

    #[test]
    fn coincident_contours_keep_all_four_cutouts() {
        let mut app = editor();
        app.hierarchy_update(HierarchyMessage::TestSelected(3));

        let state = &app.state.hierarchy;
        assert_eq!(state.test, 3);
        assert_eq!(
            state.shapes.iter().map(Vec::len).collect::<Vec<_>>(),
            [5, 1, 1, 1, 1],
        );
        let expected: Vec<_> = (1..=4)
            .map(|index| ChildLink {
                parent_shape_index: 0,
                parent_contour_index: index,
                child_shape_index: index,
            })
            .collect();
        assert_eq!(state.links, expected);
    }

    #[test]
    fn child_link_highlights_parent_shape_hole_and_island() {
        let mut app = editor();
        app.update(AppMessage::Main(MainMessage::ActionSelected(
            MainAction::Hierarchy,
        )));
        let state = &app.state.hierarchy;
        assert_eq!(state.shapes.len(), 4);
        assert_eq!(state.links.len(), 1);
        let link = state.links[0];
        let bounds = |path: &IntPath<i32>| IntRect::with_iter(path.iter()).unwrap();
        assert_eq!(
            bounds(&state.shapes[link.parent_shape_index][0]),
            IntRect::new(0, 11, 0, 9)
        );
        assert_eq!(
            bounds(state.parent_contour(link)),
            IntRect::new(6, 10, 1, 5)
        );
        assert_eq!(
            bounds(&state.shapes[link.child_shape_index][0]),
            IntRect::new(7, 9, 2, 4)
        );

        let ctx = egui::Context::default();
        let initial = frame(&mut app, &ctx, vec![]);
        let pos = initial
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text().starts_with("Shape ") => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap();
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), click(true)],
        );
        let selected = frame(&mut app, &ctx, vec![click(false)]);
        assert_eq!(app.state.hierarchy.selected_link, Some(0));

        for color in [
            Design::clip_color(),
            Design::accent_color(),
            Design::solution_color(),
        ] {
            assert!(selected.shapes.iter().any(|clipped| {
                matches!(&clipped.shape, egui::Shape::Mesh(mesh)
                    if mesh.vertices.iter().any(|vertex| vertex.color == color))
            }));
        }

        app.update(AppMessage::NextTest);
        let state = &app.state.hierarchy;
        assert_eq!(state.test, 1);
        assert_eq!(state.selected_link, None);
        assert_eq!(
            bounds(state.parent_contour(state.links[0])),
            IntRect::new(1, 5, 1, 5)
        );

        app.update(AppMessage::NextTest);
        assert_eq!(app.state.hierarchy.test, 2);
        assert_eq!(app.state.hierarchy.links.len(), 2);
        app.update(AppMessage::PrevTest);
        assert_eq!(app.state.hierarchy.test, 1);
    }
}
