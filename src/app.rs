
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

use crate::efire::my_draw_next_frame;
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
    pub left: u64,
    pub own: u64,
    pub right: u64,
    pub dleft: u64,
    pub down: u64,
    pub dright: u64,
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

    pub fn param_count(&self) -> u64 {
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

        let title = &*(label.clone());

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

            ui.label("Fire effect in Rust + egui!");

            // Random pixels
            ui.add(egui::Slider::new(nrandpx, 0..=255).text("Random Pixels"));
            // if ui.button("Increment").clicked() {
            //     *nrandpx += 1;
            // }

            // Convolution parameters
            ui.add(egui::Slider::new(left,   0..=500).text("Left Pixel"));
            ui.add(egui::Slider::new(own,    0..=500).text("Own Pixel"));
            ui.add(egui::Slider::new(right,  0..=500).text("Right Pixel"));
            ui.add(egui::Slider::new(dleft,  0..=500).text("Down Left Pixel"));
            ui.add(egui::Slider::new(down,   0..=500).text("Down Pixel"));
            ui.add(egui::Slider::new(dright, 0..=500).text("Down Right Pixel"));

            let totalp: String = format!("Param. Count: {}", *left +
                                         *own + *right + *dleft + *down + *dright);
            ui.label(totalp);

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

        // For updating the texture:
        // https://github.com/emilk/egui/discussions/2994 +
        // https://docs.rs/egui/0.22.0/egui/struct.TextureHandle.html#method.set
        fn show_fire_image(appm: &mut AppModel, ui: &mut egui::Ui, nrandpx: u8) {
            my_draw_next_frame(appm);

            // dbg!(screen);
            // dbg!(appm.screen);

            // let i = (y*WIDTH + x) as usize;   // i = index from (x,y) coords


            let pixels = appm.screen.to_vec();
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

            ui.heading(title);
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
            ui.label("El resto de parámetros son los pertenecientes al filtro de convolución.\n");
            ui.label("(c) GPL v2, 2023, Antonio-M. Corbi Bellot. DLSI-UA.\n");
        });

        // Continuous update
        ctx.request_repaint();
    }
}
