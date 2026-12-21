// Exact finite-time mass for a fair walk with absorbing endpoints.
fn counts(width: usize, start: usize, steps: usize) -> Option<Vec<u32>> {
    if !(1..=8).contains(&width) || start > width || steps > 16 {
        return None;
    }
    let mut current = vec![0; width + 1];
    current[start] = 1;
    for _ in 0..steps {
        let mut next = vec![0; width + 1];
        // An absorbed prefix has two suffix extensions but stays in place.
        next[0] = 2 * current[0];
        next[width] = 2 * current[width];
        for site in 1..width {
            next[site - 1] += current[site];
            next[site + 1] += current[site];
        }
        current = next;
    }
    Some(current)
}

fn oracle(width: usize, start: usize, steps: usize) -> Vec<u32> {
    let mut histogram = vec![0; width + 1];
    for bits in 0..(1usize << steps) {
        let mut site = start;
        for bit in 0..steps {
            if site == 0 || site == width {
                break;
            }
            if (bits >> bit) & 1 == 1 {
                site += 1;
            } else {
                site -= 1;
            }
        }
        histogram[site] += 1;
    }
    histogram
}

fn main() {
    let mut fixtures = 0;
    for width in 1..=8 {
        for start in 0..=width {
            for steps in 0..=10 {
                let row = counts(width, start, steps).unwrap();
                assert_eq!(row, oracle(width, start, steps));
                assert_eq!(row.iter().sum::<u32>(), 1 << steps);
                fixtures += 1;
            }
        }
    }
    let row = counts(3, 1, 4).unwrap();
    assert_eq!(row, [10, 1, 0, 5]);
    println!(
        "fixtures={fixtures}; low={} high={} alive={} total=16",
        row[0], row[3], row[1] + row[2]
    );
}
