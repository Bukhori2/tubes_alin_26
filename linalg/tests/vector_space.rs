//! Tes ruang vektor umum: aksioma, kebebasan linear, koordinat, Gram-Schmidt,
//! dan proyeksi ortogonal pada `RVec<N>` dan `Poly<N>`.

use linalg::spaces::{Poly, RVec};
use linalg::vector_space::{
    coords_in_basis, gram_schmidt, is_independent, linear_combination, project_onto_span,
    span_rank, FiniteDim, InnerProduct, VectorSpace,
};
use linalg::LinalgError;

const TOL: f64 = 1e-6;

fn approx_slice(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < TOL)
}

/// Aksioma ruang vektor komutatif, asosiatif, identitas nol, dan distributif.
fn cek_aksioma<V: VectorSpace + PartialEq + std::fmt::Debug>(a: &V, b: &V, c: &V) {
    assert_eq!(a.add(b), b.add(a), "komutatif");
    assert_eq!(a.add(b).add(c), a.add(&b.add(c)), "asosiatif");
    assert_eq!(a.add(&a.zero_like()), *a, "identitas nol");
    assert_eq!(
        a.scale(2.0).add(&a.scale(3.0)),
        a.scale(5.0),
        "distributif skalar"
    );
}

#[test]
fn aksioma_ruang_vektor_rvec3() {
    let a = RVec([1.0, -2.0, 3.0]);
    let b = RVec([0.5, 4.0, -1.0]);
    let c = RVec([2.0, 2.0, 2.0]);
    cek_aksioma(&a, &b, &c);
}

#[test]
fn aksioma_ruang_vektor_poly3() {
    let a = Poly([1.0, -2.0, 3.0]);
    let b = Poly([0.5, 4.0, -1.0]);
    let c = Poly([2.0, 2.0, 2.0]);
    cek_aksioma(&a, &b, &c);
}

#[test]
fn hasil_kali_dalam_simetris_dan_positif() {
    let r1 = RVec([1.0, 2.0, 3.0]);
    let r2 = RVec([-1.0, 0.5, 2.0]);
    assert!((r1.inner(&r2) - r2.inner(&r1)).abs() < TOL);
    assert!(r1.inner(&r1) > 0.0);
    assert!((r1.norm() - 14.0f64.sqrt()).abs() < TOL);

    // Polinom: ⟨1, x²⟩ = ∫₋₁¹ x² dx = 2/3 dan ⟨x², x²⟩ = ∫₋₁¹ x⁴ dx = 2/5.
    let one = Poly([1.0, 0.0, 0.0]);
    let x2 = Poly([0.0, 0.0, 1.0]);
    assert!((one.inner(&x2) - 2.0 / 3.0).abs() < TOL);
    assert!((x2.inner(&x2) - 2.0 / 5.0).abs() < TOL);
}

#[test]
fn bebas_linear_dan_span_rank() {
    let independent = [
        RVec([1.0, 0.0, 0.0]),
        RVec([0.0, 1.0, 0.0]),
        RVec([0.0, 0.0, 1.0]),
    ];
    assert!(is_independent(&independent));
    assert_eq!(span_rank(&independent), 3);

    // v3 = v1 + 2·v2 sengaja dependen.
    let v1 = RVec([1.0, 0.0, 0.0]);
    let v2 = RVec([0.0, 1.0, 0.0]);
    let v3 = RVec([1.0, 2.0, 0.0]);
    let dependent = [v1, v2, v3];
    assert!(!is_independent(&dependent));
    assert_eq!(span_rank(&dependent), 2);

    // Sama untuk polinom.
    let polynomials = [
        Poly([1.0, 0.0, 0.0]),
        Poly([0.0, 1.0, 0.0]),
        Poly([1.0, 1.0, 0.0]),
    ];
    assert!(!is_independent(&polynomials));
    assert_eq!(span_rank(&polynomials), 2);
}

