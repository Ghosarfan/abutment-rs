pub struct Soil {
    pub gamma: f64,
    pub phi_deg: f64,
    pub delta_deg: f64,
}

impl Soil {
    pub fn rankine_ka(&self) -> f64 {
        let phi_rad = self.phi_deg.to_radians();
        (std::f64::consts::FRAC_PI_4 - phi_rad / 2.0).tan().powi(2)
    }

    pub fn friction_coeff(&self) -> f64 {
        self.delta_deg.to_radians().tan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rankine_ka_30_deg() {
        let soil = Soil { gamma: 18.0, phi_deg: 30.0, delta_deg: 20.0 };
        assert!((soil.rankine_ka() - 1.0 / 3.0).abs() < 1e-6);
    }
}