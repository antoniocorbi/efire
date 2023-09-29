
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
use egui_extras::RetainedImage;
use std::fs::File;

use std::vec::Vec;

use eframe::egui::{
    Color32, Frame, Vec2, Pos2, pos2, Rect, Sense,
    Stroke, emath, epaint::{self, CubicBezierShape,
                            PathShape, QuadraticBezierShape}, Shape::{self, *}
};

use crate::efire::draw_next_frame;
use tinyrand::*;

// -- Constants: ----------------------------------------------------------
pub const WIDTH : usize = 400;
pub const HEIGHT: usize = 300;
pub const SIZE:   usize = WIDTH * HEIGHT;
pub const PALSIZE:usize = 256;

// -- Types: --------------------------------------------------------------
#[allow(unused)]
pub type Color    = Color32;
pub type Palette  = [Color; PALSIZE];
pub type ScrBuff  = [Color; SIZE];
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
    pub nrandpx: u8,

    // The fire palette
    pub pal: Palette,

    // The fire buffer
    pub fire_buffer: HeatBuff,

    // The screen buffer
    pub screen: ScrBuff,

    // The rng
    pub rng: Wyrand,

    // Second image as gpu texture
    pub texture2: Option<egui::TextureHandle>,

    // Parámetros del filtro de convolucion
    pub left: u16,
    pub own: u16,
    pub right: u16,
    pub dleft: u16,
    pub down: u16,
    pub dright: u16,
}

