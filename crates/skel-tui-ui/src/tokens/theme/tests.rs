use super::*;

#[test]
fn the_styles_are_distinct() {
    let all = [title(), dim(), key(), bar(), limit(), border()];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            // dim and border may share a colour; every other pair differs.
            if (*a, *b) != (dim(), border()) {
                assert_ne!(a, b);
            }
        }
    }
}
