use std::time::{SystemTime, Duration};

fn main() { 
    let run_all_days = false;
    let current_day = 9;
    let dont_run_samples = false;
    let obfuscate_results = false;

    // Macros and whatnot {{{
    let mut timer = SystemTime::now();

    let mut deductions;

    const ESC: char = 27 as char;

    let mut is_sample;
    let mut sample_ans_p1: Option<String> = None;
    let mut sample_ans_p2: Option<String> = None;

    let mut p1_time = Duration::from_secs(0);
    let mut p2_time = Duration::from_secs(0);


    macro_rules! obfuscate {
        ($string: expr) => {
            if obfuscate_results {
                format!("######")
            } else {
                format!("{}", $string)
            }
        }
    }

    macro_rules! p1 {
        ($ans: expr) => {
            let ans = $ans;
            p1_time = timer.elapsed().expect("Couldn't calculate run time!");
            if !is_sample {
                println!("[{}] Part 1: {} {}", time_fmt!(p1_time - deductions), obfuscate!(ans),
                if p1_time.as_millis() > 0 {
                    format!("   +{} us", p1_time.as_micros() - p1_time.as_millis() * 1000)
                } else {
                    format!("")
                }
                ); 
            } else {
                if let Some(sample_ans_p1) = &sample_ans_p1 {
                    sample_assert!(sample_ans_p1, ans);
                }
            }
            timer = SystemTime::now();
        }
    }

    macro_rules! p2 {
        ($ans: expr) => {
            let ans = $ans;
            p2_time = timer.elapsed().expect("Couldn't calculate run time!");
            if !is_sample {
                println!("[{}] Part 2: {} {}", time_fmt!(p2_time), obfuscate!(ans),
                if p2_time.as_millis() > 0 {
                    format!("   +{} us", p2_time.as_micros() - p2_time.as_millis() * 1000)
                } else {
                    format!("")
                }
                ); 
            } else {
                if let Some(sample_ans_p2) = &sample_ans_p2 {
                    sample_assert!(sample_ans_p2, ans);
                }
            }
            timer = SystemTime::now();
        }
    }

    #[allow(unused_macros)]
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
            if format!("{}", $a) == format!("{}", $b) {
                println!("         {ESC}[32mSample passes ✓{ESC}[0m");
            } else {
                println!("         {ESC}[31mSample fails ❌ {ESC}[0mExpected {} got {}!", $a, $b);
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

    macro_rules! day {
        ($day: expr, $body: expr) => {
            {
                if run_all_days || current_day == $day {
                    timer = SystemTime::now();
                    if let Ok(raw_data) = std::fs::read_to_string(format!("./data/day_{}.txt", stringify!($day))) {

                        deductions = Duration::from_secs(0);

                        let mut current_sample_ans_p1 = None;
                        let mut current_sample_ans_p2 = None;
                        let mut current_block = String::new();
                        let mut samples = vec![];

                        for line in raw_data.lines() {
                            if let Some(tmp) = line.strip_prefix("--p1") {
                                current_sample_ans_p1 = Some(tmp.trim().to_owned());
                            } else if let Some(tmp) = line.strip_prefix("--p2") {
                                current_sample_ans_p2 = Some(tmp.trim().to_owned());
                            } else if line.starts_with("--end-sample") {
                                samples.push((current_sample_ans_p1.clone(), current_sample_ans_p2.clone(), current_block.trim().to_owned()));
                                current_block.clear();
                                current_sample_ans_p1 = None;
                                current_sample_ans_p2 = None;
                            } else if line == "" {
                                current_block.push_str(&format!("\n"));
                            } else {
                                current_block.push_str(&format!("{}\n", line));
                            }
                        }

                        let actual_data = format!("{}", current_block.trim());

                        println!("         {ESC}[1m{ESC}[4mDay {}:{ESC}[0m", stringify!($day));
                        if !dont_run_samples {
                            let mut sample_num = 1;
                            for (p1_ans, p2_ans, sample) in samples {
                                is_sample = true;
                                sample_ans_p1 = p1_ans;
                                sample_ans_p2 = p2_ans;
                                println!("Running sample number {}", sample_num); 
                                $body(sample.clone());    
                                sample_num += 1;
                            }
                        }
                        is_sample = false;

                        //println!("Sample: {}\n\nData: {}", sample, data);

                        let io_time = timer.elapsed().expect("Couldn't calculate I/O time!");

                        let tmp_data = actual_data.clone();
                        timer = SystemTime::now();
                        $body(tmp_data);
                        println!("[{}] I/O Time", time_fmt!(io_time));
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
    day!(1, |data: String| {
        use std::collections::HashMap;

        // Write a unit test using the sample.
        let mut nums = HashMap::with_capacity(500);
        let mut sorted_nums: Vec<(usize, usize)>;
        let len;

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
    day!(2, |data: String| {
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
    day!(3, |data: String| {
        let width = data.lines().next().unwrap().len();
        let height = data.lines().count();

        let mut grid = Vec::with_capacity(height);
        let mut cache_grid = Vec::with_capacity(height);
        let mut box_count = 0;

        for row in data.lines() {
            let mut row_vec = Vec::with_capacity(width);
            let mut cache_row = Vec::with_capacity(width);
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

        for y in 0..height - 1 {
            for x in grid[y].iter() {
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

        p2!(box_count);
    });
    // }}}

    // Day 4 {{{
    day!(4, |data: String| {


        let mut res = 0;

        let p2_barcode = data.replace("\n", "");

        // Barcode solver {{{
        macro_rules! solve_barcode { 
            ($barcode: expr) => { 
                {
                    let barcode = $barcode.chars().collect::<Vec<char>>();
                    let barcode_len = $barcode.len();

                    let mut minimal_length = barcode_len;
                    let mut mask = Vec::with_capacity(barcode_len);
                    for ins_len in 1..barcode_len {
                        mask.clear();
                        mask.extend_from_slice(&barcode[0..ins_len]);

                        let mut j = 0;
                        let mut matching = true;
                        while j < barcode_len {
                            let local_match;

                            if j + mask.len() < barcode_len {
                                // Alternate comparison code

                                local_match = mask.iter().zip(&barcode[j..j+mask.len()]).all(|(a, b)| {
                                    if *a != '?' && *b != '?' {
                                        return *a == *b;
                                    } else {
                                        return true;
                                    }
                                });

                                if local_match {
                                    mask.copy_from_slice(&barcode[j..j+ins_len]);
                                }

                                //println!("{:?} {:?} {}", &mask[..], &barcode[j..j+mask.len()], local_match);
                            } else {
                                let size = barcode_len - j;

                                local_match = mask[0..size].iter().zip(&barcode[j..j+size]).all(|(a, b)| {
                                    if *a != '?' && *b != '?' {
                                        return *a == *b;
                                    } else {
                                        return true;
                                    }
                                });

                                //println!("{:?} {:?} {}", &mask[0..size], &barcode[j..j+size], local_match);

                            }

                            matching = matching && local_match;
                            if !matching {
                                break;
                            }
                            j += mask.len();
                        }
                        if matching {
                            minimal_length = ins_len;
                            break;
                        } 
                    }
                    minimal_length
                }
            }
        } 
        // }}}


        for barcode in data.lines() { 
            res += solve_barcode!(barcode);
        }

        p1!(res);


        p2!(solve_barcode!(p2_barcode));
    });
    // }}}

    // Day 5 {{{
    day!(5, |data: String| {
        use std::collections::HashSet;

        #[derive(Debug)]
        enum MicrowaveButton {
            Append(usize),
            Multiply(usize),
            Divide(usize),
            Replace(String, String),
            Octal,
            Backspace
        }


        macro_rules! apply_p2 { // {{{
            ($button: expr, $num: expr) => {
                {
                    use MicrowaveButton::*;
                    let res = match $button {
                        Append(a) => $num * 10 + a,
                        Multiply(a) => $num * a,
                        Divide(a) => $num / a,
                        Replace(a, with_b) => format!("{}", $num).replace(a, with_b).parse().unwrap(),
                        Octal => {
                            let mut dec_num = $num;
                            let mut final_num = 0;
                            let mut index = 1;

                            while dec_num != 0 {
                                final_num += (dec_num % 8) * index;
                                index *= 10;
                                dec_num /= 8;
                            }

                            final_num
                        },
                        Backspace => $num / 10
                    };

                    if res > 9999 {
                        $num
                    } else {
                        res
                    }
                }
            } 
        } // }}}

    macro_rules! apply { // {{{
        ($button: expr, $num: expr) => {
            {
                use MicrowaveButton::*;
                match $button {
                    Append(a) => $num * 10 + a,
                    Multiply(a) => $num * a,
                    Divide(a) => $num / a,
                    Replace(a, with_b) => format!("{}", $num).replace(a, with_b).parse().unwrap(),
                    Octal => {
                        let mut dec_num = $num;
                        let mut final_num = 0;
                        let mut index = 1;

                        while dec_num != 0 {
                            final_num += (dec_num % 8) * index;
                            index *= 10;
                            dec_num /= 8;
                        }

                        final_num
                    },
                    Backspace => $num / 10
                    }
            }
        }
    } // }}}

    let mut buttons = vec![];

    for button in data.split_whitespace() {
        let button = button.strip_circumfix('[', ']').unwrap();
        if button == "oct" {
            buttons.push(MicrowaveButton::Octal);
        } else if button == "bksp" {
            buttons.push(MicrowaveButton::Backspace);
        } else if button.starts_with("*") {
            buttons.push(MicrowaveButton::Multiply(button.strip_prefix("*").unwrap().parse().unwrap()));
        } else if button.starts_with("/") {
            buttons.push(MicrowaveButton::Divide(button.strip_prefix("/").unwrap().parse().unwrap())); 
        } else if button.contains("->") {
            let (left, right) = button.split_once("->").unwrap(); 
            buttons.push(MicrowaveButton::Replace(left.to_owned(), right.to_owned()));
        } else {
            buttons.push(MicrowaveButton::Append(button.parse().unwrap()));
        }
    }


    let mut unique_numbers = HashSet::new();
    let mut working_stack = vec![(0, 0)];

    unique_numbers.insert(0); 

    while working_stack.len() > 0 {
        let (buttons_pressed, current_number) = working_stack.pop().unwrap();

        if buttons_pressed > 2 {
            continue;
        }

        for btn in buttons.iter() {
            let new_number = apply!(btn, current_number);
            unique_numbers.insert(new_number); 
            working_stack.push((buttons_pressed + 1, new_number));
        }
    }

    p1!(unique_numbers.iter().fold(0, |sum, &elem| sum + elem));

    let mut working_stack = vec![0];

    let mut possible_numbers = [false; 10_000];

    let mut p2_ans = 0;

    while working_stack.len() > 0 {
        let current_number = working_stack.pop().unwrap();

        for btn in buttons.iter() {
            let new_number = apply_p2!(btn, current_number);

            if !possible_numbers[new_number] {
                p2_ans += new_number;
                possible_numbers[new_number] = true;
                working_stack.push(new_number);
            }
        }
    }

    p2!(p2_ans);

    });
    // }}}

    // Day 6 {{{
    day!(6, |data: String| {
        use std::collections::{HashMap, VecDeque, HashSet};

        let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

        for conn in data.lines() {
            let (left, right) = conn.split_once("-").unwrap();
            let left = left.parse().unwrap();

            for right_conn in right.split(',').map(|a| a.parse().unwrap()) {
                connections.entry(right_conn).and_modify(|list| list.push(left)).or_insert(vec![left]);
            }

            let mut right = right.split(',').map(|a| a.parse().unwrap());

            connections.entry(left).and_modify(|list| list.extend(&mut right)).or_insert(right.collect());
        }

        let mut corners: Vec<usize> = Vec::with_capacity(4);
        let mut edges: Vec<usize> = Vec::new();
        let mut inside: Vec<usize> = Vec::new();
        corners.extend(connections.iter().filter(|(k, v)| {
            if v.len() == 3 {
                edges.push(**k);
            } else if v.len() == 4 {
                inside.push(**k);
            }
            v.len() == 2
        }).map(|(k, _)| k));

        macro_rules! is_corner {
            ($a: expr) => {
                corners.contains($a)
            }
        }

        macro_rules! is_edge {
            ($a: expr) => {
                edges.contains($a)
            }
        }

        let start_corner = corners[0];
        let (adjacent_corner, orthogonal_corner, edge_length) = {
            let first;
            let mut last = start_corner;
            macro_rules! next {
                ($a: expr) => { 
                    {
                        let mut a = 0;
                        for c in connections[&$a].iter() {
                            if *c != last && (is_corner!(c) || is_edge!(c)) {
                                last = $a;
                                a = *c;
                                break;
                            }
                        }
                        a
                    }
                }
            }


            let mut current = next!(last);

            first = current;

            let mut len = 1;

            while !is_corner!(&current) {
                len += 1;
                current = next!(current);
            }

            let adjacent = current;

            last = start_corner;
            current = *connections[&start_corner].iter().filter(|a| **a != first).next().unwrap();

            while !is_corner!(&current) {
                current = next!(current);
            }

            (adjacent, current, len)
        };

        let mut first_corner_diagonal = HashSet::new();

        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();
        queue.push_back((0, corners[0]));

        while queue.len() > 0 {
            let (dist, current) = queue.pop_front().unwrap();

            if dist == edge_length {
                first_corner_diagonal.insert(current);
            } else {
                visited.insert(current);
                queue.extend(connections[&current].iter().filter(|a| visited.insert(**a)).map(|a| (dist + 1, *a)));
            }
        }

        visited.clear();
        queue.push_back((0, adjacent_corner));

        while queue.len() > 0 {
            let (dist, current) = queue.pop_front().unwrap();

            if dist == edge_length {
                if first_corner_diagonal.contains(&current) {
                    p1!(current);
                    break;
                }
            } else {
                visited.insert(current);
                queue.extend(connections[&current].iter().filter(|a| visited.insert(**a)).map(|a| (dist + 1, *a)));
            }
        }

        // ID 1: (47,30)
        // ID 2: (29,59)
        // ID 3: (56,35)

        macro_rules! distance_between {
            ($a: expr, $b:expr) => {
                {
                    let mut queue = VecDeque::new();
                    let mut visited = HashSet::new();
                    queue.push_back((0, $a));

                    let mut distance = 0;

                    while queue.len() > 0 {
                        let (dist, current) = queue.pop_front().unwrap();

                        if current == $b {
                            distance = dist;
                            break;
                        } else {
                            visited.insert(current);
                            queue.extend(connections[&current].iter().filter(|a| visited.insert(**a)).map(|a| (dist + 1, *a)));
                        }
                    }
                    distance
                }
            }
        }


        let (id1_x, id1_y);
        let (id2_x, id2_y);

        if is_sample {
            (id1_x, id1_y) = (11isize, 20isize);
            (id2_x, id2_y) = (10isize, 22isize);
        } else {
            (id1_x, id1_y) = (47, 30);
            (id2_x, id2_y) = (29, 59);
        }

        macro_rules! local_coord {
            ($id: expr) => {
                {
                    let dist1 = distance_between!(corners[0], $id);
                    let dist2 = distance_between!(adjacent_corner, $id);
                    let dist3 = distance_between!(orthogonal_corner, $id);

                    let x1 = (edge_length + dist1 - dist2) / 2;
                    let y1 = (edge_length + dist1 - dist3) / 2;

                    (x1, y1)
                }
            }
        }

        let (mut lx1,mut ly1): (isize, isize) = local_coord!(1);
        let (mut lx2,mut ly2) = local_coord!(2);
        let (mut lx, mut ly) = local_coord!(if is_sample { 7 } else { 2026 } );

        if (lx1 - lx2).abs() == (id1_y - id2_y).abs() {
            std::mem::swap(&mut lx1,&mut ly1);
            std::mem::swap(&mut lx2,&mut ly2);
            std::mem::swap(&mut lx,&mut ly);
        }

        let ax = (lx1 - lx2) / (id1_x - id2_x);
        let ay = (ly1 - ly2) / (id1_y - id2_y);

        let (cx, cy) = (id1_x - ax * lx1, id1_y - ay * ly1);

        p2!(format!("{},{}", lx + cx, ly + cy));
    });
    // }}}

    // Day 7 {{{
    day!(7, |data: String| {
        use std::collections::HashMap;

        #[derive(Debug, Clone)]
        enum Instruction {
            Absolute((isize, isize)),
            Relative(String, (isize, isize)),
            Between(String, String), // c = (a + b) / 2
        }

        let mut variables = HashMap::new();

        let mut ins_list = vec![];

        macro_rules! register_variable {
            ($a: expr) => {
                if !variables.contains_key(&$a) {
                    variables.insert($a, variables.len());
                }
            }
        }

        for ins in data.lines() {
            if let Some((location, instruction)) = ins.split_once(" is between ") {
                let (a, b) = instruction.split_once(" and ").unwrap();

                let ins = Instruction::Between(a.to_owned(), b.to_owned());

                register_variable!(a.to_owned());
                register_variable!(b.to_owned());
                register_variable!(location.to_owned());

                ins_list.push((location.to_owned(), ins));
            } else if let Some((location, instruction)) = ins.split_once(" is at ") {
                let (x, y) = instruction.split_once(",").unwrap();
 
                let ins = Instruction::Absolute((x.parse().unwrap(), y.parse().unwrap()));
                
                register_variable!(location.to_owned());

                ins_list.push((location.to_owned(), ins));
            } else if let Some((location, instruction)) = ins.split_once(" is ") {
                let (offset, rel) = instruction.split_once(" from ").unwrap();
                let (x, y) = offset.split_once(",").unwrap();

                let ins = Instruction::Relative(rel.to_owned(), (x.parse().unwrap(), y.parse().unwrap()));
                
                register_variable!(rel.to_owned());
                register_variable!(location.to_owned());
                
                ins_list.push((location.to_owned(), ins));
            } else {
                unreachable!();
            }
        }

        let n = 2 * variables.len();
        
        let mut matrix: Vec<Vec<f64>> = vec![vec![0.0; n]; ins_list.len() * 2];
        let mut rhs = Vec::with_capacity(1000);

        let mut ir = 0;
        for (loc, ins) in ins_list {
            let loc = 2 * (*variables.get(&loc).unwrap());
            match ins {
                Instruction::Between(a, b) => {
                    let ai = 2 * (*variables.get(&a).unwrap());
                    let bi = 2 * (*variables.get(&b).unwrap());

                    matrix[ir][loc] = 2.0;
                    matrix[ir+1][loc + 1] = 2.0;

                    matrix[ir][ai] = -1.0;
                    matrix[ir+1][ai + 1] = -1.0;

                    matrix[ir][bi] = -1.0;
                    matrix[ir+1][bi + 1] = -1.0;

                    rhs.push(0.0);
                    rhs.push(0.0);
                },

                Instruction::Absolute((x, y)) => {
                    matrix[ir][loc] = 1.0;
                    matrix[ir+1][loc + 1] = 1.0;
                    rhs.push(x as f64);
                    rhs.push(y as f64);
                },

                Instruction::Relative(a, (x, y)) => {
                    let ai = 2 * (*variables.get(&a).unwrap());

                    matrix[ir][loc] = 1.0;
                    matrix[ir+1][loc + 1] = 1.0;

                    matrix[ir][ai] = -1.0;
                    matrix[ir+1][ai + 1] = -1.0;

                    rhs.push(x as f64);
                    rhs.push(y as f64);
                }
            }

            ir += 2;
        }

        let mut p_col = 0;
        let mut p_row = 0;
        while p_col < n && p_row < matrix.len() {
            //println!("{:?} {}", matrix[i], rhs[i]);
            while p_col < n && p_row < matrix.len() && matrix[p_row][p_col] == 0.0 {
                for j in p_row+1..matrix.len() {
                    if matrix[j][p_col] != 0.0 {
                        matrix.swap(j, p_row);
                        rhs.swap(j, p_row);
                        break;
                    }
                }

                if matrix[p_row][p_col] == 0.0 {
                    p_col += 1;
                }
            }

            
            if p_col == n {
                panic!("PIVOT NOT FOUND!");
            }


            let pivot = matrix[p_row][p_col];

            for j in p_row + 1..matrix.len() {
                if matrix[j][p_col] != 0.0 {
                    let multiplier = matrix[j][p_col] / pivot;

                    matrix[j][p_col] = 0.0;
                    for k in p_col+1..n {
                        matrix[j][k] -= matrix[p_row][k] * multiplier;
                    }

                    rhs[j] -= rhs[p_row] * multiplier;
                }
            }

            p_col += 1;
            p_row += 1;
        }


        // Backsubstituition
        let mut solved_vars = vec![0.0; n];

        let min_idx = std::cmp::min(variables.get(&format!("SHOVEL")).unwrap_or(&0),variables.get(&format!("X")).unwrap_or(&0)); 

        for i in (0..matrix.len()).rev() {
            let mut j = 0; // Variable we are solving for

            while j < n {
                if matrix[i][j] != 0.0 {
                    break;
                }
                j += 1;
            }

            if j == n {
                continue;
            }

            if j < *min_idx {
                break;
            }

            let mut ax = 0.0;
            for k in j+1..n {
                ax += solved_vars[k] * matrix[i][k];
            }

            solved_vars[j] = (rhs[i] - ax) / matrix[i][j];
        }

        if let Some(idx) = variables.get(&format!("SHOVEL")) {
            p1!(format!("{},{}", solved_vars[idx * 2], solved_vars[idx * 2 + 1]));
        }

        if let Some(idx) = variables.get(&format!("X")) {
            p2!(format!("{},{}", solved_vars[idx * 2], solved_vars[idx * 2 + 1]));
        }
    });
    // }}}

    // Day 8 {{{
    day!(8, |data: String| {
        let mut seed = String::new();
        let mut password_start: usize = 0;
        let mut password_len: usize = 0;

        for line in data.lines() {
            if let Some(seed_raw) = line.strip_prefix("Seed: ") {
                seed = seed_raw.to_owned();
            } else if let Some(start) = line.strip_prefix("Password start: ") {
                password_start = start.parse().unwrap();
            } else if let Some(len) = line.strip_prefix("Password length: ") {
                password_len = len.parse().unwrap();
            }
        }

        macro_rules! find_password {
            ($password_start: expr, $password_len: expr) => {
                {
                    let pass: Vec<_> = seed.chars().collect();
                    let mut ans = String::with_capacity(password_len);

                    for i in 0..$password_len {
                        let mut position: usize = $password_start + i;
                        let mut n;


                        while position > seed.len() {
                            n = (((1.0 + 8.0 * (position as f64 - seed.len() as f64)).sqrt() - 1.0) / 2.0).floor() as usize;
                            while seed.len() + n * (n + 1) / 2 < position {
                                n += 1;
                            }
                            let offset = seed.len() + n * (n + 1) / 2 - position;

                            position = n + offset;
                        }
                        ans.push(pass[position - 1]);
                    }
                    ans
                }
            }
        }

        let ans = find_password!(password_start, password_len);

        p1!(format!("{}", ans));

        let ans = find_password!(password_start + 100000000000000, password_len);

        p2!(format!("{}", ans));
    });
    // }}}

    // Day 9 {{{
    day!(9, |data: String| {
        if !is_sample {
            return;
        }

        #[derive(PartialEq, Debug, Copy, Clone)]
        enum Trace {
            BottomLeft, // 7
            BottomRight,// F
            TopLeft,    // J
            TopRight,   // L
            Horizontal, // -
            Vertical,   // |
            Obstacle,   // #
            Unknown,    // .
        }

        let mut grid: Vec<Vec<Trace>> = vec![];

        let mut obstacle_count = 0;

        let width = data.lines().next().unwrap().len();
        let height = data.lines().count();

        for line in data.lines() {
            let mut row = Vec::with_capacity(line.len());
            for c in line.chars() {
                row.push(match c {
                    '7' => Trace::BottomLeft,
                    'F' => Trace::BottomRight,
                    'J' => Trace::TopLeft,
                    'L' => Trace::TopRight,
                    '-' => Trace::Horizontal,
                    '|' => Trace::Vertical,
                    '#' => {
                        obstacle_count += 1;
                        Trace::Obstacle
                    },
                    '.' => Trace::Unknown,
                    _ => unreachable!()
                });

            }
            grid.push(row);
        }

        let mut lookup = vec![None; 16];

        // Top Right Bottom Left
        // 0   1     0      1
        lookup[0b0101] = Some(Trace::Horizontal);
        // 1   0     1      0
        lookup[0b1010] = Some(Trace::Vertical);
        // 1   1     0      0
        lookup[0b1100] = Some(Trace::TopRight);
        // 1   0     0      1
        lookup[0b1001] = Some(Trace::TopLeft);
        // 0   1     1      0
        lookup[0b0110] = Some(Trace::BottomRight);
        // 0   0     1      1
        lookup[0b0011] = Some(Trace::BottomLeft);
       
        macro_rules! get_mask_allow_unknown {
            ($x: expr, $y: expr) => {
                {
                    let x = $x;
                    let y = $y;

                    let mut mask = 0;

                    // Is the bottom connectable?
                    if y + 1 < height && (grid[y + 1][x] == Trace::Vertical || grid[y + 1][x] == Trace::TopLeft || grid[y + 1][x] == Trace::TopRight || grid[y + 1][x] == Trace::Unknown) {
                        mask = mask | 0b0010;
                    }

                    // Is the top connectable?
                    if y > 0 && (grid[y - 1][x] == Trace::Vertical || grid[y - 1][x] == Trace::BottomLeft || grid[y - 1][x] == Trace::BottomRight || grid[y - 1][x] == Trace::Unknown) {
                        mask = mask | 0b1000;
                    }

                    // Is the left connectable?
                    if x > 0 && (grid[y][x - 1] == Trace::Horizontal || grid[y][x - 1] == Trace::TopRight || grid[y][x - 1] == Trace::BottomRight || grid[y][x - 1] == Trace::Unknown) {
                        mask = mask | 0b0001;
                    }

                    // Is the right connectable?
                    if x + 1 < width && (grid[y][x + 1] == Trace::Horizontal || grid[y][x + 1] == Trace::TopLeft || grid[y][x + 1] == Trace::BottomLeft || grid[y][x + 1] == Trace::Unknown) {
                        mask = mask | 0b0100;
                    }



                    mask
                }
            }
        }

        macro_rules! get_mask {
            ($x: expr, $y: expr) => {
                {
                    let x = $x;
                    let y = $y;

                    let mut mask = 0;

                    if y + 1 < height && (grid[y + 1][x] == Trace::Vertical || grid[y + 1][x] == Trace::TopLeft || grid[y + 1][x] == Trace::TopRight) {
                        mask = mask | 0b0010;
                    }

                    // Is the top connectable?
                    if y > 0 && (grid[y - 1][x] == Trace::Vertical || grid[y - 1][x] == Trace::BottomLeft || grid[y - 1][x] == Trace::BottomRight) {
                        mask = mask | 0b1000;
                    }

                    // Is the left connectable?
                    if x > 0 && (grid[y][x - 1] == Trace::Horizontal || grid[y][x - 1] == Trace::TopRight || grid[y][x - 1] == Trace::BottomRight) {
                        mask = mask | 0b0001;
                    }

                    // Is the right connectable?
                    if x + 1 < width && (grid[y][x + 1] == Trace::Horizontal || grid[y][x + 1] == Trace::TopLeft || grid[y][x + 1] == Trace::BottomLeft) {
                        mask = mask | 0b0100;
                    }

                    mask
                }
            }
        }

        let mut changed = true;
        while changed {
            changed = false;
            for y in 0..height {
                for x in 0..width {

                    if grid[y][x] != Trace::Unknown {
                        continue;
                    }

                    let mut mask = get_mask!(x, y);
                    // Is the bottom connectable?
                    if let Some(trace) = lookup[mask] {
                        changed = true;
                        grid[y][x] = trace;
                    } else {

                        mask = get_mask_allow_unknown!(x, y);

                        if let Some(trace) = lookup[mask] {
                            changed = true;
                            grid[y][x] = trace;
                        }
                    }
                }
            }

        }

        let mut p1: usize = 0;
        for (x, y, trace) in grid.iter().enumerate().flat_map(move |(yy, row)| row.iter().enumerate().map(move |(xx, tr)| (xx, yy, tr))) {
            let position_factor = 1 + x * 1000 + y * 1;
            let cost = match trace {
                Trace::Vertical => 2,
                Trace::Horizontal => 3,
                Trace::BottomRight => 5,
                Trace::BottomLeft => 7,
                Trace::TopRight => 11,
                Trace::TopLeft => 13,
                _ => 0
            };

            p1 += position_factor * cost;
        }

        p1!(p1);


        /*
           let unknowns: HashMap<(usize, usize), Vec<Trace>> = grid.iter().enumerate().flat_map(move |(yy, row)| row.iter().enumerate().map(move |(xx, tr)| (xx, yy, tr)))
           .filter_map(|(x, y, trace)| 
           if *trace == Trace::Unknown { 
           Some(((x, y), vec![
           Trace::Vertical,
           Trace::Horizontal,
           Trace::BottomRight,
           Trace::BottomLeft,
           Trace::TopLeft,
           Trace::TopRight
           ])) 
           } else { 
           None 
           }).collect();

           for ((x, y), states) in unknowns.iter_mut() {

           }
           */

        let mut x = 0;
        let mut y = 0;

        'outer: for yy in 0..height {
            for xx in 0..width {
                if grid[yy][xx] != Trace::Unknown && grid[yy][xx] != Trace::Obstacle {
                    x = xx;
                    y = yy;
                    break 'outer;
                }
            }
        }

        let mut visited = Vec::new();

        #[allow(unused_macros)]
        macro_rules! print_grid {
            () => {
                print!("{}[H", 27 as char);
                let mut rx;
                let mut ry = 0;
                for row in grid.iter() {
                    rx = 0;
                    for tr in row.iter() {
                        if visited.contains(&(rx, ry)) {
                            print!("{}[31m", 27 as char);
                        }
                        if rx == x && ry == y {
                            print!("A");
                        } else {
                            print!("{}", match tr {
                                &Trace::BottomRight => '┌',
                                &Trace::BottomLeft => '┐',
                                &Trace::TopLeft => '┘',
                                &Trace::TopRight => '└',
                                &Trace::Horizontal => '─',
                                &Trace::Vertical => '│',
                                &Trace::Obstacle => '#',
                                &Trace::Unknown => '.',
                            });
                        }
                        if visited.contains(&(rx, ry)) {
                            print!("{}[0m", 27 as char);
                        }
                        rx += 1;
                    }
                    ry += 1;
                    println!();
                }
            }
        }

        print_grid!();


        let sx = x;
        let sy = y;
        visited.push((x, y));

        match grid[y][x] {
            Trace::Horizontal  => visited.push((x + 1, y)),
            Trace::Vertical    => visited.push((x, y + 1)),
            Trace::TopLeft     => visited.push((x - 1, y)),
            Trace::TopRight    => visited.push((x + 1, y)),
            Trace::BottomRight => visited.push((x + 1, y)),
            Trace::BottomLeft  => visited.push((x - 1, y)),
            _ => unreachable!()
        }

        let mut guesses: Vec<(usize, Vec<Trace>)> = vec![];

        let mut rewind = false;

        while visited.len() < width * height {
            let (lx, ly) = visited[visited.len() - 2];
            let (x, y) = visited[visited.len() - 1];

            if rewind || x >= width || y >= height || (x == sx && y == sy) || visited[0..visited.len() - 1].contains(&(x, y)) {
                rewind = false;
                if x == sx && y == sy {
                    println!("FOUND A LOOP {}", visited.len());
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }

                print_grid!();
                //println!("Repeating! {:?} {:?}", visited, guesses);
                while guesses.len() > 0 {
                    let (last_point, mut next_guess) = guesses.pop().unwrap();
                    while visited.len() > last_point {
                        visited.pop().unwrap();
                    }
                    let (x, y) = visited[visited.len() - 1];
                    //println!("{:?} {} {:?}", grid[y][x], last_point, visited);
                    if next_guess.len() > 0 {
                        grid[y][x] = next_guess.pop().unwrap();
                        guesses.push((visited.len(), next_guess));
                        break;
                    } else {
                        grid[y][x] = Trace::Unknown;
                    }
                }
                continue;
            }

            match (grid[ly][lx], grid[y][x]) {
                (Trace::Horizontal, Trace::Vertical) => rewind = true,
                (Trace::Vertical, Trace::Horizontal) => rewind = true,
                (Trace::TopLeft, Trace::TopLeft) => rewind = true,
                (Trace::TopRight, Trace::TopRight) => rewind = true,
                (Trace::BottomLeft, Trace::BottomLeft) => rewind = true,
                (Trace::BottomRight, Trace::BottomRight) => rewind = true,
                _ => {}
            }

            if rewind { 
                continue;
            }

            match grid[y][x] {
                Trace::Horizontal => {
                    if lx + 1 == x {
                        visited.push((x + 1, y));
                    } else if x > 0 {
                        visited.push((x - 1, y));
                    } else {
                        rewind = true;
                    }
                },
                Trace::Vertical => {
                    if ly + 1 == y {
                        visited.push((x, y + 1));
                    } else if y > 0 {
                        visited.push((x, y - 1));
                    } else {
                        rewind = true;
                    }
                },
                Trace::TopLeft => {
                    if lx + 1 == x {
                        if y > 0 {
                            visited.push((x, y - 1));
                        } else {
                            rewind = true;
                        }
                    } else {
                        if x > 0 {
                            visited.push((x - 1, y));
                        } else {
                            rewind = true;
                        }
                    }
                },
                Trace::TopRight => {
                    if x + 1 == lx {
                        if y > 0 {
                            visited.push((x, y - 1));
                        } else {
                            rewind = true;
                        }
                    } else {
                        visited.push((x + 1, y));
                    }
                },
                Trace::BottomLeft => {
                    if lx + 1 == x {
                        visited.push((x, y + 1));
                    } else if x > 0 {
                        visited.push((x - 1, y));
                    } else {
                        rewind = true;
                    }
                },
                Trace::BottomRight => {
                    if x + 1 == lx {
                        visited.push((x, y + 1));
                    } else {
                        visited.push((x + 1, y));
                    }
                },
                Trace::Unknown => {
                    //println!("Unknown found: {:?} {:?} {},{} {},{}", visited, grid[ly][lx], x, y, lx, ly);
                    let (set, pos) = match grid[ly][lx] {
                        Trace::Horizontal  => {
                            if lx + 1 == x {
                                (Trace::Horizontal, vec![Trace::BottomLeft, Trace::TopLeft])
                            } else {
                                (Trace::Horizontal, vec![Trace::BottomRight, Trace::TopRight])
                            }
                        },
                        Trace::Vertical    => {
                            if ly + 1 == y {
                                (Trace::Vertical  , vec![Trace::TopLeft, Trace::TopRight])
                            } else {
                                (Trace::Vertical, vec![Trace::BottomLeft, Trace::BottomRight])
                            }
                        },
                        Trace::BottomLeft  => {
                            if x + 1 == lx {
                                (Trace::Horizontal, vec![Trace::BottomRight, Trace::TopRight])
                            } else {
                                (Trace::Vertical  , vec![Trace::TopLeft, Trace::TopRight])
                            }
                        },
                        Trace::BottomRight  => {
                            if lx + 1 == x {
                                (Trace::Horizontal, vec![Trace::BottomLeft, Trace::TopLeft])
                            } else {
                                (Trace::Vertical  , vec![Trace::TopLeft, Trace::TopRight])
                            }
                        },
                        Trace::TopLeft  => {
                            if x + 1 == lx {
                                (Trace::Horizontal, vec![Trace::BottomRight, Trace::TopRight])
                            } else {
                                (Trace::Vertical  , vec![Trace::BottomLeft, Trace::BottomRight])
                            }
                        },
                        Trace::TopRight  => {
                            if lx + 1 == x {
                                (Trace::Horizontal, vec![Trace::BottomLeft, Trace::TopLeft])
                            } else {
                                (Trace::Vertical  , vec![Trace::BottomLeft, Trace::BottomRight])
                            }
                        },
                        _ => unreachable!()
                    };
                    grid[y][x] = set;
                    guesses.push((visited.len(), pos));
                },
                Trace::Obstacle => {
                    rewind = true;
                }
            }
        }
        //let mut guesses = Vec::new();
    });
    // }}}

    // Day 10 {{{

    day!(10, |data: String| {
        if !is_sample {
            return;
        }

        #[derive(Debug, PartialEq, Clone, Copy)]
        enum Cell {
            Path,
            Crystal,
            Robot,
            Shelter
        }

        let mut grid_dists: Vec<Vec<usize>> = vec![];
        let mut grid: Vec<Vec<Cell>> = vec![];
        let mut height = 0;
        let mut width = 0;
        let mut robots = vec![];
        let mut shelters = vec![];
        let mut grids = vec![];

        for line in data.lines() {
            if line == "" {
                grids.push((width, height, grid.clone(), grid_dists.clone(), robots.clone(), shelters.clone()));
                grid.clear();
                grid_dists.clear();
                robots.clear();
                shelters.clear();
                height = 0;
                width = 0;
                continue;
            } else {
                width = 0;
                grid.push(line.chars().map(|c|
                        {
                            width += 1;
                            match c {
                                '#' => Cell::Crystal,
                                '@' => {
                                    robots.push((width - 1, height));
                                    Cell::Robot
                                },
                                '.' => Cell::Path,
                                'S' => {
                                    shelters.push((width - 1, height));
                                    Cell::Shelter
                                },
                                _ => unreachable!()
                            }
                        }
                ).collect());
                grid_dists.push(vec![0; width]);
                height += 1;
            }
        }

        grids.push((width, height, grid.clone(), grid_dists.clone(), robots.clone(), shelters.clone()));

        let mut p1: usize = 1;

        for (width, height, grid, mut grid_dists, robots, mut shelters) in grids {
            use std::sync::Arc;

            for (sx, sy) in shelters.iter() {

                let sx = *sx;
                let sy = *sy;
                use std::collections::{HashSet, VecDeque};

                grid_dists[sy][sx] = 0;
                let mut visited = HashSet::new();
                let mut queue = VecDeque::new();

                queue.push_back(((sx, sy), 0));
                visited.insert((sx, sy));

                while queue.len() > 0 {
                    let ((cx, cy), distance) = queue.pop_front().unwrap();
                    if cx > 0 && grid[cy][cx - 1] != Cell::Crystal && visited.insert((cx - 1, cy)) {
                        grid_dists[cy][cx - 1] = distance + 1;
                        queue.push_back(((cx - 1, cy), distance + 1));
                    }

                    if cx + 1 < width && grid[cy][cx + 1] != Cell::Crystal && visited.insert((cx + 1, cy)) {
                        grid_dists[cy][cx + 1] = distance + 1;
                        queue.push_back(((cx + 1, cy), distance + 1));
                    }

                    if cy > 0 && grid[cy - 1][cx] != Cell::Crystal && visited.insert((cx, cy - 1)) {
                        grid_dists[cy - 1][cx] = distance + 1;
                        queue.push_back(((cx, cy - 1), distance + 1));
                    }

                    if cy + 1 < height && grid[cy + 1][cx] != Cell::Crystal && visited.insert((cx, cy + 1)) {
                        grid_dists[cy + 1][cx] = distance + 1;
                        queue.push_back(((cx, cy + 1), distance + 1));
                    }
                }
            }

            let mut region_score = 0;
            for (rx, ry) in robots.iter() {
                region_score += grid_dists[*ry][*rx];
            }

            p1 *= region_score;

            let mut robots_at_goal = false;
            let mut moves = 0;

            use std::io::stdin;
            let stdin = stdin();
            loop {
                let mut dists = vec![0; 4];

                robots_at_goal = true;


                for (rx, ry) in shelters.iter() {
                    let rx = *rx;
                    let ry = *ry;

                    if grid[ry - 1][rx] != Cell::Crystal {
                        dists[0] += grid_dists[ry - 1][rx];
                    } else {
                        dists[0] += grid_dists[ry][rx];
                    }

                    if grid[ry][rx + 1] != Cell::Crystal {
                        dists[1] += grid_dists[ry][rx + 1];
                    } else {
                        dists[1] += grid_dists[ry][rx];
                    }

                    if grid[ry + 1][rx] != Cell::Crystal {
                        dists[2] += grid_dists[ry + 1][rx];
                    } else {
                        dists[2] += grid_dists[ry][rx];
                    }

                    if grid[ry][rx - 1] != Cell::Crystal {
                        dists[3] += grid_dists[ry][rx - 1];
                    } else {
                        dists[3] += grid_dists[ry][rx];
                    }

                    robots_at_goal = robots_at_goal && grid[ry][rx] == Cell::Robot;
                }

                println!("{:?}", dists);
                let mut input = String::new();
                stdin.read_line(&mut input);
                let direction = input.trim().parse::<usize>().unwrap();//dists.iter().enumerate().rev().max_by_key(|(_, a)| **a).unwrap().0;

                let mut px = 0;
                let mut py = 0;
                for row in grid_dists.iter() {
                    px = 0;
                    for dist in row.iter() {
                        print!("{:>8} ", if shelters.contains(&(px, py)) {
                            format!("S")
                        } else {
                            format!("{}", dist)
                        });
                        px += 1;
                    }
                    py += 1;
                    println!();
                }

                print!("{:?} ", shelters);
                if direction == 0 {
                    print!("Up ");
                    shelters.iter_mut().for_each(|(x, y)| if grid[*y - 1][*x] != Cell::Crystal { *y -= 1 }); 
                } else if direction == 1 { 
                    print!("Right ");
                    shelters.iter_mut().for_each(|(x, y)| if grid[*y][*x + 1] != Cell::Crystal { *x += 1 }); 
                } else if direction == 2 { 
                    print!("Down ");
                    shelters.iter_mut().for_each(|(x, y)| if grid[*y + 1][*x] != Cell::Crystal { *y += 1 }); 
                } else if direction == 3 { 
                    print!("Left ");
                    shelters.iter_mut().for_each(|(x, y)| if grid[*y][*x - 1] != Cell::Crystal { *x -= 1 }); 
                }

                let mut score = 0;
                for (sx, sy) in shelters.iter() {
                    let (sx, sy) = (*sx, *sy);
                    score += grid_dists[sy][sx];
                }
                print!("{} ", score);

                moves += 1;
                if moves > 100 {
                    break;
                }
                println!("{:?} {:?}", shelters, dists);
            }

            println!("{}", moves);
            break;
        }

        p1!(p1);
    });

    // }}}

    // Final stats {{{
    _ = timer;
    println!("Total Time: {}\n", time_fmt!(total_time.elapsed().unwrap()));
    // }}}
}

