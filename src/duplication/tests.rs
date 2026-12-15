//! The grouping step finds what it found before, faster: its suffix array is the one a comparison sort
//! made (duplicates at fallow's time spec GRP-2, GRP-3).

use super::suffixes;

/// The suffix array as it was made before this change: prefix doubling, each round put in order by a
/// comparison sort (duplicates at fallow's time spec GRP-3).
fn doubled(symbols: &[u64]) -> Vec<usize> {
    let count = symbols.len();
    let mut order: Vec<usize> = (0..count).collect();

    if count < 2 {
        return order;
    }

    let mut sorted = symbols.to_vec();

    sorted.sort_unstable();
    sorted.dedup();

    let mut rank: Vec<usize> = symbols
        .iter()
        .map(|symbol| sorted.partition_point(|other| other < symbol))
        .collect();
    let mut next = vec![0; count];
    let mut step = 1;

    loop {
        let key = |place: usize| (rank[place], rank.get(place + step).map_or(0, |after| after + 1));

        order.sort_unstable_by_key(|place| key(*place));
        next[order[0]] = 0;

        for pair in order.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }

        std::mem::swap(&mut rank, &mut next);

        if rank[order[count - 1]] == count - 1 {
            break;
        }

        step *= 2;
    }

    order
}

/// A sequence of the length given, of symbols below the alphabet's size, drawn from the seed given.
fn drawn(count: usize, alphabet: u64, seed: u64) -> Vec<u64> {
    let mut state = seed;

    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);

            (state >> 33) % alphabet
        })
        .collect()
}

#[test]
fn makes_the_suffix_array_a_comparison_sort_made() {
    let mut sequences: Vec<Vec<u64>> = vec![
        Vec::new(),
        vec![7],
        vec![3, 3],
        vec![5; 64],
        (0..200).collect(),
        (0..200).rev().collect(),
    ];
    // Shaped as `Text::of` makes it: forms that repeat, and a symbol of its own after each list.
    let mut shaped = Vec::new();
    let mut alone = u64::from(u32::MAX);

    for list in 0..40 {
        for item in 0..=list % 9 {
            shaped.push(item % 4);
        }

        alone += 1;
        shaped.push(alone);
    }

    sequences.push(shaped);

    for (count, alphabet) in [(10, 2), (100, 2), (1000, 3), (2000, 10), (5000, 50)] {
        for seed in 0..3 {
            sequences.push(drawn(count, alphabet, seed));
        }
    }

    for symbols in &sequences {
        assert_eq!(suffixes(symbols), doubled(symbols), "{} symbols", symbols.len());
    }
}
