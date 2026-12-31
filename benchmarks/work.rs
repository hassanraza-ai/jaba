use std::io::{self, BufRead, Write};

fn cycle(mut x: i64) -> i64 {
    for _ in 0..10000 {
        x = (x * 17 + 3) % 1000003;
    }
    x
}

fn request(line: &str) -> String {
    if let Some((_, text)) = line.split_once('|') {
        return text.chars().count().to_string();
    }
    let n: i64 = line.parse().unwrap();
    match n {
        0 => 0,
        1000..2000 => cycle(n),
        2000..3000 => {
            let mut values: Vec<_> = (0..1024).map(|i| (i * 37 + n) % 101).collect();
            values.reverse();
            values.iter().zip(1..).map(|(x, i)| x * i).sum()
        }
        3000 => std::fs::read_to_string("scores.txt")
            .unwrap()
            .lines()
            .map(|s| s.parse::<i64>().unwrap())
            .sum(),
        4000..5000 => {
            let jobs: Vec<_> = (n..n + 4)
                .map(|x| std::thread::spawn(move || cycle(x)))
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).sum()
        }
        5000 => {
            let contents = std::fs::read_to_string("school.txt").unwrap();
            let pupils: Vec<_> = contents
                .lines()
                .map(|row| {
                    let mut parts = row.split(',');
                    let id = parts.next().unwrap().parse::<i64>().unwrap();
                    let name = parts.next().unwrap();
                    let mark = parts.next().unwrap().parse::<i64>().unwrap();
                    (id, name, mark)
                })
                .collect();
            let (mut graded, mut absent, mut missing, mut total) = (0, 0, 0, 0);
            for (_, _, mark) in pupils {
                match mark {
                    -1 => absent += 1,
                    -2 => missing += 1,
                    _ => {
                        graded += 1;
                        total += mark;
                    }
                }
            }
            return format!("{graded} {absent} {missing} {total}");
        }
        _ => panic!(),
    }
    .to_string()
}

fn main() {
    for line in io::stdin().lock().lines() {
        println!("{}", request(&line.unwrap()));
        io::stdout().flush().unwrap();
    }
}
