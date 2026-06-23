use another_game::first_wins_parity;

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut lines = input.lines();

    let t: usize = lines.next().unwrap().trim().parse().unwrap();
    let mut out = String::new();

    for _ in 0..t {
        let _n: usize = lines.next().unwrap().trim().parse().unwrap();
        let nums: Vec<u64> = lines
            .next()
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();

        if first_wins_parity(&nums) {
            out.push_str("first\n");
        } else {
            out.push_str("second\n");
        }
    }

    print!("{}", out);
}