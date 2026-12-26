use super::*;

const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The camera of the warm light sees XYZ, and that of the cool light has a weaker blue.
fn lights() -> [Light; 2] {
    let mut cool = IDENTITY;
    cool[2][2] = 0.5;
    [(2856.0, IDENTITY), (6504.0, cool)].map(|(temperature_k, to_camera)| Light {
        temperature_k,
        to_camera,
        forward: IDENTITY,
    })
}

#[test]
fn finds_the_temperature_of_both_lights() {
    // XYZ of the standard illuminants A and D65, as each camera sees them.
    let warm = temperature([1.09850, 1.0, 0.35585], &lights()).unwrap();
    let cool = temperature([0.95047, 1.0, 1.08883 * 0.5], &lights()).unwrap();
    assert!((warm - 2856.0).abs() < 10.0, "{warm}");
    assert!((cool - 6504.0).abs() < 10.0, "{cool}");
}

#[test]
fn a_matrix_without_an_inverse_gives_no_temperature() {
    let broken = lights().map(|it| Light {
        to_camera: [[0.0; 3]; 3],
        ..it
    });
    assert_eq!(temperature([1.0; 3], &broken), None);
}

#[test]
fn a_matrix_times_its_inverse_changes_nothing() {
    let matrix = [[0.9, -0.3, 0.1], [-0.4, 1.2, 0.2], [0.05, -0.2, 0.7]];
    let result = product(&matrix, &inverse(&matrix).unwrap());
    for (row, expected) in result.iter().zip(&IDENTITY) {
        for (a, b) in row.iter().zip(expected) {
            assert!((a - b).abs() < 1e-12, "{result:?}");
        }
    }
}
