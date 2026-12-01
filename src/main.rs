use std::time::SystemTime;

fn main() { 
    let run_all_days = true;
    let current_day = 1;

    // Macros and whatnot {{{
    let mut timer = SystemTime::now();

    const ESC: char = 27 as char;

    macro_rules! p1 {
        ($ans: expr) => {
            let p1_time = timer.elapsed().expect("Couldn't calculate run time!");
            println!("[{}] Part 1: {}", time_fmt!(p1_time), $ans); 
            timer = SystemTime::now();
        }
    }

    macro_rules! p2 {
        ($ans: expr) => {
            let p2_time = timer.elapsed().expect("Couldn't calculate run time!");
            println!("[{}] Part 2: {}", time_fmt!(p2_time), $ans); 
            timer = SystemTime::now();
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

    let mut sample = String::new();
    let mut data;

    macro_rules! day {
        ($day: expr, $body: expr) => {
            {
                if run_all_days || current_day == $day {
                    timer = SystemTime::now();
                    if let Ok(raw_data) = std::fs::read_to_string(format!("./data/day_{}.txt", stringify!($day))) {


                        if let Some((raw_sample, raw_data)) = raw_data.split_once("--end-sample") {
                            sample = raw_sample.trim_matches('\n').to_owned();
                            data = raw_data.trim_matches('\n').to_owned();
                        } else {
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

    // }}}

    // Day 1 
    day!(1, {
        use std::collections::HashMap;

        // Write a unit test using the sample.
        let mut nums = HashMap::new();

        for line in sample.lines() {
            let num = line.parse::<usize>().unwrap();
            nums.entry(num).and_modify(|count| *count += 1).or_insert(1);
        }

        let mut sorted_nums: Vec<(usize, usize)> = nums.iter().map(|(a, b)| (*a, *b)).collect();

        sorted_nums.sort_by_key(|(_, b)| std::cmp::Reverse(*b));

        let mut len = sorted_nums.len();
        
        sample_assert!(186276, sorted_nums[0].0 * sorted_nums[1].0 * sorted_nums[2].0);
        sample_assert!(193050, sorted_nums[len - 1].0 * sorted_nums[len - 2].0 * sorted_nums[len - 3].0);
        
        nums.clear();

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

    // Hack to stop the compiler from complaining {{{
    _ = timer;
    // }}}
}
