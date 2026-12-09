use crate::linalg::Vec2;

/// Matriks 2×2 dengan vektor a dan b sebagai kolom.
pub fn determinant(_a: Vec2, _b: Vec2) -> f32 {
    let Vec2 { x: a_x, y: a_y } = _a;
    let Vec2 { x: b_x, y: b_y } = _b;
    a_x * b_y - a_y * b_x
}

/// Dua kolom membentang R² jika determinannya tidak mendekati nol.
pub fn spans_plane(_a: Vec2, _b: Vec2) -> bool {
    determinant(_a, _b).abs() > 1e-6
}

/// Koordinat target dalam basis terurut (a, b).
pub fn coordinates_in_basis(_a: Vec2, _b: Vec2, _target: Vec2) -> Option<Vec2> {
    let det = determinant(_a, _b);
    if det.abs() < 1e-6 {
        None
    } else {
        let Vec2 { x: a_x, y: a_y } = _a;
        let Vec2 { x: b_x, y: b_y } = _b;
        let Vec2 { x: t_x, y: t_y } = _target;
        let c_x = (t_x * b_y - t_y * b_x) / det;
        let c_y = (t_y * a_x - t_x * a_y) / det;
        Some(Vec2::new(c_x, c_y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_vectors_do_not_span_the_plane() {
        let a = Vec2::new(2.0, -1.0);
        let b = Vec2::new(6.0, -3.0);
        assert_eq!(determinant(a, b), 0.0);
        assert!(!spans_plane(a, b));
        assert_eq!(coordinates_in_basis(a, b, Vec2::new(5.0, 1.0)), None);
        assert!(!spans_plane(Vec2::new(1.0, 0.0), Vec2::new(1.0, 5e-7)));
    }

    #[test]
    fn coordinates_follow_the_column_order() {
        let a = Vec2::new(2.0, 1.0);
        let b = Vec2::new(3.0, 2.0);
        let target = Vec2::new(5.0, 1.0);
        assert_eq!(determinant(a, b), 1.0);
        assert!(spans_plane(a, b));
        assert_eq!(
            coordinates_in_basis(a, b, target),
            Some(Vec2::new(7.0, -3.0))
        );
        assert_eq!(
            coordinates_in_basis(b, a, target),
            Some(Vec2::new(-3.0, 7.0))
        );
        assert_eq!(
            coordinates_in_basis(
                Vec2::new(2.0, 0.0),
                Vec2::new(0.0, 4.0),
                Vec2::new(1.0, -3.0)
            ),
            Some(Vec2::new(0.5, -0.75)),
        );
    }
}
