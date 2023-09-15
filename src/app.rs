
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
use std::vec::Vec;
use eframe::egui::{ Color32, Frame, Vec2, Pos2, pos2, Rect, Sense, Stroke,
                    emath, epaint::{self, CubicBezierShape, PathShape,
                                    QuadraticBezierShape}, Shape::{self, *} };
use tinyrand::*;

// -- Constants: ----------------------------------------------------------
const WIDTH : usize = 400;
const HEIGHT: usize = 300;
const SIZE:   usize = WIDTH * HEIGHT;
const PALSIZE:usize = 256;

// -- Types: --------------------------------------------------------------
#[allow(unused)]
type Color = Color32;
type Palette = [Color; PALSIZE];
type HeatBuff = [u8; SIZE];

// -- Functions: ----------------------------------------------------------

// -- Code from rust-vs-c: V ----------------------------------------------
fn generate_palette() -> Palette {
    let mut pal: Palette = [ Color::default(); PALSIZE ];

    // Black to Red
    for i in 0..=84 {
        pal[i][0] = (i * (0xFF / 85)) as u8;
    }

    // Red to Yellow
    for i in 85..=169 {
        pal[i][0] = 255;
        pal[i][1] = ((i-85) * (0xFF / 85)) as u8;
    }

    // Yellow to White
    for i in 170..=255 {
        pal[i][0] = 255;
        pal[i][1] = 255;
        pal[i][2] = ((i-170) * (0xFF / 85)) as u8;
    }

    // Return the palette
    pal
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Fill the bottom of the fire_buffer with the ashes. The ashes are no
/// more than random heat values in the bottom of the screen.
///
fn fill_bottom_with_random_ashes(fire_buf: &mut [u8], rng: &mut Wyrand) {
    let end   = fire_buf.len(); // Last pixel at the end of the buffer
    let start = end - WIDTH;    // 1 row earlier, first pixel
    for x in start..end {
        fire_buf[x] = rng.next_range(0..PALSIZE) as u8;
    }
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Apply the convolution filter (the fire effect) to the whole fire buffer
/// to calculate the next frame of the fire effect. The convolution effect
/// is a weighted matrix. For each pixel we sum up weighted heat values from
/// influencing surrounding pixels, then we average all of them. The fire
/// dissipates because the average is calculated using integer arithmetics,
/// which makes the calculation lose decimal digits, losing heat.
///
fn calculate_next_fire_frame(fire_buf: &mut[u8]) {
    // Create a copy of the fire buffer before modifying it
    let mut old_fire_buf = [0u8; SIZE];
    old_fire_buf.clone_from_slice(fire_buf);

    // For all pixels in the fire_buffer, top to bottom
    for y in 0..(HEIGHT-1) {
        for x in 1..(WIDTH-1) {
            let i = (y*WIDTH + x) as usize;   // i = index from (x,y) coords

            // This Pixel = weighted average of surrounding pixels
            fire_buf[i] = ((
                    10 * old_fire_buf[i - 1] as u64
                +   20 * old_fire_buf[i + 0] as u64
                +   10 * old_fire_buf[i + 1] as u64
                +  160 * old_fire_buf[i - 1 + WIDTH] as u64
                +  320 * old_fire_buf[i + 0 + WIDTH] as u64
                +  160 * old_fire_buf[i + 1 + WIDTH] as u64
            ) / 680) as u8;
        }
    }
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Draw the palette to the screen buffer (CPU) as a 4-pixel-wide
/// vertical line
///
fn draw_the_palette(screen: &mut [Color], pal: &[Color]) {
    const X:usize = 50;

    for y in 0..pal.len() {
        let init = y*WIDTH + X;    // Coordinates (x,y)
        let pixels = &mut screen[ init..(init+4) ];
        pixels[0] = pal[y];
        pixels[1] = pal[y];
        pixels[2] = pal[y];
        pixels[3] = pal[y];
    }
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Performs all the operations required to draw the next frame in the CPU
/// image, using the previous frame as input
///
fn draw_next_frame(screen: &mut [Color], fire_buf: &mut[u8], pal: &[Color], rng: &mut Wyrand) {
    // Just for visual debugging purposes
    draw_the_palette(screen, pal);

    // Actual steps to calculate next frame
    fill_bottom_with_random_ashes(fire_buf, rng);
    calculate_next_fire_frame(fire_buf);
    //convert_fire_buffer_to_screen(fire_buf, pal, screen);
}

// -- Code from rust-vs-c: ^ ----------------------------------------------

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
}

impl Default for AppModel {
    fn default() -> Self {
        let pal = generate_palette();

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
        let Self { label, value, pal, fire_buffer, rng, degree, control_points,
                   stroke, fill, aux_stroke, bounding_box_stroke } = self;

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
