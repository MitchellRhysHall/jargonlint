pub fn digits(value: usize) -> usize {
    value
        .checked_ilog10()
        .and_then(|log| usize::try_from(log).ok())
        .map_or(1, |log| log + 1)
}
