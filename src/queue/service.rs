pub fn lcg_shuffle(v: &mut [usize], seed: usize) {
    let n = v.len();
    if n <= 1 { return; }
    let mut state = seed.wrapping_add(1);
    for i in (1..n).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = state % (i + 1);
        v.swap(i, j);
    }
}
