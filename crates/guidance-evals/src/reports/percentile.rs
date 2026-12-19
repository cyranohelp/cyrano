/// The value below which `percent` of the sorted `values` lie, by the
/// nearest rank.
pub(crate) fn percentile<T>(sorted_values: &[T], percent: usize) -> Option<&T> {
    let rank = (sorted_values.len() * percent).div_ceil(100);
    sorted_values.get(rank.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_median_of_four_values_is_the_second() {
        // Exercise and verify
        assert_eq!(percentile(&[1, 2, 3, 4], 50), Some(&2));
    }

    #[test]
    fn the_ninetieth_percentile_of_ten_values_is_the_ninth() {
        // Exercise and verify
        assert_eq!(percentile(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 90), Some(&9));
    }

    #[test]
    fn no_values_have_no_percentile() {
        // Exercise and verify
        assert_eq!(percentile::<u32>(&[], 50), None);
    }
}
