
// Copyright (C) 2023

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

// -- Uses: ---------------------------------------------------------------
use egui_extras::image::RetainedImage;
use std::fs::File;

use std::vec::Vec;

use eframe::egui::{
    Color32, Frame, Vec2, Pos2, pos2, Rect, Sense,
    Stroke, emath, epaint::{self, CubicBezierShape,
                            PathShape, QuadraticBezierShape}, Shape::{self, *}
};

use tinyrand::*;

// -- Constants: ----------------------------------------------------------
pub const WIDTH : usize = 400;
pub const HEIGHT: usize = 300;
pub const SIZE:   usize = WIDTH * HEIGHT;
pub const PALSIZE:usize = 256;

// -- Types: --------------------------------------------------------------
#[allow(unused)]
pub type Color = Color32;
pub type Palette = [Color; PALSIZE];
pub type HeatBuff = [u8; SIZE];

// -- Functions: ----------------------------------------------------------


/// We derive Deserialize/Serialize so we can persist app state on shutdown.
// #[derive(serde::Deserialize, serde::Serialize)]
// #[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct AppModel {
    // Example stuff:
    label: String,

    // this how you opt-out of serialization of a member
    // #[serde(skip)]
    value: f32,

    // The fire palette
    pal: Palette,

    // The fire buffer
    fire_buffer: HeatBuff,

    // The rng
    rng: Wyrand,

    /// Bézier curve degree, it can be 3, 4.
    degree: usize,

    /// The control points. The [`Self::degree`] first of them are used.
    control_points: [Pos2; 4],

    /// Stroke for Bézier curve.
    stroke: Stroke,

    /// Fill for Bézier curve.
    fill: Color32,

    /// Stroke for auxiliary lines.
    aux_stroke: Stroke,

    bounding_box_stroke: Stroke,

    /// First image
    texture1: Option<egui::TextureHandle>,

    /// Second image
    texture2: Option<egui::TextureHandle>,
}

impl Default for AppModel {
    fn default() -> Self {
        let pal = crate::efire::generate_palette();

        // Fire Buffer: Our CPU screen buffer data, but in HEAT values. This is
        //    the one we use for all fire calculations. However, before drawing
        //    it, we will have to convert it to Colors using the palette
        let fire_buffer: HeatBuff = [ 0u8; SIZE ];

        // rng: Our tiny random number generator
        let rng = StdRand::default();


        Self {
            // Example stuff:
            label: "Hello World!".to_owned(),
            value: 2.7,
            pal,
            fire_buffer,
            rng,
            degree: 3,
            control_points: [
                pos2(50.0, 50.0),
                pos2(60.0, 250.0),
                pos2(200.0, 200.0),
                pos2(250.0, 50.0),
            ],
            stroke: Stroke::new(1.0, Color32::from_rgb(25, 200, 100)),
            fill: Color32::from_rgb(50, 100, 150).linear_multiply(0.25),
            aux_stroke: Stroke::new(1.0, Color32::RED.linear_multiply(0.25)),
            bounding_box_stroke: Stroke::new(0.0, Color32::LIGHT_GREEN.linear_multiply(0.25)),
            texture1: None,
            texture2: None,
        }
    }
}

impl AppModel {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.

        // if let Some(storage) = cc.storage {
        //     return eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default();
        // }

        Default::default()
    }
}

impl eframe::App for AppModel {
    /// Called by the frame work to save state before shutdown.
    // fn save(&mut self, storage: &mut dyn eframe::Storage) {
    //     eframe::set_value(storage, eframe::APP_KEY, self);
    // }

