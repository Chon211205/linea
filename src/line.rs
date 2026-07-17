use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub fn line_equation(
    framebuffer: &mut Framebuffer,
    start: Vector2,
    end: Vector2,
) {
    let x0 = start.x.round() as i32;
    let y0 = start.y.round() as i32;

    let x1 = end.x.round() as i32;
    let y1 = end.y.round() as i32;

    // Caso especial: línea vertical
    if x0 == x1 {
        let start_y = y0.min(y1);
        let end_y = y0.max(y1);

        for y in start_y..=end_y {
            framebuffer.point(x0, y);
        }

        return;
    }

    let m = (y1 - y0) as f32 / (x1 - x0) as f32;
    let b = y0 as f32 - m * x0 as f32;

    let start_x = x0.min(x1);
    let end_x = x0.max(x1);

    for x in start_x..=end_x {
        let y = m * x as f32 + b;
        framebuffer.point(x, y.round() as i32);
    }
}

pub fn line_dda(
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

pub fn line_bresenham(
    framebuffer: &mut Framebuffer,
    start: Vector2,
    end: Vector2,
) {
    let mut x0 = start.x.round() as i32;
    let mut y0 = start.y.round() as i32;

    let x1 = end.x.round() as i32;
    let y1 = end.y.round() as i32;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut error = dx + dy;

    loop {
        framebuffer.point(x0, y0);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let error2 = 2 * error;

        if error2 >= dy {
            error += dy;
            x0 += sx;
        }

        if error2 <= dx {
            error += dx;
            y0 += sy;
        }
    }
}