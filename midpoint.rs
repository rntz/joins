#![allow(dead_code, unused_variables, unused_assignments)]

fn intersect(xs: &[u32], ys: &[u32]) -> usize {
    let xn = xs.len();
    let yn = ys.len();
    if xn > yn { return intersect(ys, xs); }
    if xn == 0 { return 0; }
    let xmid = xn / 2;
    debug_assert!(xmid < xn);
    let x = xs[xmid];
    let mut ymid = ys.partition_point(|y| *y < x);

    // first half
    let mut count = intersect(&xs[0..xmid], &ys[0..ymid]);

    // check the middle
    if ymid >= yn { return count }   // nothing left in ys.
    let y = ys[ymid];
    if x == y {
        count += 1;
        ymid += 1;
    }

    // second half
    return count + intersect(&xs[xmid+1..], &ys[ymid..]);
}

// Version of the above that always binary-searches from the root for better
// cache behavior.
fn intersect_root(xs: &[u32], ys: &[u32]) -> usize {
    if xs.len() <= ys.len() {
        intersect_rooted(xs, 0, xs.len(), ys, 0, ys.len())
    } else {
        intersect_rooted(ys, 0, ys.len(), xs, 0, xs.len())
    }
}

fn intersect_rooted(
    xs: &[u32], xlo: usize, xhi: usize,
    ys: &[u32], ylo: usize, yhi: usize,
) -> usize
{
    if xhi - xlo > yhi - ylo { return intersect_rooted(ys, ylo, yhi, xs, xlo, xhi); }
    if xhi <= xlo { return 0; }
    let xmid = xlo + (xhi - xlo) / 2;
    debug_assert!(xmid < xhi);
    let x = xs[xmid];
    let mut ymid = ys.partition_point(|y| *y < x);

    // first half
    let mut count = intersect_rooted(xs, xlo, xmid, ys, ylo, ymid);

    // check the middle
    if ymid >= yhi { return count }   // nothing left in ys.
    let y = ys[ymid];
    if x == y {
        count += 1;
        ymid += 1;
    }

    // second half
    return count + intersect_rooted(xs, xmid+1, xhi, ys, ymid, yhi);
}

// intersection via standard library structures
fn intersect_ref(xs: &[u32], ys: &[u32]) -> usize {
    #[allow(unused_imports)]
    use std::collections::{BTreeSet,HashSet};
    if xs.len() > ys.len() { return intersect_ref(ys, xs); }
    let xset: BTreeSet<u32> = xs.iter().copied().collect();
    let yset: BTreeSet<u32> = ys.iter().copied().collect();
    return xset.intersection(&yset).count();
}

// Hand-optimized intersection using galloping search.
fn intersect_fast(xs: &[u32], ys: &[u32]) -> usize {
    let xn = xs.len();
    if xn == 0 { return 0 }
    let yn = ys.len();

    let mut count = 0;
    let mut i = 0;
    let mut j = 0;
    let mut x = xs[0];

    loop {
        // Leapfrog ys past xs.
        j += gallop(&ys[j..], |y| x <= y);
        if j >= yn { break }
        let y = ys[j];
        if x == y { count += 1; }
        i += 1;

        // Leapfrog xs past ys.
        i += gallop(&xs[i..], |x| y <= x);
        if i >= xn { break }
        x = xs[i];
        if x == y { count += 1; }
        j += 1;
    }

    return count;
}

// Galloping search (exponential probing followed by binary search), based on DataFrog's gallop(),
// https://github.com/rust-lang/datafrog/blob/07bf407c740db506a56bcb4af3eb474eb83ca815/src/join.rs#L137
fn gallop<X: Copy, F: FnMut(X) -> bool>(elems: &[X], mut test: F) -> usize {
    let n = elems.len();
    if n == 0 || test(elems[0]) { return 0 }
    let mut lo = 0;
    let mut step = 1;
    while step < n - lo && !test(elems[lo + step]) { // exponential probing phase
        lo += step;
        step <<= 1;
    }
    step >>= 1;
    while step > 0 {                                 // binary search phase
        if step < n - lo && !test(elems[lo + step]) {
            lo += step;
        }
        step >>= 1;
    }
    return lo + 1;
}

// ===== BENCHMARKING =====
const N: u32 = 100_000_000;

use std::time::Instant;
fn timed_secs<X, F: FnOnce() -> X>(f: F) -> (X, f32) {
    let now = Instant::now();
    let result = f();
    return (result, now.elapsed().as_secs_f32());
}

fn ntimes<F: Fn()>(n: usize, f: F) { for _ in 0..n { f() } }

fn main() {
    use std::io::{stdout,Write};
    print!("Constructing vectors... "); stdout().flush().expect("io error");
    let now = Instant::now();
    let evens: Vec<u32>  = (0..).map(|x| x * 2)    .take_while(|x| *x <= N).collect();
    let odds:  Vec<u32>  = (0..).map(|x| 1 + x * 2).take_while(|x| *x <= N).collect();
    let threes: Vec<u32> = (0..).map(|x| x * 3)    .take_while(|x| *x <= N).collect();
    let ends:  Vec<u32>  = vec![0, N];
    println!("took {:.2}s", now.elapsed().as_secs_f32());

    let (vfast, vfastsecs) = timed_secs(|| intersect_fast(&evens[..], &threes[..]));
    println!("{:.3}s  {vfast} intersect_fast", vfastsecs);
    let (v, vsecs)       = timed_secs(|| intersect    (&evens[..], &threes[..]));
    println!("{:.3}s  {v} intersect", vsecs);
    let (v, vsecs)       = timed_secs(|| intersect    (&evens[..], &threes[..]));
    println!("{:.3}s  {v} intersect", vsecs);
    let (v, vsecs)       = timed_secs(|| intersect    (&evens[..], &threes[..]));
    println!("{:.3}s  {v} intersect", vsecs);
    let (vroot, vrootsecs) = timed_secs(|| intersect_root(&evens[..], &threes[..]));
    println!("{:.3}s  {vroot} intersect_root", vrootsecs);
    let (vroot, vrootsecs) = timed_secs(|| intersect_root(&evens[..], &threes[..]));
    println!("{:.3}s  {vroot} intersect_root", vrootsecs);
    let (vroot, vrootsecs) = timed_secs(|| intersect_root(&evens[..], &threes[..]));
    println!("{:.3}s  {vroot} intersect_root", vrootsecs);

    assert!(v == vfast);
    assert!(v == vroot);
}
