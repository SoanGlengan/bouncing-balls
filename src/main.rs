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
        x: 1,
        y: 50,
        x_vel: 0,
        y_vel: 0,
    };
    let sleep = time::Duration::from_millis(66);
    loop {
        println!();
        thread::sleep(sleep);
        ball1.x_vel += 1;
        ball1.x += ball1.x_vel;
        ball1.y += ball1.y_vel;
        let mut frame = vec![vec![','; 10]; 10];
        frame[(ball1.x / 10) as usize][((ball1.y / 10) - 1) as usize] = '0';
        for x in frame {
            println!("{:?}", x)
        }
    }
}
