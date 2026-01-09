use crate::geometry::Helix;
use crate::constants::{ME, C, HBAR, E};

pub struct PhysicalSht;

impl PhysicalSht {
    /// Maps SHT Gravitational Energy to physical energy (Joules)
    /// Principle: Energy ~ Bending Stress scaled by metric power s
    pub fn compute_physical_energy(helix: &Helix, s: f64) -> f64 {
        let mut energy_sum = 0.0;
        let n = helix.points.len() as f64;

        for p in &helix.points {
            let dist = (p.x*p.x + p.y*p.y + p.z*p.z).sqrt().max(1e-15);
            let term = p.kappa.powi(2) / dist.powf(2.5 - s);
            energy_sum += term;
        }

        let mean_stress = energy_sum / n;
        
        // Stabilizing Geometric Potential: R (Tension) + 1/R (Self-Repulsion)
        let r_u = helix.radius / crate::constants::COMPTON_LAMBDA;
        let p_u = helix.pitch / crate::constants::COMPTON_LAMBDA;
        let potential = 0.1 * (r_u + 1.0/r_u.max(0.1) + p_u);

        mean_stress + potential
    }

    /// Computes the CSHT (Complex Shape-Height Transform) for a helical cross-section
    pub fn compute_csht(helix: &Helix, theta: f64) -> (f64, (f64, f64)) {
        // Star-shaped radial height R(theta) for the helix intersection
        // In the z=0 plane, the helix intersects the line at angle theta
        // x = R cos(t), y = R sin(t) => t = theta
        // So R(theta) is constant = helix.radius
        let r_theta = helix.radius;
        
        // SHT Area: Integral( r dr ) from 0 to R(theta)
        let area = r_theta.powi(2) / 2.0;
        
        // SHT Complex Moment: Integral( r e^itheta dr )
        let moment_re = (r_theta.powi(2) / 2.0) * theta.cos();
        let moment_im = (r_theta.powi(2) / 2.0) * theta.sin();
        
        (area, (moment_re, moment_im))
    }

    /// Computes Magnetic Moment using the SHT Area-Moment principle
    pub fn compute_magnetic_moment(helix: &Helix) -> f64 {
        // Physical Moment: Area x Current
        // Using SHT: mu ~ Integral( r^2 dtheta )
        let area = std::f64::consts::PI * helix.radius.powi(2);
        let eff_radius = (helix.radius.powi(2) + helix.pitch.powi(2)).sqrt();
        let freq = C / (2.0 * std::f64::consts::PI * eff_radius);
        let current = E * freq;
        current * area
    }

    /// Computes Spin Angular Momentum (S)
    pub fn compute_spin(helix: &Helix) -> f64 {
        let v_perp = C * (helix.radius / (helix.radius.powi(2) + helix.pitch.powi(2)).sqrt());
        ME * v_perp * helix.radius
    }

    /// Computes the effective g-factor: g = mu / (e/2m * S)
    pub fn compute_g_factor(helix: &Helix) -> f64 {
        let mu = Self::compute_magnetic_moment(helix);
        let s = Self::compute_spin(helix);
        let mu_spin_ratio = E / (2.0 * ME);
        
        mu / (mu_spin_ratio * s)
    }
}
