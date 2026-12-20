use crate::geometry::AbutmentGeometry;
use crate::soil::Soil;

pub struct StabilityResult {
    pub total_vertical: f64,
    pub active_pressure: f64,
    pub resisting_moment: f64,
    pub overturning_moment: f64,
    pub sf_overturning: f64,
    pub sf_sliding: f64,
    pub eccentricity: f64,
    pub q_max: f64,
    pub q_min: f64,
    pub in_middle_third: bool,
}

pub fn analyze(geo: &AbutmentGeometry, soil: &Soil) -> StabilityResult {
    let b = geo.base_width();
    let h = geo.total_height;
    let hs = geo.stem_height();

    let w_footing = b * geo.footing_thickness * geo.concrete_gamma;
    let w_stem = geo.stem_width * hs * geo.concrete_gamma;
    let w_soil = geo.heel_width * hs * soil.gamma;

    let total_vertical = w_footing + w_stem + w_soil;
    let resisting_moment = w_footing * (b / 2.0)
        + w_stem * (geo.toe_width + geo.stem_width / 2.0)
        + w_soil * (geo.toe_width + geo.stem_width + geo.heel_width / 2.0);

    let ka = soil.rankine_ka();
    let active_pressure = 0.5 * soil.gamma * ka * h.powi(2);
    let overturning_moment = active_pressure * (h / 3.0);

    let sf_overturning = resisting_moment / overturning_moment;
    let sf_sliding = (total_vertical * soil.friction_coeff()) / active_pressure;

    let x_resultant = (resisting_moment - overturning_moment) / total_vertical;
    let eccentricity = (b / 2.0) - x_resultant;
    let in_middle_third = eccentricity.abs() <= b / 6.0;

    let q_avg = total_vertical / b;
    let e_factor = 6.0 * eccentricity.abs() / b;
    let q_max = q_avg * (1.0 + e_factor);
    let q_min = q_avg * (1.0 - e_factor);

    StabilityResult {
        total_vertical,
        active_pressure,
        resisting_moment,
        overturning_moment,
        sf_overturning,
        sf_sliding,
        eccentricity,
        q_max,
        q_min,
        in_middle_third,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_abutment_analysis() {
        let soil = Soil { gamma: 18.0, phi_deg: 30.0, delta_deg: 20.0 };
        let geo = AbutmentGeometry {
            total_height: 5.0,
            footing_thickness: 1.0,
            toe_width: 0.8,
            stem_width: 1.2,
            heel_width: 2.0,
            concrete_gamma: 24.0,
        };
        let res = analyze(&geo, &soil);

        assert!((res.active_pressure - 75.0).abs() < 1e-6);
        assert!((res.total_vertical - 355.2).abs() < 1e-6);
        assert!((res.resisting_moment - 785.28).abs() < 1e-6);
        assert!((res.overturning_moment - 125.0).abs() < 1e-6);
        assert!((res.sf_overturning - 6.28224).abs() < 1e-4);
        assert!((res.sf_sliding - 1.72376).abs() < 1e-4);
        assert!((res.eccentricity - 0.1411).abs() < 1e-3);
        assert!((res.q_max - 107.595).abs() < 1e-2);
        assert!((res.q_min - 70.005).abs() < 1e-2);
        assert!(res.in_middle_third);
    }
}