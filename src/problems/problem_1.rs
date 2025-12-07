pub fn solve(input: String) {
    let rotations = input
        .trim()
        .split('\n')
        .map(|i| match &i[0..1] {
            "L" => -i[1..].parse::<i32>().unwrap(),
            "R" => i[1..].parse::<i32>().unwrap(),
            _ => panic!("Invalid input"),
        })
        .collect::<Vec<i32>>();

    let mut counter = 0;
    let mut dial = 50;
    for rot in rotations.iter() {
        println!("Rotating dial {}, to {}", dial, rot);
        dial = (dial + rot).rem_euclid(100);
        println!("Rotatated dial to {}", dial);
        if dial == 0 {
            counter += 1;
        }
    }

    println!("The part 1 answer is {}", counter);
    println!("\n");
    println!("\n");
    println!("\n");

    // part two
    let mut counter = 0;
    let mut dial = 50;
    for rot in rotations.iter() {
        // if we have more than one hundred clicks, we always need to count this
        let mut clicks = (rot.abs() - 1) / 100;

        if dial != 0 {
            if *rot < 0 {
                if (dial + rot % 100) < 0 {
                    // one click
                    clicks += 1;
                }
            } else if (dial + rot % 100) > 100 {
                // one click
                clicks += 1;
            }
        }

        let new_dial = dial + rot;

        counter += clicks;

        dial = new_dial.rem_euclid(100);
        if dial == 0 {
            counter += 1;
        }
    }

    println!("The part 2 answer is {}", counter);
}