    /// Called each time the UI needs repainting, which may be many times per second.
    /// Put your widgets into a `SidePanel`, `TopPanel`, `CentralPanel`, `Window` or `Area`.
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {

        let Self { label, value, pal, fire_buffer, rng, degree,
                   control_points, stroke, fill, aux_stroke,
                   bounding_box_stroke, texture1, texture2, } = self;

        // Examples of how to create different panels and windows.
        // Pick whichever suits you.
        // Tip: a good default choice is to just keep the `CentralPanel`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        #[cfg(not(target_arch = "wasm32"))] // no File->Quit on web pages!
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            // The top panel is often a good place for a menu bar:
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Quit").clicked() {
                        frame.close();
                    }
                });
            });
        });

        egui::SidePanel::left("side_panel").show(ctx, |ui| {
            ui.heading("Side Panel");

            ui.horizontal(|ui| {
                ui.label("Write something: ");
                ui.text_edit_singleline(label);
            });

            ui.add(egui::Slider::new(value, 0.0..=10.0).text("value"));
            if ui.button("Increment").clicked() {
                *value += 1.0;
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label("powered by ");
                    ui.hyperlink_to("egui", "https://github.com/emilk/egui");
                    ui.label(" and ");
                    ui.hyperlink_to(
                        "eframe",
                        "https://github.com/emilk/egui/tree/master/crates/eframe",
                    );
                    ui.label(".");
                });
            });
        });

        fn load_image1(appm: &mut AppModel, ui: &mut egui::Ui) {
            let texture: &egui::TextureHandle = appm.texture1.get_or_insert_with(|| {
                // Load the texture only once.
                ui.ctx().load_texture(
                    "image1",
                    egui::ColorImage::example(),
                    Default::default()
                )
            });

            // Show the image:
            //ui.add(egui::Image::new(texture, texture.size_vec2()));

            // Shorter version:
            ui.image(texture, texture.size_vec2());
        }

        // https://stackoverflow.com/questions/75728074/simplest-way-to-display-an-image-from-a-filepath
        fn load_image2(appm: &mut AppModel, ui: &mut egui::Ui, frame: &mut eframe::Frame) {

            if appm.texture2.is_none() {
                // Load the image:
                let image_data = include_bytes!("assets/icon-256.png");
                use image::GenericImageView;
                let image = image::load_from_memory(image_data).expect("Failed to load image2");
                let image_buffer = image.to_rgba8();
                let size = (image.width() as usize, image.height() as usize);
                let pixels = image_buffer.into_vec();
                assert_eq!(size.0 * size.1 * 4, pixels.len());
                let pixels: Vec<_> = pixels
                    .chunks_exact(4)
                    .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                    .collect();

                // Allocate a texture:
                let texture = frame
                    .tex_allocator()
                    .alloc_srgba_premultiplied(size, &pixels);
                let size = egui::Vec2::new(size.0 as f32, size.1 as f32);
                appm.texture2 = Some(texture);
            }

            ui.image(appm.texture2.get_or_insert(None), size);
        };


        egui::CentralPanel::default().show(ctx, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's

            ui.heading("Fire Effect in Rust+egui");
            ui.hyperlink("https://github.com/emilk/eframe_template");
            ui.add(egui::github_link_file!(
                "https://github.com/emilk/eframe_template/blob/master/",
                "Source code."
            ));
            egui::warn_if_debug_build(ui);

            Frame::canvas(ui.style()).show(ui, |ui| {
                // 1. The first image
                load_image1(self, ui);

                // 2. Load 2nd image from a file
                load_image2(self, ui, frame);

                // 3. Bezier curve
                //self.ui_content(ui);
                let (response, painter) =
                    ui.allocate_painter(Vec2::new(ui.available_width(),
                                                  ui.available_height()),
                                        Sense::hover());

                let to_screen = emath::RectTransform::from_to(
                    Rect::from_min_size(Pos2::ZERO, response.rect.size()),
                    response.rect,
                );

                let control_point_radius = 10.0;

                let control_point_shapes: Vec<Shape> = self
                    .control_points
                    .iter_mut()
                    .enumerate()
                    .take(self.degree)
                    .map(|(i, point)| {
                        let size = Vec2::splat(2.0 * control_point_radius);

                        let point_in_screen = to_screen.transform_pos(*point);
                        let point_rect = Rect::from_center_size(point_in_screen, size);
                        let point_id = response.id.with(i);
                        let point_response = ui.interact(point_rect, point_id, Sense::drag());

                        *point += point_response.drag_delta();
                        *point = to_screen.from().clamp(*point);

                        let point_in_screen = to_screen.transform_pos(*point);
                        let stroke = ui.style().interact(&point_response).fg_stroke;

                        Shape::circle_stroke(point_in_screen, control_point_radius, stroke)
                    })
                    .collect();

                let points_in_screen: Vec<Pos2> = self
                    .control_points
                    .iter()
                    .take(self.degree)
                    .map(|p| to_screen * *p)
                    .collect();

                match self.degree {
                    3 => {
                        let points = points_in_screen.clone().try_into().unwrap();
                        let shape =
                            QuadraticBezierShape::from_points_stroke(points, true, self.fill, self.stroke);
                        painter.add(epaint::RectShape::stroke(
                            shape.visual_bounding_rect(),
                            0.0,
                            self.bounding_box_stroke,
                        ));
                        painter.add(shape);
                    }
                    4 => {
                        let points = points_in_screen.clone().try_into().unwrap();
                        let shape =
                            CubicBezierShape::from_points_stroke(points, true, self.fill, self.stroke);
                        painter.add(epaint::RectShape::stroke(
                            shape.visual_bounding_rect(),
                            0.0,
                            self.bounding_box_stroke,
                        ));
                        painter.add(shape);
                    }
                    _ => {
                        unreachable!();
                    }
                };

                painter.add(PathShape::line(points_in_screen, self.aux_stroke));
                painter.extend(control_point_shapes);
            });
        });

        if false {
            egui::Window::new("Window").show(ctx, |ui| {
                ui.label("Windows can be moved by dragging them.");
                ui.label("They are automatically sized based on contents.");
                ui.label("You can turn on resizing and scrolling if you like.");
                ui.label("You would normally choose either panels OR windows.");
            });
        }
    }
}
