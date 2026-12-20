mod geometry;
mod soil;
mod stability;

use geometry::AbutmentGeometry;
use soil::Soil;

fn main() {
    let soil = Soil { gamma: 18.0, phi_deg: 30.0, delta_deg: 20.0 };
    let geo = AbutmentGeometry {
        total_height: 5.0,
        footing_thickness: 1.0,
        toe_width: 0.8,
        stem_width: 1.2,
        heel_width: 2.0,
        concrete_gamma: 24.0,
    };

    let res = stability::analyze(&geo, &soil);
    let b_sixth = geo.base_width() / 6.0;

    let status_guling = if res.sf_overturning >= 2.0 { "AMAN" } else { "PERLU CEK" };
    let status_geser = if res.sf_sliding >= 1.5 { "AMAN" } else { "PERLU CEK" };
    let status_e = if res.in_middle_third { "AMAN" } else { "PERLU CEK" };

    println!("=== Laporan Analisis Abutment v0.1 ===");
    println!("Lebar dasar B        : {:.2} m (B/6 = {:.2} m)", geo.base_width(), b_sixth);
    println!("Koefisien Rankine Ka : {:.4}", soil.rankine_ka());
    println!("Gaya aktif Pa        : {:.2} kN/m", res.active_pressure);
    println!("Total vertikal (V)   : {:.2} kN/m", res.total_vertical);
    println!("Momen penahan (Mr)   : {:.2} kN.m/m", res.resisting_moment);
    println!("Momen guling (Mo)    : {:.2} kN.m/m", res.overturning_moment);
    println!("SF Guling (>= 2.0)   : {:.2} [{}]", res.sf_overturning, status_guling);
    println!("SF Geser  (>= 1.5)   : {:.2} [{}]", res.sf_sliding, status_geser);
    println!("Eksentrisitas (e)    : {:.3} m [{}]", res.eccentricity, status_e);
    println!("Tegangan dasar maks  : {:.2} kPa", res.q_max);
    println!("Tegangan dasar min   : {:.2} kPa", res.q_min);
}