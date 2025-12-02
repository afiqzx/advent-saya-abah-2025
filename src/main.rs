static DATA: &str = "";

fn main() {
    let mut dial = Dial::new();
    let mut zero_stop = 0;
    let mut num_passed_zero_total = 0;
    let mut num_passed_zero = 0;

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
            (is_zero, num_passed_zero) = dial.turn_right(step)
        } else if direction == 'L' {
            (is_zero, num_passed_zero) = dial.turn_left(step)
        }

        if is_zero {
            zero_stop += 1;
        }

        num_passed_zero_total += num_passed_zero;
    }

    println!(
        "zero count : {zero_stop}, num_passed_zero : {num_passed_zero_total}, total: {}",
        num_passed_zero_total + zero_stop
    );
}

struct Dial {
    point_to: i32,
}

impl Dial {
    pub fn new() -> Self {
        Dial { point_to: 50 }
    }

    pub fn turn_right(&mut self, mut step: i32) -> (bool, i32) {
        let mut num_passed_zero = 0;
        while step > 100 {
            step = step - 100;
            num_passed_zero += 1;
        }

        self.point_to += step;

        if self.point_to > 100 {
            self.point_to -= 100;

            num_passed_zero += 1;
        } else if self.point_to == 100 {
            self.point_to -= 100;
        }

        (self.point_to == 0, num_passed_zero)
    }

    pub fn turn_left(&mut self, mut step: i32) -> (bool, i32) {
        let mut num_passed_zero = 0;
        let curr_point = self.point_to;
        while step > 100 {
            step = step - 100;
            num_passed_zero += 1;
        }

        self.point_to -= step;

        if self.point_to < 0 {
            self.point_to += 100;
            if curr_point != 0 {
                num_passed_zero += 1;
            }
        }

        (self.point_to == 0, num_passed_zero)
    }
}
