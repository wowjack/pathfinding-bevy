use std::time::Duration;

use bevy::prelude::*;
use bevy_egui::{
    egui::{
        self,
        FontFamily::Proportional,
        FontId,
        TextStyle::{Body, Button, Heading, Monospace, Small},
    },
    EguiContexts,
};

use crate::{
    grid::{GridEvent, DEFAULT_GRID_SIZE, MAX_GRID_SIZE, MIN_GRID_SIZE},
    solve_buffer::UpdateTimer,
};

/// Current slider values.
pub struct GuiState {
    grid_size: usize,
    solve_speed_divisor: f32,
}
impl Default for GuiState {
    fn default() -> Self {
        Self {
            grid_size: DEFAULT_GRID_SIZE,
            solve_speed_divisor: 1.,
        }
    }
}

pub fn gui(
    mut contexts: EguiContexts,
    mut grid_events: MessageWriter<GridEvent>,
    mut state: Local<GuiState>,
    mut update_timer: ResMut<UpdateTimer>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.global_style_mut(|style| {
        style.text_styles = [
            (Heading, FontId::new(70.0, Proportional)),
            (Body, FontId::new(20.0, Proportional)),
            (Monospace, FontId::new(14.0, Proportional)),
            (Button, FontId::new(30.0, Proportional)),
            (Small, FontId::new(10.0, Proportional)),
        ]
        .into();
        style.drag_value_text_style = Monospace;
        style.spacing.slider_width = 250.;
        style.spacing.slider_rail_height = 12.;
        style.visuals.handle_shape = egui::style::HandleShape::Circle;
    });

    let mut root = egui::Ui::new(ctx.clone(), "root".into(), egui::UiBuilder::new());
    egui::Panel::right("GUI panel")
        .exact_size(410.)
        .show(&mut root, |ui| {
            ui.heading("Pathfinding");
            ui.small("Jack Kingham");

            ui.add_space(25.);

            ui.vertical_centered(|ui| {
                //Solve, Clear, Reset buttons
                ui.horizontal(|ui| {
                    ui.add_space(35.);
                    if button(ui, "Solve") {
                        grid_events.write(GridEvent::Solve);
                    }
                    ui.add_space(25.);
                    if button(ui, "Clear") {
                        grid_events.write(GridEvent::Clear);
                    }
                    ui.add_space(25.);
                    if button(ui, "Reset") {
                        grid_events.write(GridEvent::Reset);
                    }
                });
                ui.add_space(25.);

                //Grid size slider
                ui.horizontal(|ui| {
                    ui.label("Grid Size: ");
                    let range_slider = ui.add(
                        egui::Slider::new(&mut state.grid_size, MIN_GRID_SIZE..=MAX_GRID_SIZE)
                            .step_by(1.),
                    );
                    if range_slider.drag_started() || range_slider.changed() {
                        grid_events.write(GridEvent::Resize(state.grid_size));
                    }
                });
                ui.add_space(25.);

                //Solve speed slider
                ui.horizontal(|ui| {
                    ui.label("Solve\nSpeed: ");
                    ui.add_space(18.);
                    let range_slider = ui.add(
                        egui::Slider::new(&mut state.solve_speed_divisor, 0.01..=1.0).step_by(0.01),
                    );
                    if range_slider.drag_started() || range_slider.changed() {
                        update_timer.0.set_duration(Duration::from_millis(
                            (1. / state.solve_speed_divisor) as u64,
                        ));
                    }
                });
                ui.add_space(25.);
            });
        });

    Ok(())
}

/// Adds a button and returns whether it was clicked.
fn button(ui: &mut egui::Ui, text: &str) -> bool {
    //egui draws button text in the Body style unless told otherwise
    ui.button(egui::RichText::new(text).text_style(Button))
        .clicked()
}
