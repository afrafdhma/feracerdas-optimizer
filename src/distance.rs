use crate::Location;

pub fn km(a: Location, b: Location) -> f64 {
    let dlat = (b.latitude - a.latitude).to_radians();
    let dlon = (b.longitude - a.longitude).to_radians();
    let h = (dlat / 2.).sin().powi(2)
        + a.latitude.to_radians().cos() * b.latitude.to_radians().cos() * (dlon / 2.).sin().powi(2);
    12742.0 * h.clamp(0., 1.).sqrt().asin()
}
pub fn matrix(points: &[Location]) -> Result<Vec<Vec<f64>>, &'static str> {
    if points.iter().any(|p| !p.is_valid()) {
        return Err("koordinat tidak valid");
    }
    Ok(points
        .iter()
        .map(|&a| points.iter().map(|&b| km(a, b)).collect())
        .collect())
}
#[test]
fn equator_degree() {
    let a = Location {
        latitude: 0.,
        longitude: 0.,
    };
    let b = Location { longitude: 1., ..a };
    let m = matrix(&[a, b]).unwrap();
    assert!((m[0][1] - 111.195).abs() < 0.001);
    assert_eq!(m[0][1], m[1][0]);
    assert_eq!(m[1][1], 0.);
}
