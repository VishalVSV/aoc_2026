use std::time::{SystemTime, Duration};

fn main() { 
    let run_all_days = false;
    let current_day = 3;
    let dont_run_samples = true;


    // Macros and whatnot {{{
    let mut timer = SystemTime::now();

    let mut deductions;

    const ESC: char = 27 as char;

    macro_rules! p1 {
        ($ans: expr) => {
            let p1_time = timer.elapsed().expect("Couldn't calculate run time!");
            println!("[{}] Part 1: {}", time_fmt!(p1_time - deductions), $ans); 
            timer = SystemTime::now();
        }
    }

    macro_rules! p2 {
        ($ans: expr) => {
            let p2_time = timer.elapsed().expect("Couldn't calculate run time!");
            println!("[{}] Part 2: {} {}", time_fmt!(p2_time), $ans,
                if p2_time.as_millis() > 0 {
                    format!("   +{} us", p2_time.as_micros() - p2_time.as_millis() * 1000)
                } else {
                    format!("")
                }
            ); 
            timer = SystemTime::now();
        }
    }

    macro_rules! time {
        ($body: block) => {
            {
                let timer = SystemTime::now();
                $body;
                for code_line in stringify!($body).lines() {
                    println!("{}", code_line);
                }
                println!("Takes {}", time_fmt!(timer.elapsed().expect("Couldn't calculate run time!")).trim_start()); 
            }
        }
    }

    macro_rules! sample_assert {
        ($a: expr, $b: expr) => {
            if $a == $b {
                println!("         {ESC}[32mSample passes ✓{ESC}[0m");
            } else {
                println!("         {ESC}[31mSample fails ❌ {ESC}[0mExpected {} got {}!", $a, $b);
                break;
            }
        }
    }

    macro_rules! time_fmt {
        ($time: expr) => {
            if $time.as_secs() > 0 {
                format!("{ESC}[31m{:>3} s{ESC}[0m", $time.as_secs())
            } else if $time.as_millis() > 0 {
                format!("{ESC}[33m{:>3} ms{ESC}[0m", $time.as_millis())
            } else if $time.as_micros() > 0 {
                format!("{ESC}[32m{:>3} us{ESC}[0m", $time.as_micros())
            } else {
                format!("{ESC}[32m{:>3} ns{ESC}[0m", $time.as_nanos())
            }
        }
    }

    let mut sample;
    let mut data;

    macro_rules! sample {
        ($body: block) => {
            if !dont_run_samples && sample != "" {
                let sample_timer = SystemTime::now();
                $body
                    deductions += sample_timer.elapsed().expect("Couldn't time sample!");
            }
        }
    }

    macro_rules! day {
        ($day: expr, $body: expr) => {
            {
                if run_all_days || current_day == $day {
                    timer = SystemTime::now();
                    if let Ok(raw_data) = std::fs::read_to_string(format!("./data/day_{}.txt", stringify!($day))) {

                        deductions = Duration::from_secs(0);

                        if let Some((raw_sample, raw_data)) = raw_data.split_once("--end-sample") {
                            sample = raw_sample.trim_matches('\n').to_owned();
                            data = raw_data.trim_matches('\n').to_owned();
                        } else {
                            sample = String::new();
                            data = raw_data.trim_matches('\n').to_owned();
                        }

                        //println!("Sample: {}\n\nData: {}", sample, data);

                        let io_time = timer.elapsed().expect("Couldn't calculate I/O time!");

                        println!("         {ESC}[1m{ESC}[4mDay {}:{ESC}[0m", stringify!($day));
                        timer = SystemTime::now();
                        loop 
                        { 
                            $body; 
                            break;
                        }
                        println!("[{}] I/O Time", time_fmt!(io_time))

                    } else {
                        println!("day_{}.txt missing in data!", stringify!($day));
                    }
                    println!();
                }
            }
        }
    }

    let total_time = SystemTime::now();

    // }}}

    // Day 1 {{{ 
    day!(1, {
        use std::collections::HashMap;

        // Write a unit test using the sample.
        let mut nums = HashMap::with_capacity(500);
        let mut sorted_nums: Vec<(usize, usize)>;
        let mut len;

        sample!({
            for line in sample.lines() {
                let num = line.parse::<usize>().unwrap();
                nums.entry(num).and_modify(|count| *count += 1).or_insert(1);
            }

            sorted_nums = nums.iter().map(|(a, b)| (*a, *b)).collect();

            sorted_nums.sort_by_key(|(_, b)| std::cmp::Reverse(*b));

            len = sorted_nums.len();

            sample_assert!(186276, sorted_nums[0].0 * sorted_nums[1].0 * sorted_nums[2].0);
            sample_assert!(193050, sorted_nums[len - 1].0 * sorted_nums[len - 2].0 * sorted_nums[len - 3].0);

            nums.clear();
        });

        for line in data.lines() {
            let num = line.parse::<usize>().unwrap();
            nums.entry(num).and_modify(|count| *count += 1).or_insert(1);
        }

        sorted_nums = nums.iter().map(|(a, b)| (*a, *b)).collect();
        sorted_nums.sort_by_key(|(_, b)| std::cmp::Reverse(*b));
        len = sorted_nums.len();

        p1!(sorted_nums[0].0 * sorted_nums[1].0 * sorted_nums[2].0);

        p2!(sorted_nums[len - 1].0 * sorted_nums[len - 2].0 * sorted_nums[len - 3].0);
    });
    // }}}

    // Day 2 {{{
    day!(2, {

        // r: 0, o: 1, y: 2, g: 3, b: 4, v: 5
        macro_rules! ins_to_num {
            ($a: expr) => {
                match $a {
                    'r' => 0,
                    'o' => 1,
                    'y' => 2,
                    'g' => 3,
                    'b' => 4,
                    'v' => 5,
                    _ => unreachable!()
                }
            }
        }

        let mut current_waypoint = 0;
        let mut distance_travelled = 0;

        sample!({
            for instruction in sample.chars() {
                let destination = ins_to_num!(instruction);

                if destination > current_waypoint {
                    distance_travelled += destination - current_waypoint;
                    current_waypoint = destination;
                } else {
                    distance_travelled += destination + 6 - current_waypoint;
                    current_waypoint = destination;
                }
            }

            //sample_assert!(11, distance_travelled);
            current_waypoint = 0;
            distance_travelled = 0;
        });

        for instruction in data.chars() {
            let destination = ins_to_num!(instruction);

            if destination > current_waypoint {
                distance_travelled += destination - current_waypoint;
                current_waypoint = destination;
            } else {
                distance_travelled += destination + 6 - current_waypoint;
                current_waypoint = destination;
            }
        }

        p1!(distance_travelled);

        // Count number of each instruction and then build the ideal instruction list

        let mut instruction_counts = vec![0; 6];
        let mut instruction_len = 0;
        
        sample!({
            for instruction in sample.chars() {
                instruction_len += 1;
                instruction_counts[ins_to_num!(instruction)] += 1;
            }

            current_waypoint = 0;
            distance_travelled = 0;


            'outer: for _ in 0..instruction_len {
                // Get best instruction
                if instruction_counts[current_waypoint] > 0 {
                    distance_travelled += 6;
                    instruction_counts[current_waypoint] -= 1;
                } else {
                    for i in 1..6 {
                        if instruction_counts[(current_waypoint + 6 - i) % 6] > 0 {
                            // Next best instruction
                            distance_travelled += 6 - i;
                            current_waypoint = (current_waypoint + 6 - i) % 6;
                            instruction_counts[current_waypoint] -= 1;
                            continue 'outer;
                        }
                    }
                }
            }

            sample_assert!(103, distance_travelled);
        });

        for instruction in data.chars() {
            instruction_len += 1;
            instruction_counts[ins_to_num!(instruction)] += 1;
        }

        current_waypoint = 0;
        distance_travelled = 0;


        'outer: for _ in 0..instruction_len {
            // Get best instruction
            if instruction_counts[current_waypoint] > 0 {
                distance_travelled += 6;
                instruction_counts[current_waypoint] -= 1;
            } else {
                for i in 1..6 {
                    if instruction_counts[(current_waypoint + 6 - i) % 6] > 0 {
                        // Next best instruction
                        distance_travelled += 6 - i;
                        current_waypoint = (current_waypoint + 6 - i) % 6;
                        instruction_counts[current_waypoint] -= 1;
                        continue 'outer;
                    }
                }
            }
        }

        p2!(distance_travelled);
    });
    // }}}

    // Day 3 {{{
    day!(3, {
        let width = data.lines().next().unwrap().len();
        let height = data.lines().count();

        let mut grid = Vec::with_capacity(height);
        let mut cache_grid = Vec::with_capacity(height);
        let mut box_count = 0;

        for row in data.lines() {
            let mut row_vec = Vec::with_capacity(row.len());
            let mut cache_row = Vec::with_capacity(row.len());
            //cache_grid.push(row.chars().map(|c| c == '#').collect::<Vec<bool>>());
            for (i, c) in row.chars().enumerate() {
                if c == '#' {
                    row_vec.push(i);
                    cache_row.push(true);
                } else {
                    cache_row.push(false);
                }
            }
            cache_grid.push(cache_row);
            grid.push(row_vec);
        }

        macro_rules! is_tree {
            ($x: expr, $y: expr) => {
                cache_grid[$y][$x]
            }
        }

        for y in 0..height-1 {
            let mut i = 0;
            for tree_col in grid[y].iter() {
                for other_tree in grid[y].iter().skip(i + 1) {
                    let box_size = other_tree - tree_col;
                    if y + box_size >= height {
                        break;
                    }
                    if is_tree!(*tree_col, y + box_size) &&
                        is_tree!(*tree_col + box_size, y + box_size) &&
                            is_tree!(*tree_col + box_size, y) {
                                box_count += 1;
                    }
                }
                i += 1;
            }

        }

        p1!(box_count);

        // Part 2. Assume every tree is the uppermost corner of the square. Only search the bottom
        // right quadrant for second corners.

        box_count = 0;

        let mut iter_count = 0;
        for y in 0..height - 1 {
            for x in grid[y].iter() {
                        iter_count += 1;
                // Second points
                for y2 in y..std::cmp::min(height - 1, y + x + 1) {
                    let dy = y2 - y;
                    for x2 in grid[y2].iter().skip_while(|xx| *xx <= x || **xx < dy ) {
                        let dx = x2 - x;

                        if y2 + dx >= height {
                            break;
                        }

                        // Check if we are at a square.
                        // Rotation matrix is 
                        // [ 0 -1 ]
                        // [ 1  0 ]
                        // (x, y) -> (-y, x)
                        let is_square = is_tree!(x2 - dy, y2 + dx)
                            && is_tree!(x2 - dy - dx, y2 + dx -dy);

                        if is_square {
                            box_count += 1;
                        }
                    }
                }
            }
        }
        println!("{}", iter_count);

        p2!(box_count);
    });
    // }}}

    // Hack to stop the compiler from complaining {{{
    _ = timer;
    println!("Total Time: {}", time_fmt!(total_time.elapsed().unwrap()));
    // }}}
}