impl Default for AppModel {
    fn default() -> Self {
        let pal = crate::efire::generate_palette();

        // Fire Buffer: Our CPU screen buffer data, but in HEAT values. This is
        //    the one we use for all fire calculations. However, before drawing
        //    it, we will have to convert it to Colors using the palette
        let fire_buffer: HeatBuff = [ 0u8; SIZE ];

        // Our screen buffer
        let screen: ScrBuff = [Color32::from_rgb(0, 0, 0); SIZE];

        // rng: Our tiny random number generator
        let rng = StdRand::default();


        Self {
            // Example stuff:
            label: "Fire effect in Rust + egui!".to_owned(),
            nrandpx: 0,
            pal,
            fire_buffer,
            screen,
            rng,
            texture2: None,
            left: 10,
            own: 20,
            right: 10,
            dleft: 160,
            down: 320,
            dright: 160,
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

    fn param_count(&self) -> u16 {
        self.left + self.own + self.right + self.dleft + self.down + self.dright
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

        let Self { label, nrandpx, pal, fire_buffer, screen, rng,
                   texture2, left, own, right, dleft, down, dright} = self;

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
            ui.heading("Simulation Parameters");

            ui.horizontal(|ui| {
                ui.label(&*label);
                //ui.text_edit_singleline(label);
            });

            ui.add(egui::Slider::new(nrandpx, 0..=255).text("Random Pixels"));
            if ui.button("Increment").clicked() {
                *nrandpx += 1;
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

        fn show_fractal_image(appm: &mut AppModel, ui: &mut egui::Ui) {
            use image::Pixel;

            let texture: &egui::TextureHandle;

            if appm.texture2.is_none() {
                //println!("NONE!");
                let img = compute_fractal_image();

                let size = [img.width() as usize, img.height() as usize];
                let mut pixels = Vec::with_capacity(size[0] * size[1]);
                for y in 0..size[1] {
                    for x in 0..size[0] {
                        let pixel = img.get_pixel(x as u32, y as u32);
                        let pixel = pixel.to_rgba().0;
                        pixels.push(
                            egui::Color32::from_rgba_premultiplied(
                                pixel[0], pixel[1], pixel[2], pixel[3],
                            )
                        );
                    }
                }

                let ci = egui::ColorImage { size, pixels };

                texture = appm.texture2.get_or_insert_with(|| {
                    // Load the texture only once.
                    ui.ctx().load_texture("fractal", ci, Default::default())
                });

            } else {
                texture = appm.texture2.as_ref().unwrap();
            }

            // Show the image:
            //ui.add(egui::Image::new(texture, texture.size_vec2()));

            // Shorter version:
            ui.image(texture, texture.size_vec2());
        }

        /*
         *  Example of fractal image using julia fractals.
         */
        fn compute_fractal_image () -> image::RgbaImage {
            let imgx = WIDTH as u32;
            let imgy = HEIGHT as u32;

            let scalex = 3.0 / imgx as f32;
            let scaley = 3.0 / imgy as f32;

            // Create a new ImgBuf with width: imgx and height: imgy
            let mut imgbuf = image::RgbaImage::new(imgx, imgy);

            // Iterate over the coordinates and pixels of the image
            // in order to set the background
            for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
                let r = (0.3 * x as f32) as u8;
                let b = (0.3 * y as f32) as u8;
                *pixel = image::Rgba([r, 0, b, 255]);
            }

            // A redundant loop to demonstrate reading image data
            for x in 0..imgx {
                for y in 0..imgy {
                    let cx = y as f32 * scalex - 1.5;
                    let cy = x as f32 * scaley - 1.5;

                    let c = num_complex::Complex::new(-0.4, 0.6);
                    let mut z = num_complex::Complex::new(cx, cy);

                    let mut i = 0;
                    while i < 255 && z.norm() <= 2.0 {
                        z = z * z + c;
                        i += 1;
                    }

                    let pixel = imgbuf.get_pixel_mut(x, y);
                    let image::Rgba(data) = *pixel;
                    *pixel = image::Rgba([data[0], i as u8, data[2], 255]);
                }
            }

            // Save the image as “fractal.png”, the format is deduced from the path
            // imgbuf.save("fractal.png").unwrap();

            // let width  = imgbuf.width() as u32;
            // let height = imgbuf.height() as u32;
            // let res = image::RgbaImage::from_raw(width, height, imgbuf.to_vec()).or(None);

            imgbuf
        }

        // For updating the texture:
        // https://github.com/emilk/egui/discussions/2994 +
        // https://docs.rs/egui/0.22.0/egui/struct.TextureHandle.html#method.set
        fn show_fire_image(appm: &mut AppModel, ui: &mut egui::Ui, nrandpx: u8) {
            let screen = &mut appm.screen;
            let fbuff  = &mut appm.fire_buffer;
            let pal    = &appm.pal;
            let rng    = &mut appm.rng;

            draw_next_frame(screen, fbuff, pal, rng, nrandpx);

            // dbg!(screen);
            // dbg!(appm.screen);

            // let i = (y*WIDTH + x) as usize;   // i = index from (x,y) coords


            let pixels = screen.to_vec();
            let size = [WIDTH, HEIGHT];
            let ci = egui::ColorImage { size, pixels };

            // let texture = appm.texture2.get_or_insert_with(|| {
            //     // Load the texture only once.
            //     ui.ctx().load_texture("fire", ci, Default::default())
            // });

            if appm.texture2.is_none() {
                appm.texture2 = Some(ui.ctx().load_texture("fire", ci, Default::default()));
            } else {
                appm.texture2.as_mut().unwrap().set(ci, Default::default());
            }
            let tsize = appm.texture2.as_ref().unwrap().size_vec2();
            ui.image(appm.texture2.as_ref().unwrap(), tsize);
        }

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
                show_fire_image(self, ui, self.nrandpx);
            });
        });

        egui::Window::new("Aclaraciones").show(ctx, |ui| {
            ui.label("Los pixeles aleatorios se generan en una region cetrada vertical y horizontalmente.");
            ui.label("se pueden generar hasta 255 de ellos. Tanto sus coordenadas (X,Y) como color son aleatorios.");
            ui.label("El color es elegido de entre los proporcionados por la paleta.");
        });

        // Continuous update
        ctx.request_repaint();
    }
}
