pub fn square_of_sum(n: u32) -> u32 {
    let result_square_sum: u32 = (1..=n).sum();
    result_square_sum * result_square_sum
}

pub fn sum_of_squares(n: u32) -> u32 {
    let result_sum_square: u32 = (1..=n).map(|n| (n * n)).sum();
    result_sum_square
}

pub fn difference(n: u32) -> u32 {
    square_of_sum(n) - sum_of_squares(n)
}
