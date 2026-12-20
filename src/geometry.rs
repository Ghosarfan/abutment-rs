pub struct AbutmentGeometry {
    pub total_height: f64,
    pub footing_thickness: f64,
    pub toe_width: f64,
    pub stem_width: f64,
    pub heel_width: f64,
    pub concrete_gamma: f64,
}

impl AbutmentGeometry {
    pub fn base_width(&self) -> f64 {
        self.toe_width + self.stem_width + self.heel_width
    }

    pub fn stem_height(&self) -> f64 {
        self.total_height - self.footing_thickness
    }
}