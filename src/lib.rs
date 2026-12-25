/// Geographic location in decimal degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

impl Location {
    pub fn is_valid(self) -> bool {
        (-90.0..=90.0).contains(&self.latitude) && (-180.0..=180.0).contains(&self.longitude)
    }
}

#[test]
fn rejects_invalid_coordinates() {
    assert!(!Location {
        latitude: 95.0,
        longitude: 0.0
    }
    .is_valid());
}
pub mod distance;
pub mod improve;
pub mod routing;
