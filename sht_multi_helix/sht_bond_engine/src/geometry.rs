use crate::constants::COMPTON_LAMBDA;

#[derive(Clone)]
pub struct HelixPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub kappa: f64, // local curvature
}

pub struct Helix {
    pub center_x: f64,
    pub points: Vec<HelixPoint>,
}

impl Helix {
    pub fn new(radius_u: f64, pitch_u: f64, center_x: f64, steps: usize) -> Self {
        let r = radius_u * COMPTON_LAMBDA;
        let p = pitch_u * COMPTON_LAMBDA;
        let t_max = 2.0 * std::f64::consts::PI;
        
        let mut points = Vec::new();
        for i in 0..steps {
            let t = (i as f64 / steps as f64) * t_max;
            points.push(HelixPoint {
                x: center_x + r * t.cos(),
                y: r * t.sin(),
                z: p * t,
                kappa: r / (r*r + p*p),
            });
        }
        Self { center_x, points }
    }
}
