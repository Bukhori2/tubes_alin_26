//! Tes properti eliminasi Gauss-Jordan: RREF, rank, determinan, invers, SPL.

mod common;

use common::{diagonally_dominant, random_matrix, Rng};
use linalg::{approx_eq, LinalgError, Matrix, Solution};

const TOL: f64 = 1e-6;

fn matrix(rows: &[&[f64]]) -> Matrix {
    let rows: Vec<Vec<f64>> = rows.iter().map(|r| r.to_vec()).collect();
    Matrix::from_rows(&rows).expect("contoh valid")
}

fn assert_matrix_close(a: &Matrix, b: &Matrix, tol: f64) {
    assert_eq!((a.rows(), a.cols()), (b.rows(), b.cols()));
    for r in 0..a.rows() {
        for c in 0..a.cols() {
            assert!(
                approx_eq(a[(r, c)], b[(r, c)], tol),
                "entri ({r},{c}): {} vs {}",
                a[(r, c)],
                b[(r, c)]
            );
        }
    }
}

#[test]
fn contoh_hitung_tangan_determinan_dan_invers() {
    let a = matrix(&[&[2.0, 1.0], &[1.0, 3.0]]);
    assert!(approx_eq(a.det().unwrap(), 5.0, TOL));
    let inv = a.inverse().unwrap();
    let expected = matrix(&[&[3.0 / 5.0, -1.0 / 5.0], &[-1.0 / 5.0, 2.0 / 5.0]]);
    assert_matrix_close(&inv, &expected, TOL);
}

#[test]
fn spl_tunggal() {
    // x + y = 3, x - y = 1  ->  x = 2, y = 1
    let a = matrix(&[&[1.0, 1.0], &[1.0, -1.0]]);
    match a.solve(&[3.0, 1.0]).unwrap() {
        Solution::Unique(x) => {
            assert!(approx_eq(x[0], 2.0, TOL));
            assert!(approx_eq(x[1], 1.0, TOL));
        }
        other => panic!("harusnya Unique, dapat {other:?}"),
    }
}

#[test]
fn spl_tak_hingga_dengan_basis_ruang_nol() {
    // x + y + z = 1 dan 2x + 2y + 2z = 2 (persamaan kedua kelipatan pertama).
    let a = matrix(&[&[1.0, 1.0, 1.0], &[2.0, 2.0, 2.0]]);
    match a.solve(&[1.0, 2.0]).unwrap() {
        Solution::Infinite {
            particular,
            null_basis,
        } => {
            assert_eq!(null_basis.len(), 2, "nullity harus 2");
            // particular memenuhi A·x = b.
            let left = a.mul_vec(&particular).unwrap();
            assert!(approx_eq(left[0], 1.0, TOL) && approx_eq(left[1], 2.0, TOL));
            // tiap vektor basis memenuhi A·v = 0.
            for v in &null_basis {
                for value in a.mul_vec(v).unwrap() {
                    assert!(value.abs() < TOL);
                }
            }
        }
        other => panic!("harusnya Infinite, dapat {other:?}"),
    }
}

#[test]
fn spl_tanpa_solusi() {
    let a = matrix(&[&[1.0, 1.0], &[1.0, 1.0]]);
    assert_eq!(a.solve(&[1.0, 2.0]).unwrap(), Solution::None);
}

#[test]
fn properti_invers_dan_determinan() {
    let mut rng = Rng::new(42);
    for _ in 0..25 {
        let a = diagonally_dominant(&mut rng, 3);
        let b = diagonally_dominant(&mut rng, 3);

        // A·A⁻¹ = I
        let identity = a.mul(&a.inverse().unwrap()).unwrap();
        assert_matrix_close(&identity, &Matrix::identity(3).unwrap(), TOL);

        // det(AB) = det(A)·det(B)
        let det_ab = a.mul(&b).unwrap().det().unwrap();
        let expected = a.det().unwrap() * b.det().unwrap();
        assert!(approx_eq(det_ab, expected, TOL), "{det_ab} vs {expected}");
    }
}

