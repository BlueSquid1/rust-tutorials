use utils::math;

pub fn setup() -> (math::Matrix, math::Matrix) {
    return (
        math::Matrix::new(math::Dimensions { rows: 2, cols: 3 }),
        math::Matrix::new(math::Dimensions { rows: 2, cols: 3 }),
    );
}
