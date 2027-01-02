use std::vec;
use std::{thread, time};

struct Ball {
    x: i32,
    y: i32,
    x_vel: i32,
    y_vel: i32,
}

fn main() {
    let mut ball1 = Ball {
        x: 10,
        y: 50,
        x_vel: 0,
        y_vel: 5,
    };
    let sleep = time::Duration::from_millis(66);
    loop {
        println!();
        thread::sleep(sleep);
        ball1.x_vel += 1;
        ball1.x += ball1.x_vel;
        ball1.y += ball1.y_vel;
        let mut frame = vec![vec!['.'; 20]; 20];
        if ball1.x > 100 {
            ball1.x_vel *= -1;
            ball1.x = 100;
        }
        if ball1.y < 10 {
            ball1.y_vel *= -1;
            ball1.y = 10;
        }
        if ball1.y > 100 {
            ball1.y_vel *= -1;
            ball1.y = 100;
        }
        frame[((ball1.x / 5) - 1) as usize][((ball1.y / 5) - 1) as usize] = 'O';
        for x in frame {
            for y in x {
                print!("{y} ");
            }
            println!();
        }
    }
}
