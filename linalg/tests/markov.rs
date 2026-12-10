//! Tes rantai Markov dan rantai penyerap.

use linalg::{approx_eq, AbsorbingChain, LinalgError, MarkovChain, Matrix};

const TOL: f64 = 1e-6;

fn matrix(rows: &[&[f64]]) -> Matrix {
    let rows: Vec<Vec<f64>> = rows.iter().map(|r| r.to_vec()).collect();
    Matrix::from_rows(&rows).expect("contoh valid")
}

#[test]
fn matriks_bukan_stokastik_ditolak() {
    // Baris tidak berjumlah 1.
    assert_eq!(
        MarkovChain::new(matrix(&[&[0.5, 0.4], &[0.5, 0.5]])).unwrap_err(),
        LinalgError::NotStochastic
    );
    // Entri negatif.
    assert_eq!(
        MarkovChain::new(matrix(&[&[1.5, -0.5], &[0.0, 1.0]])).unwrap_err(),
        LinalgError::NotStochastic
    );
    // Tidak persegi.
    assert_eq!(
        MarkovChain::new(matrix(&[&[0.5, 0.5]])).unwrap_err(),
        LinalgError::NotSquare
    );
}

#[test]
fn distribusi_stasioner_memenuhi_pi_p_dan_jumlah_satu() {
    let chain = MarkovChain::new(matrix(&[
        &[0.7, 0.2, 0.1],
        &[0.2, 0.6, 0.2],
        &[0.1, 0.3, 0.6],
    ]))
    .unwrap();
    let pi = chain.stationary().unwrap();
    let after = chain.step(&pi).unwrap();
    for (a, b) in pi.iter().zip(&after) {
        assert!(approx_eq(*a, *b, TOL), "π·P harus sama dengan π");
    }
    let sum: f64 = pi.iter().sum();
    assert!(approx_eq(sum, 1.0, TOL));
}

#[test]
fn metode_langsung_sama_dengan_iterasi_pangkat() {
    let chain = MarkovChain::new(matrix(&[&[0.8, 0.2], &[0.3, 0.7]])).unwrap();
    let direct = chain.stationary().unwrap();
    let power = chain.stationary_power(1e-12, 10_000).unwrap();
    for (a, b) in direct.iter().zip(&power) {
        assert!(approx_eq(*a, *b, TOL));
    }
}

#[test]
fn rantai_periodik() {
    let chain = MarkovChain::new(matrix(&[&[0.0, 1.0], &[1.0, 0.0]])).unwrap();
    // Metode langsung tetap memberi distribusi stasioner unik.
    let pi = chain.stationary().unwrap();
    assert!(approx_eq(pi[0], 0.5, TOL) && approx_eq(pi[1], 0.5, TOL));

    // Catatan penyimpangan dari dokumen: untuk rantai 2-siklus doubly
    // stochastic ini, iterasi pangkat dari distribusi SERAGAM justru langsung
    // stasioner (selisih 0), sehingga Err(NoConvergence) tidak mungkin muncul.
    assert!(chain.stationary_power(1e-12, 1000).is_ok());

    // Rantai periodik 2 dengan siklus eksak dari distribusi seragam:
    // x0 seragam -> x1 -> x2 = x0, selisih L1 tidak pernah mengecil.
    let periodic = MarkovChain::new(matrix(&[
        &[0.0, 0.0, 1.0],
        &[0.0, 0.0, 1.0],
        &[0.5, 0.5, 0.0],
    ]))
    .unwrap();
    assert_eq!(
        periodic.stationary_power(1e-12, 1000).unwrap_err(),
        LinalgError::NoConvergence
    );
}

#[test]
fn stasioner_tidak_tunggal_ditolak() {
    // Dua state penyerap: distribusi stasioner tidak unik.
    let chain = MarkovChain::new(matrix(&[&[1.0, 0.0], &[0.0, 1.0]])).unwrap();
    assert_eq!(
        chain.stationary().unwrap_err(),
        LinalgError::NoUniqueStationary
    );
}

#[test]
fn gamblers_ruin_empat_state() {
    let chain = AbsorbingChain::new(matrix(&[
        &[1.0, 0.0, 0.0, 0.0],
        &[0.5, 0.0, 0.5, 0.0],
        &[0.0, 0.5, 0.0, 0.5],
        &[0.0, 0.0, 0.0, 1.0],
    ]))
    .unwrap();
    assert_eq!(chain.transient(), &[1, 2]);
    assert_eq!(chain.absorbing(), &[0, 3]);

    let b = chain.absorption_probs().unwrap();
    // Dari state 1: serap di 3 = 1/3; dari state 2: serap di 3 = 2/3.
    assert!(approx_eq(b[(0, 1)], 1.0 / 3.0, TOL));
    assert!(approx_eq(b[(1, 1)], 2.0 / 3.0, TOL));

    let steps = chain.expected_steps().unwrap();
    assert!(approx_eq(steps[0], 2.0, TOL));
    assert!(approx_eq(steps[1], 2.0, TOL));

    // Tiap baris B berjumlah 1.
    for r in 0..b.rows() {
        let sum: f64 = (0..b.cols()).map(|c| b[(r, c)]).sum();
        assert!(approx_eq(sum, 1.0, TOL));
    }
}

#[test]
fn rantai_penyerap_tidak_valid_ditolak() {
    // Tanpa state penyerap.
    assert_eq!(
        AbsorbingChain::new(matrix(&[&[0.0, 1.0], &[1.0, 0.0]])).unwrap_err(),
        LinalgError::NoAbsorbingState
    );
    // State transien terjebak dalam kelas tertutup {1,2}: (I - Q) singular.
    let trapped = matrix(&[&[1.0, 0.0, 0.0], &[0.0, 0.0, 1.0], &[0.0, 1.0, 0.0]]);
    assert!(AbsorbingChain::new(trapped).is_err());
}