#[test]
fn properti_rank() {
    let mut rng = Rng::new(7);
    for _ in 0..25 {
        let a = random_matrix(&mut rng, 4, 3);
        assert!(a.rank() <= a.rows().min(a.cols()));
        assert_eq!(a.rank(), a.transpose().rank(), "rank(A) = rank(Aᵀ)");
    }
}

#[test]
fn teorema_rank_nullity() {
    let mut rng = Rng::new(99);
    for _ in 0..25 {
        let a = diagonally_dominant(&mut rng, 4);
        let b: Vec<f64> = (0..4).map(|_| rng.range(-2.0, 2.0)).collect();
        match a.solve(&b).unwrap() {
            Solution::Unique(x) => {
                let ax = a.mul_vec(&x).unwrap();
                for (left, right) in ax.iter().zip(&b) {
                    assert!(approx_eq(*left, *right, TOL));
                }
            }
            other => panic!("sistem didominasi diagonal harus Unique, dapat {other:?}"),
        }
    }

    // rank + nullity = n untuk matriks rank-deficient.
    let a = matrix(&[&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]]);
    match a.solve(&[1.0, 2.0]).unwrap() {
        Solution::Infinite { null_basis, .. } => {
            assert_eq!(a.rank() + null_basis.len(), a.cols());
        }
        other => panic!("harusnya Infinite, dapat {other:?}"),
    }
}

#[test]
fn rref_memberi_kolom_pivot_dan_terereduksi() {
    let a = matrix(&[&[1.0, 2.0, 3.0], &[2.0, 4.0, 7.0]]);
    let (rref, pivots) = a.rref();
    assert_eq!(pivots, vec![0, 2]);
    // Tiap kolom pivot berisi satu 1 dan sisanya 0.
    for &p in &pivots {
        let ones = (0..rref.rows())
            .filter(|&r| approx_eq(rref[(r, p)], 1.0, TOL))
            .count();
        let zeros = (0..rref.rows())
            .filter(|&r| rref[(r, p)].abs() < TOL)
            .count();
        assert_eq!(ones, 1);
        assert_eq!(zeros, rref.rows() - 1);
    }
}

#[test]
fn kasus_tepi() {
    // Singular: det benar 0, invers Err(Singular).
    let singular = matrix(&[&[1.0, 2.0], &[2.0, 4.0]]);
    assert!(approx_eq(singular.det().unwrap(), 0.0, TOL));
    assert_eq!(singular.inverse().unwrap_err(), LinalgError::Singular);

    // Tidak persegi.
    let rect = matrix(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]);
    assert_eq!(rect.det().unwrap_err(), LinalgError::NotSquare);
    assert_eq!(rect.inverse().unwrap_err(), LinalgError::NotSquare);

    // Dimensi tidak cocok.
    let v_salah = matrix(&[&[1.0, 0.0]]).mul_vec(&[1.0, 2.0, 3.0]);
    assert_eq!(v_salah.unwrap_err(), LinalgError::DimensionMismatch);
    assert_eq!(
        matrix(&[&[1.0, 2.0]])
            .mul(&matrix(&[&[1.0, 2.0]]))
            .unwrap_err(),
        LinalgError::DimensionMismatch
    );
    assert_eq!(
        matrix(&[&[1.0, 2.0]])
            .add(&matrix(&[&[1.0], &[2.0]]))
            .unwrap_err(),
        LinalgError::DimensionMismatch
    );

    // Matriks kosong.
    assert_eq!(Matrix::new(0, 2, vec![]).unwrap_err(), LinalgError::Empty);
    assert_eq!(Matrix::from_rows(&[]).unwrap_err(), LinalgError::Empty);
    assert_eq!(
        Matrix::new(2, 2, vec![1.0, 2.0]).unwrap_err(),
        LinalgError::DimensionMismatch
    );
}
