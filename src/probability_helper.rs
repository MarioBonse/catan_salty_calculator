// For two dice (2d6), the theoretical probabilities are:
// 2: 1/36, 3: 2/36, 4: 3/36, 5: 4/36, 6: 5/36, 7: 6/36,
// 8: 5/36, 9: 4/36, 10: 3/36, 11: 2/36, 12: 1/36
pub const OCCURENCES: [f64; 11] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];

pub fn get_probability(index: usize) -> f64 {
    OCCURENCES[index]/36.0
}