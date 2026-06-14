use std::thread::sleep;
use std::time::*;
use colored::Colorize;
mod penger;
use penger::*;

static HEIGHT: usize = 32*6;
static WIDTH: usize = HEIGHT;

pub const _FS: [[usize;2]; 12] = [
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],

    [0, 3],
    [1, 2],
    [7, 4],
    [6, 5],
];


#[derive(Clone, Copy)]
struct Point{
    x:f32,
    y:f32

}

pub struct POINT3D{
    x:f32,
    y:f32,
    z:f32,
}

fn screen(mut point: Point) -> Point {
    point.x = (point.x + 1.0) / 2.0 * WIDTH as f32;
    point.y = (1.0 - (point.y + 1.0) / 2.0) * HEIGHT as f32;

    // fix buffer over flow
    point.x = point.x.clamp(0.0, (WIDTH - 1) as f32);
    point.y = point.y.clamp(0.0, (HEIGHT - 1) as f32);
    point
}

fn _clear() -> [[bool; WIDTH]; HEIGHT]{
    let buff: [[bool; WIDTH]; HEIGHT] = [[false; WIDTH]; HEIGHT];
    buff
}
fn project(p:POINT3D) -> Point{
    let p = Point{
            x:p.x/p.z,
            y:p.y/p.z
    };
    p
}

fn rotate_xz(p:&POINT3D,angle:f32) -> POINT3D{
    let c = angle.cos();
    let s = angle.sin();
    POINT3D {
        x: p.x*c-p.z*s,
        y:p.y,
        z: p.x*s+p.z*c,
    }
}
fn _idk(p:POINT3D,angle:f32) -> POINT3D{
//    x' = x cos θ − y sin θ
//    y' = x sin θ + y cos θ
    let c = angle.cos();
    let s = angle.sin();
    POINT3D {
        x: p.x*c-p.y*s,
        y:p.y,
        z: p.x*s+p.y*c,
    }
}
fn main() {
    let dz: f32 = 1.0;
    let mut angle: f32 = 0.;
    let mut game_area: [[bool; WIDTH]; HEIGHT];
    let mut _first_dot = Point{x:0.,y:0.};
    loop {
        game_area = _clear();
        angle += 0.05;
        
        //for line in _FS{
        //    let pixel = screen(project(translate_z(rotate_xz(&VS[line[0]], angle), dz)));
        //    let pixel2 = screen(project(translate_z(rotate_xz(&VS[line[1]], angle), dz)));
        //    game_area = _connect_metrixes(game_area,pixel,pixel2,);
        //}
        for triangle in LINES{
            let pixel0 = screen(project(translate_z(rotate_xz(&PENGER[triangle[0]], angle), dz)));
            let pixel1 = screen(project(translate_z(rotate_xz(&PENGER[triangle[1]], angle), dz)));
            let pixel2 = screen(project(translate_z(rotate_xz(&PENGER[triangle[2]], angle), dz)));
            game_area = _connect_metrixes(game_area, pixel0,pixel1);
            game_area = _connect_metrixes(game_area, pixel1,pixel2);
            game_area = _connect_metrixes(game_area, pixel0,pixel2);
        }
        render_game(game_area);
        sleep(Duration::from_millis(150));
    }
}
fn translate_z(p:POINT3D,time:f32) -> POINT3D{
    POINT3D{x:p.x,y:p.y,z:p.z + time}
}

fn render_game(buff: [[bool; WIDTH]; HEIGHT]) {

    print!("{}[2J", 27 as char);
    print!("{esc}[2J{esc}[1;1H", esc = 27 as char);

    for y in (0..HEIGHT).step_by(2) {
        for x in 0..WIDTH {
            let upper_pixel = buff[y][x];
            let lower_pixel = if y + 1 < HEIGHT { buff[y + 1][x] } else { false };

            match (upper_pixel, lower_pixel) {
                (true, true) => print!("{}", "▀".green().on_green()),
                    (true, false) => print!("{}", "▀".green().on_black()),
                    (false, true) => print!("{}", "▀".black().on_green()),
                (false, false) => print!("{}", " ".on_black()),
            }
        }
        println!();
    }
}


//do later
fn _connect_metrixes(
    mut buff: [[bool; WIDTH]; HEIGHT],
    vec1: Point,
    vec2: Point 
) -> [[bool; WIDTH]; HEIGHT] {

    let mut x0 = vec1.x as i32;
    let mut y0 = vec1.y as i32;
    let x1 = vec2.x as i32;
    let y1 = vec2.y as i32;

    let dx = if x1 > x0 { x1 - x0 } else { x0 - x1 };
    let dy = if y1 > y0 { y1 - y0 } else { y0 - y1 };

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;

    loop {
        if x0 >= 0 && y0 >= 0 &&
           (x0 as usize) < WIDTH &&
           (y0 as usize) < HEIGHT {
            buff[y0 as usize][x0 as usize] = true;
        }

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = err * 2;

        if e2 > -dy {
            err -= dy;
            x0 += sx;
        }

        if e2 < dx {
            err += dx;
            y0 += sy;
        }
    }

    buff
}
