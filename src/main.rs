use std::vec;
use std::{thread, time};

struct Ball {
    x: f64,
    y: f64,
    x_vel: f64,
    y_vel: f64,
}

fn main() {
    let mut ball1 = Ball {
        x: 10.0,
        y: 50.0,
        x_vel: 10.0,
        y_vel: 10.0,
    };
    let sleep = time::Duration::from_millis(30);
    loop {
        println!();
        thread::sleep(sleep);
        ball1.x_vel += 1.0;
        ball1.x += ball1.x_vel;
        ball1.y += ball1.y_vel;
        let mut frame = vec![vec!['.'; 25]; 25];
        if ball1.x < 10.0 {
            ball1.x_vel *= -0.99;
            ball1.y_vel *= 0.99;
            ball1.x = 10.0;
        }
        if ball1.x > 100.0 {
            ball1.x_vel *= -0.99;
            ball1.y_vel *= 0.99;
            ball1.x = 100.0;
        }
        if ball1.y < 10.0 {
            ball1.y_vel *= -0.99;
            ball1.y = 10.0;
        }
        if ball1.y > 100.0 {
            ball1.y_vel *= -0.99;
            ball1.y = 100.0;
        }
        frame[((ball1.x / 4.0) - 1.0) as usize][((ball1.y / 4.0) - 1.0) as usize] = 'O';
        for x in frame {
            for y in x {
                print!("{y} ");
            }
            println!();
        }
    }
}
