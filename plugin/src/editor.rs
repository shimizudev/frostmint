use nih_plug::prelude::*;
use nih_plug_egui::egui::{self, Color32, CornerRadius, FontId, Pos2, Stroke};
use nih_plug_egui::{create_egui_editor, EguiState};
use std::sync::Arc;

use crate::params::FrostmintParams;

const WINDOW_WIDTH: u32 = 600;
const WINDOW_HEIGHT: u32 = 400;

const MINT_BG: Color32 = Color32::from_rgb(230, 255, 250);
const MINT_PRIMARY: Color32 = Color32::from_rgb(152, 251, 230);
const MINT_DARK: Color32 = Color32::from_rgb(64, 224, 208);
const MINT_ACCENT: Color32 = Color32::from_rgb(32, 178, 170);
const TEXT_COLOR: Color32 = Color32::from_rgb(20, 60, 55);

pub(crate) fn create(params: Arc<FrostmintParams>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        EguiState::from_size(WINDOW_WIDTH, WINDOW_HEIGHT),
        (),
        |_, _| {},
        move |egui_ctx, setter, _state| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(egui_ctx, |ui| {
                    let mut style = (*egui_ctx.style()).clone();
                    style.visuals.window_fill = MINT_BG;
                    style.visuals.panel_fill = MINT_BG;
                    egui_ctx.set_style(style);

                    let rect = ui.max_rect();
                    let painter = ui.painter();
                    
                    painter.rect_filled(
                        rect,
                        CornerRadius::ZERO,
                        Color32::from_rgba_premultiplied(240, 255, 252, 240),
                    );
                    
                    for i in 0..20 {
                        let y = rect.min.y + (i as f32 * 20.0);
                        painter.line_segment(
                            [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                            Stroke::new(0.5, Color32::from_rgba_premultiplied(152, 251, 230, 20)),
                        );
                    }

                    ui.vertical_centered(|ui| {
                        ui.add_space(20.0);

                        ui.label(
                            egui::RichText::new("FROSTMINT")
                                .font(FontId::proportional(48.0))
                                .color(MINT_ACCENT)
                                .strong(),
                        );
                        
                        ui.label(
                            egui::RichText::new("Algorithmic Reverb")
                                .font(FontId::proportional(14.0))
                                .color(MINT_DARK),
                        );

                        ui.add_space(30.0);

                        egui::Frame::none()
                            .fill(Color32::from_rgba_premultiplied(255, 255, 255, 180))
                            .corner_radius(CornerRadius::same(15.0_f32 as u8))
                            .stroke(Stroke::new(2.0, MINT_PRIMARY))
                            .inner_margin(30.0)
                            .show(ui, |ui| {
                                ui.set_max_width(500.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("MIX")
                                            .font(FontId::proportional(16.0))
                                            .color(TEXT_COLOR)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    draw_param_slider(ui, setter, &params.mix, MINT_DARK);
                                });

                                ui.add_space(15.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("SIZE")
                                            .font(FontId::proportional(16.0))
                                            .color(TEXT_COLOR)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    draw_param_slider(ui, setter, &params.size, MINT_DARK);
                                });

                                ui.add_space(15.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("DAMPING")
                                            .font(FontId::proportional(16.0))
                                            .color(TEXT_COLOR)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    draw_param_slider(ui, setter, &params.damping, MINT_DARK);
                                });

                                ui.add_space(15.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("WIDTH")
                                            .font(FontId::proportional(16.0))
                                            .color(TEXT_COLOR)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    draw_param_slider(ui, setter, &params.width, MINT_DARK);
                                });

                                ui.add_space(15.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("TAIL")
                                            .font(FontId::proportional(16.0))
                                            .color(TEXT_COLOR)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    draw_param_slider(ui, setter, &params.tail, MINT_DARK);
                                });
                            });

                        ui.add_space(20.0);

                        ui.horizontal(|ui| {
                            ui.add_space(ui.available_width() / 2.0 - 100.0);
                            
                            if ui
                                .add(
                                    egui::Label::new(
                                        egui::RichText::new("🌐 shimizudev.com")
                                            .color(MINT_ACCENT)
                                            .underline(),
                                    )
                                    .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                let _ = open::that("https://github.com/shimizudev");
                            }

                            ui.add_space(20.0);

                            if ui
                                .add(
                                    egui::Label::new(
                                        egui::RichText::new("💻 GitHub")
                                            .color(MINT_ACCENT)
                                            .underline(),
                                    )
                                    .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                let _ = open::that("https://github.com/shimizudev/frostmint");
                            }
                        });
                    });
                });
        },
    )
}

fn draw_param_slider(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    param: &impl Param,
    color: Color32,
) {
    ui.style_mut().visuals.widgets.inactive.bg_fill = Color32::from_rgb(220, 245, 240);
    ui.style_mut().visuals.widgets.hovered.bg_fill = MINT_PRIMARY;
    ui.style_mut().visuals.widgets.active.bg_fill = color;
    ui.style_mut().visuals.selection.bg_fill = color;

    let mut value = param.modulated_normalized_value();
    let slider = egui::Slider::new(&mut value, 0.0..=1.0)
        .show_value(false);

    if ui.add(slider).changed() {
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, value);
        setter.end_set_parameter(param);
    }

    ui.label(
        egui::RichText::new(param.to_string())
            .color(TEXT_COLOR)
            .font(FontId::proportional(14.0)),
    );
}