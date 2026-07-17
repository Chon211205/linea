mod framebuffer;
mod line;

use raylib::prelude::*;
use framebuffer::Framebuffer;
use line::{line_bresenham, line_dda, line_equation};

fn main() {
    let width = 800;
    let height = 600;

    // Imagen 1: Ecuación
    let mut fb_equation = Framebuffer::new(width, height);
    fb_equation.set_background_color(Color::new(50, 50, 100, 255));
    fb_equation.clear();
    fb_equation.set_current_color(Color::RED);

    line_equation(
        &mut fb_equation,
        Vector2::new(50.0, 50.0),
        Vector2::new(350.0, 250.0),
    );

    fb_equation.render_to_file("equation.png");

    // Imagen 2: DDA
    let mut fb_dda = Framebuffer::new(width, height);
    fb_dda.set_background_color(Color::new(50, 50, 100, 255));
    fb_dda.clear();
    fb_dda.set_current_color(Color::GREEN);

    line_dda(
        &mut fb_dda,
        Vector2::new(50.0, 50.0),
        Vector2::new(350.0, 250.0),
    );

    fb_dda.render_to_file("dda.png");

    // Imagen 3: Bresenham
    let mut fb_bresenham = Framebuffer::new(width, height);
    fb_bresenham.set_background_color(Color::new(50, 50, 100, 255));
    fb_bresenham.clear();
    fb_bresenham.set_current_color(Color::YELLOW);

    line_bresenham(
        &mut fb_bresenham,
        Vector2::new(50.0, 50.0),
        Vector2::new(350.0, 250.0),
    );

    fb_bresenham.render_to_file("bresenham.png");
}