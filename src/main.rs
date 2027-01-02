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

        let mut frame = vec![vec!['.'; 25]; 25];
        ball1.bounce();
        frame[((ball1.x / 4.0) - 1.0) as usize][((ball1.y / 4.0) - 1.0) as usize] = 'O';

        for x in frame {
            for y in x {
                print!("{y} ");
            }
            println!();
        }
    }
}

impl Ball {
    fn bounce(&mut self) {
        self.x_vel += 1.0;
        self.x += self.x_vel;
        self.y += self.y_vel;

        if self.x < 10.0 {
            self.x_vel *= -0.99;
            self.y_vel *= 0.99;
            self.x = 10.0;
        }
        if self.x > 100.0 {
            self.x_vel *= -0.99;
            self.y_vel *= 0.99;
            self.x = 100.0;
        }
        if self.y < 10.0 {
            self.y_vel *= -0.99;
            self.y = 10.0;
        }
        if self.y > 100.0 {
            self.y_vel *= -0.99;
            self.y = 100.0;
        }
    }
}
