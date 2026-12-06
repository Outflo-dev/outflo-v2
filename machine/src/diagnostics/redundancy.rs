use std::collections::HashSet;

pub fn exact_overlap(
    previous: &[&[u8]],
    current: &[&[u8]],
) -> (usize, usize) {
    let known: HashSet<&[u8]> =
        previous.iter().copied().collect();

    let mut count = 0;
    let mut bytes = 0;

    for &information in current {
        if known.contains(information) {
            count += 1;
            bytes += information.len();
        }
    }

    (count, bytes)
}
