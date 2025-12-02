static DATA: &str = "";

fn main() {
    let mut dial = Dial::new();
    let mut zero_stop = 0;

    let turns: Vec<(char, i32)> = DATA
        .lines()
        .map(|line| {
            let (l, r) = line.split_at(1);

            (
                l.as_bytes().first().unwrap().clone() as char,
                r.parse().unwrap(),
            )
        })
        .collect();

    for (direction, step) in turns {
        let mut is_zero = false;
        if direction == 'R' {
            is_zero = dial.turn_right(step)
        } else if direction == 'L' {
            is_zero = dial.turn_left(step)
        }

        if is_zero {
            zero_stop += 1;
        }
    }

    println!("zero count : {zero_stop}");
}

struct Dial {
    point_to: i32,
}

impl Dial {
    pub fn new() -> Self {
        Dial { point_to: 50 }
    }

    pub fn turn_right(&mut self, mut step: i32) -> bool {
        print!("Step is : {step}, then ");
        while step > 100 {
            step = step - 100;
        }

        println!("Step is : {step}, then ");

        self.point_to += step;
        print!("Point to is : {}, then ", self.point_to);

        if self.point_to >= 100 {
            self.point_to -= 100;
        }
        println!("Point to is : {}, then ", self.point_to);

        self.point_to == 0
    }

    pub fn turn_left(&mut self, mut step: i32) -> bool {
        print!("Step is : {step}, then ");
        while step > 100 {
            step = step - 100;
        }
        println!("Step is : {step}, then ");

        self.point_to -= step;
        print!("Point to is : {}, then ", self.point_to);

        if self.point_to < 0 {
            self.point_to += 100;
        }
        println!("Point to is : {}, then ", self.point_to);

        self.point_to == 0
    }
}