#[test]
fn koordinat_dalam_basis_bolak_balik() {
    let basis = [
        RVec([1.0, 1.0, 0.0]),
        RVec([1.0, 0.0, 1.0]),
        RVec([0.0, 1.0, 1.0]),
    ];
    let x = RVec([2.0, -1.0, 3.0]);
    let coords = coords_in_basis(&basis, &x).unwrap();
    let reconstructed = linear_combination(&coords, &basis).unwrap();
    assert!(approx_slice(&reconstructed.coords(), &x.coords()));

    // Basis dependen ditolak.
    let dependent = [
        RVec([1.0, 0.0, 0.0]),
        RVec([0.0, 1.0, 0.0]),
        RVec([1.0, 1.0, 0.0]),
    ];
    assert_eq!(
        coords_in_basis(&dependent, &x).unwrap_err(),
        LinalgError::DependentBasis
    );

    // x di luar span ditolak.
    let narrow = [RVec([1.0, 0.0, 0.0])];
    assert_eq!(
        coords_in_basis(&narrow, &RVec([0.0, 1.0, 0.0])).unwrap_err(),
        LinalgError::DependentBasis
    );
}

#[test]
fn kombinasi_linear_memvalidasi_dimensi() {
    assert_eq!(
        linear_combination::<RVec<2>>(&[1.0], &[]).unwrap_err(),
        LinalgError::Empty
    );
    assert_eq!(
        linear_combination(&[1.0, 2.0], &[RVec([1.0, 0.0])]).unwrap_err(),
        LinalgError::DimensionMismatch
    );
}

#[test]
fn gram_schmidt_ortonormal_rvec() {
    let input = [
        RVec([1.0, 1.0, 0.0]),
        RVec([1.0, 0.0, 1.0]),
        RVec([0.0, 1.0, 1.0]),
    ];
    let basis = gram_schmidt(&input).unwrap();
    assert_eq!(basis.len(), 3);
    for i in 0..basis.len() {
        for j in 0..basis.len() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!(
                (basis[i].inner(&basis[j]) - expected).abs() < TOL,
                "⟨e{i},e{j}⟩ harus {expected}"
            );
        }
    }
}

#[test]
fn gram_schmidt_poly_menghasilkan_legendre_ternormalisasi() {
    let one = Poly([1.0, 0.0, 0.0]);
    let x = Poly([0.0, 1.0, 0.0]);
    let x2 = Poly([0.0, 0.0, 1.0]);
    let basis = gram_schmidt(&[one, x, x2]).unwrap();
    for i in 0..basis.len() {
        for j in 0..basis.len() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!((basis[i].inner(&basis[j]) - expected).abs() < TOL);
        }
    }
    // (x² - 1/3) / √(8/45), koefisien utama positif.
    let expected = [
        -1.0 / 3.0 / (8.0f64 / 45.0).sqrt(),
        0.0,
        1.0 / (8.0f64 / 45.0).sqrt(),
    ];
    assert!(approx_slice(&basis[2].coords(), &expected));

    // Himpunan dependen ditolak.
    assert_eq!(
        gram_schmidt(&[Poly([1.0, 0.0, 0.0]), Poly([1.0, 0.0, 0.0])]).unwrap_err(),
        LinalgError::DependentBasis
    );
}

#[test]
fn proyeksi_ortogonal_ke_span() {
    // Proyeksi x² ke span{1, x} = 1/3.
    let basis = [Poly([1.0, 0.0, 0.0]), Poly([0.0, 1.0, 0.0])];
    let x2 = Poly([0.0, 0.0, 1.0]);
    let projection = project_onto_span(&basis, &x2).unwrap();
    assert!(approx_slice(&projection.coords(), &[1.0 / 3.0, 0.0, 0.0]));

    // Residual ortogonal terhadap tiap vektor basis.
    let residual = x2.add(&projection.scale(-1.0));
    for b in &basis {
        assert!(residual.inner(b).abs() < TOL);
    }

    // Vektor yang sudah di span diproyeksikan ke dirinya sendiri.
    let in_span = Poly([2.0, -1.0, 0.0]);
    let self_projection = project_onto_span(&basis, &in_span).unwrap();
    assert!(approx_slice(&self_projection.coords(), &in_span.coords()));

    // Basis dependen: bagian bebas linear tetap dipakai.
    let redundant = [
        RVec([1.0, 0.0, 0.0]),
        RVec([0.0, 1.0, 0.0]),
        RVec([1.0, 1.0, 0.0]),
    ];
    let projected = project_onto_span(&redundant, &RVec([1.0, 2.0, 3.0])).unwrap();
    assert!(approx_slice(&projected.coords(), &[1.0, 2.0, 0.0]));
}
