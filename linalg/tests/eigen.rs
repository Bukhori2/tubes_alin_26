//! Tes transformasi 2×2 dan analisis eigen.

use linalg::{eigen2, power_iteration, Eigen2, LinalgError, Mat2, Matrix};

const TOL: f64 = 1e-6;

fn matrix(rows: &[&[f64]]) -> Matrix {
    let rows: Vec<Vec<f64>> = rows.iter().map(|r| r.to_vec()).collect();
    Matrix::from_rows(&rows).expect("contoh valid")
}

fn assert_eigen_pair(m: &Mat2, lambda: f64, v: [f64; 2]) {
    let mv = m.mul_vec(v);
    assert!((mv[0] - lambda * v[0]).abs() < TOL, "A·v = λ·v (x)");
    assert!((mv[1] - lambda * v[1]).abs() < TOL, "A·v = λ·v (y)");
    let norm = v[0].hypot(v[1]);
    assert!((norm - 1.0).abs() < TOL, "vektor eigen harus satuan");
}

#[test]
fn mat2_invers_dan_rotasi() {
    let m = Mat2::new([[1.0, 2.0], [3.0, 4.0]]);
    let identity = m.mul(m.inverse().unwrap());
    for (i, row) in identity.0.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!((value - expected).abs() < TOL, "M·M⁻¹ = I");
        }
    }

    // Determinan rotasi = 1 dan rotasi bersifat aditif terhadap sudut.
    let a = 0.4;
    let b = -0.9;
    assert!((Mat2::rotation(a).det() - 1.0).abs() < TOL);
    let composed = Mat2::rotation(a).mul(Mat2::rotation(b));
    let expected = Mat2::rotation(a + b);
    for i in 0..2 {
        for j in 0..2 {
            assert!((composed.0[i][j] - expected.0[i][j]).abs() < TOL);
        }
    }

    // Singular tidak punya invers.
    assert_eq!(
        Mat2::new([[1.0, 2.0], [2.0, 4.0]]).inverse().unwrap_err(),
        LinalgError::Singular
    );
}

#[test]
fn eigen2_matriks_diagonal() {
    let m = Mat2::new([[2.0, 0.0], [0.0, 3.0]]);
    match eigen2(&m) {
        Eigen2::Real { pairs } => {
            assert_eq!(pairs.len(), 2);
            for (lambda, v) in pairs {
                assert_eigen_pair(&m, lambda, v);
            }
        }
        other => panic!("harusnya Real, dapat {other:?}"),
    }
}

#[test]
fn eigen2_matriks_simetris() {
    let m = Mat2::new([[2.0, 1.0], [1.0, 2.0]]);
    match eigen2(&m) {
        Eigen2::Real { pairs } => {
            assert_eq!(pairs.len(), 2);
            for (lambda, v) in &pairs {
                assert_eigen_pair(&m, *lambda, *v);
            }
            let mut values: Vec<f64> = pairs.iter().map(|(l, _)| *l).collect();
            values.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!((values[0] - 1.0).abs() < TOL);
            assert!((values[1] - 3.0).abs() < TOL);
        }
        other => panic!("harusnya Real, dapat {other:?}"),
    }
}

#[test]
fn rotasi_90_derajat_kompleks() {
    match eigen2(&Mat2::rotation(std::f64::consts::FRAC_PI_2)) {
        Eigen2::Complex { re, im } => {
            assert!(re.abs() < TOL);
            assert!((im - 1.0).abs() < TOL);
        }
        other => panic!("rotasi 90° harusnya Complex, dapat {other:?}"),
    }
}

#[test]
fn shear_defektif_hanya_satu_pasangan() {
    let m = Mat2::new([[1.0, 1.0], [0.0, 1.0]]);
    match eigen2(&m) {
        Eigen2::Real { pairs } => {
            assert_eq!(pairs.len(), 1, "shear defektif: eigenspace 1 dimensi");
            assert_eigen_pair(&m, pairs[0].0, pairs[0].1);
        }
        other => panic!("harusnya Real, dapat {other:?}"),
    }
}

#[test]
fn power_iteration_cocok_dengan_eigen2() {
    let a = matrix(&[&[2.0, 1.0], &[1.0, 2.0]]);
    let (lambda, v) = power_iteration(&a, 1e-12, 1000).unwrap();
    assert!((lambda - 3.0).abs() < TOL, "eigenvalue dominan harus 3");

    // v memenuhi A·v = λ·v.
    let av = a.mul_vec(&v).unwrap();
    for i in 0..v.len() {
        assert!((av[i] - lambda * v[i]).abs() < TOL);
    }

    // Bandingkan dengan eigenvalue dominan dari eigen2.
    let m = Mat2::new([[a[(0, 0)], a[(0, 1)]], [a[(1, 0)], a[(1, 1)]]]);
    if let Eigen2::Real { pairs } = eigen2(&m) {
        let dominant = pairs.iter().map(|(l, _)| *l).fold(f64::MIN, f64::max);
        assert!((lambda - dominant).abs() < TOL);
    }
}

#[test]
fn power_iteration_tidak_konvergen_pada_rotasi() {
    // Rotasi 90°: eigenvalue ±i, vektor berosilasi tanpa konvergensi.
    let a = matrix(&[&[0.0, -1.0], &[1.0, 0.0]]);
    assert_eq!(
        power_iteration(&a, 1e-12, 100).unwrap_err(),
        LinalgError::NoConvergence
    );
}
