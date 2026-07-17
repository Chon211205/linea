use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub fn line(
    framebuffer: &mut Framebuffer,
    start: Vector2,
    end: Vector2,
) {
    let dx = end.x - start.x;
    let dy = end.y - start.y;

    let steps = dx.abs().max(dy.abs()) as i32;

    if steps == 0 {
        framebuffer.point(
            start.x.round() as i32,
            start.y.round() as i32,
        );

        return;
    }

    let x_increment = dx / steps as f32;
    let y_increment = dy / steps as f32;

    let mut x = start.x;
    let mut y = start.y;

    for _ in 0..=steps {
        framebuffer.point(
            x.round() as i32,
            y.round() as i32,
        );

        x += x_increment;
        y += y_increment;
    }
}