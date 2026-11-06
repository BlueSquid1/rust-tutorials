use utils::math;

fn main() {
    let dims = math::Dimensions { rows: 3, cols: 4 };
    let mat = math::Matrix::new(dims);
    mat.display();
}
