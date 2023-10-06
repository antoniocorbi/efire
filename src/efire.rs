// Copyright (C) 2023, Antonio-M. Corbi Bellot & others.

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

use crate::app::{HEIGHT, WIDTH, PALSIZE, SIZE, Palette, Color, };

//use tinyrand::*;
use rand::Rng;
use rand::rngs::SmallRng;

mod extras {
    use super::*;

    pub fn gen_random_pixel(rng: &mut SmallRng) -> (usize, usize, usize){
        // Try initially with all the palette.
        //let pal_id = rng.next_range(0..PALSIZE);
        // let x = rng.next_range(10..WIDTH-10);
        // let y = rng.next_range(200..HEIGHT-20);

        let pal_id = rng.gen_range(0..PALSIZE);
        let x = rng.gen_range(10..WIDTH-10);
        let y = rng.gen_range(200..HEIGHT-20);

        (x, y, pal_id)
    }
}

// -- Code from rust-vs-c: V ----------------------------------------------
pub fn generate_palette() -> Palette {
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
fn fill_bottom_with_random_ashes(fire_buf: &mut [u8], rng: &mut SmallRng) {
    let end   = fire_buf.len(); // Last pixel at the end of the buffer
    let start = end - WIDTH;    // 1 row earlier, first pixel
    for x in start..end {
        fire_buf[x] = rng.gen_range(0..PALSIZE) as u8;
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
#[allow(dead_code)]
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

pub fn my_calculate_next_fire_frame(appm: &mut crate::app::AppModel) {
    // Create a copy of the fire buffer before modifying it
    let mut old_fire_buf = [0u8; SIZE];
    old_fire_buf.clone_from_slice(&appm.fire_buffer);

    // For all pixels in the fire_buffer, top to bottom
    for y in 0..(HEIGHT-1) {
        for x in 1..(WIDTH-1) {
            let i = (y*WIDTH + x) as usize;   // i = index from (x,y) coords

            // This Pixel = weighted average of surrounding pixels
            appm.fire_buffer[i] = ((
                   appm.left * old_fire_buf[i - 1] as u64
                +  appm.own * old_fire_buf[i + 0] as u64
                +  appm.right * old_fire_buf[i + 1] as u64
                +  appm.dleft * old_fire_buf[i - 1 + WIDTH] as u64
                +  appm.down * old_fire_buf[i + 0 + WIDTH] as u64
                +  appm.dright * old_fire_buf[i + 1 + WIDTH] as u64
            ) / appm.param_count()) as u8;
        }
    }
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Draw the palette to the screen buffer (CPU) as a 4-pixel-wide
/// vertical line
///
// fn draw_the_palette(screen: &mut [Color], pal: &[Color]) {
//     const X:usize = 50;

//     for y in 0..pal.len() {
//         let init = y*WIDTH + X;    // Coordinates (x,y)
//         let pixels = &mut screen[ init..(init+4) ];
//         pixels[0] = pal[y];
//         pixels[1] = pal[y];
//         pixels[2] = pal[y];
//         pixels[3] = pal[y];
//     }
// }

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Convert the fire_buffer (heat values) to Screen Buffer (Colors in our
/// CPU Image). We use the palette for this conversion. Each HEAT value
/// corresponds to a color, which is defined in the palette.
///
fn convert_fire_buffer_to_screen(fire_buf: &[u8], pal: &[Color], screen: &mut [Color]) {
    for i in 0..fire_buf.len() {
        let heat = fire_buf[i] as usize; // Get next heat value
        screen[i] = pal[ heat ]; // Convert it to Color value
    }
}

/// Compute random pixels
fn compute_random_pixels (fire_buf: &mut [u8],  rng: &mut SmallRng, nrandpx: u8) {
    for _ in 0..nrandpx {
        let (x, y, pal_id) = extras::gen_random_pixel(rng);
        let i = (y*WIDTH + x) as usize;   // i = index from (x,y) coords
        fire_buf[i] = pal_id as u8;
    }
}

///////////////////////////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////////////////////////
/// Performs all the operations required to draw the next frame in the CPU
/// image, using the previous frame as input
///
#[allow(dead_code)]
pub fn draw_next_frame(screen: &mut [Color], fire_buf: &mut[u8], pal: &[Color], rng: &mut SmallRng, nrandpx: u8) {
    // static mut FRN : u64 = 1;
    // Just for visual debugging purposes
    // draw_the_palette(screen, pal);

    // Actual steps to calculate next frame
    fill_bottom_with_random_ashes(fire_buf, rng);
    calculate_next_fire_frame(fire_buf);

    // introduce random points.
    compute_random_pixels(fire_buf, rng, nrandpx);

    convert_fire_buffer_to_screen(fire_buf, pal, screen);

    // println!("FRAME: {}", unsafe {FRN});
    // unsafe {FRN += 1};
}

pub fn my_draw_next_frame(appm: &mut crate::app::AppModel) {
    // Actual steps to calculate next frame
    fill_bottom_with_random_ashes(&mut appm.fire_buffer, &mut appm.rng);
    my_calculate_next_fire_frame(appm);

    // introduce random points.
    compute_random_pixels(&mut appm.fire_buffer, &mut appm.rng, appm.nrandpx);

    convert_fire_buffer_to_screen(&mut appm.fire_buffer, &appm.pal, &mut appm.screen);
}

// -- Code from rust-vs-c: ^ ----------------------------------------------
