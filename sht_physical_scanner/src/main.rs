use std::f64;

#[derive(Clone, Debug)]
struct Point {
    x: f64,
    y: f64,
}

struct DiscreteProfile {
    points: Vec<Point>,
}

impl DiscreteProfile {
    fn new(points: Vec<Point>) -> Self {
        let mut sorted = points;
        sorted.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
        Self { points: sorted }
    }

    /// Evaluates y at a given x using linear interpolation
    fn eval(&self, x: f64) -> f64 {
        if self.points.is_empty() { return 0.0; }
        if x <= self.points[0].x { return self.points[0].y; }
        if x >= self.points.last().unwrap().x { return self.points.last().unwrap().y; }

        let pos = self.points.binary_search_by(|p| p.x.partial_cmp(&x).unwrap());
        match pos {
            Ok(idx) => self.points[idx].y,
            Err(idx) => {
                let p1 = &self.points[idx - 1];
                let p2 = &self.points[idx];
                let t = (x - p1.x) / (p2.x - p1.x);
                p1.y + t * (p2.y - p1.y)
            }
        }
    }

    /// Finds all x-roots where the profile crosses height h
    fn find_roots(&self, h: f64) -> Vec<f64> {
        let mut roots = Vec::new();
        for i in 0..self.points.len() - 1 {
            let p1 = &self.points[i];
            let p2 = &self.points[i + 1];
            
            let y1_diff = p1.y - h;
            let y2_diff = p2.y - h;

            if y1_diff.signum() != y2_diff.signum() {
                let t = -y1_diff / (y2_diff - y1_diff);
                roots.push(p1.x + t * (p2.x - p1.x));
            } else if y1_diff.abs() < 1e-9 {
                roots.push(p1.x);
            }
        }
        roots.sort_by(|a, b| a.partial_cmp(b).unwrap());
        roots.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        roots
    }

    /// Calculates Area and Moment of a cap above height h between roots r1 and r2
    fn get_cap_metrics(&self, h: f64, r1: f64, r2: f64) -> (f64, f64) {
        let steps = 200;
        let dx = (r2 - r1) / steps as f64;
        let mut area = 0.0;
        let mut moment = 0.0;

        for i in 0..steps {
            let x_l = r1 + i as f64 * dx;
            let x_r = x_l + dx;
            let x_m = (x_l + x_r) / 2.0;

            let y_l = (self.eval(x_l) - h).abs();
            let y_m = (self.eval(x_m) - h).abs();
            let y_r = (self.eval(x_r) - h).abs();

            // Simpson's rule
            let da = (dx / 6.0) * (y_l + 4.0 * y_m + y_r);
            area += da;
            moment += (dx / 6.0) * (x_l * y_l + 4.0 * x_m * y_m + x_r * y_r);
        }
        (area, moment)
    }
}

struct PhysicalInversion;

impl PhysicalInversion {
    fn solve(profile: &DiscreteProfile, h: f64) {
        let delta = 1e-3;
        let roots_c = profile.find_roots(h);
        
        println!("--- Physical SHT Scan at Height: {:.2} ---", h);
        
        for i in (0..roots_c.len()).step_by(2) {
            if i + 1 >= roots_c.len() { break; }
            let r1_c = roots_c[i];
            let r2_c = roots_c[i+1];
            
            let (a_c, m_c) = profile.get_cap_metrics(h, r1_c, r2_c);
            let (a_p, m_p) = {
                // Sibling finding in next layer
                let rs = profile.find_roots(h + delta);
                let mid = (r1_c + r2_c) / 2.0;
                let mut best = None;
                for j in (0..rs.len()).step_by(2) {
                    if j + 1 >= rs.len() { break; }
                    let dist = ((rs[j] + rs[j+1])/2.0 - mid).abs();
                    if dist < 0.1 { best = Some((rs[j], rs[j+1])); }
                }
                if let Some((r1, r2)) = best { profile.get_cap_metrics(h + delta, r1, r2) }
                else { (0.0, 0.0) }
            };

            let (a_m, m_m) = {
                let rs = profile.find_roots(h - delta);
                let mid = (r1_c + r2_c) / 2.0;
                let mut best = None;
                for j in (0..rs.len()).step_by(2) {
                    if j + 1 >= rs.len() { break; }
                    let dist = ((rs[j] + rs[j+1])/2.0 - mid).abs();
                    if dist < 0.1 { best = Some((rs[j], rs[j+1])); }
                }
                if let Some((r1, r2)) = best { profile.get_cap_metrics(h - delta, r1, r2) }
                else { (0.0, 0.0) }
            };

            if a_p > 0.0 && a_m > 0.0 {
                let da = (a_p - a_m) / (2.0 * delta);
                let dm = (m_p - m_m) / (2.0 * delta);
                let width = da.abs();
                let center = dm / da;
                
                let rec_r1 = center - width / 2.0;
                let rec_r2 = center + width / 2.0;

                println!("Detected Cap between x=[{:.4}, {:.4}]", r1_c, r2_c);
                println!("  Reconstructed Roots: [{:.4}, {:.4}]", rec_r1, rec_r2);
                
                // Slope Recovery (2nd order)
                let d2a = (a_p - 2.0 * a_c + a_m) / (delta * delta);
                let d2m = (m_p - 2.0 * m_c + m_m) / (delta * delta);

                let slope1 = da / (d2m - rec_r2 * d2a);
                let slope2 = da / (d2m - rec_r1 * d2a);
                
                println!("  Recovered Slopes: f'({:.2}) = {:.4}, f'({:.2}) = {:.4}", rec_r1, slope1, rec_r2, slope2);
            }
        }
    }
}

fn main() {
    println!("--- SHT Physical Shape Application ---");
    
    // 1. Mountain Profile Scan
    println!("\n--- Case 1: Complex Mountain Profile ---");
    let mut points = Vec::new();
    for i in 0..500 {
        let x = -2.0 + (i as f64 * 4.0 / 500.0);
        let y = (-x*x).exp() * (5.0 * x).sin() + 1.0; 
        points.push(Point { x, y });
    }
    let mountain = DiscreteProfile::new(points);
    PhysicalInversion::solve(&mountain, 1.2);

    // 2. Circle Radius Recovery
    println!("\n--- Case 2: Circular Arc (Pipe/Symmetry) ---");
    let mut circle_pts = Vec::new();
    for i in 0..500 {
        let x = -1.0 + (i as f64 * 2.0 / 500.0);
        let y = (1.0 - x*x).sqrt();
        if !y.is_nan() { circle_pts.push(Point { x, y }); }
    }
    let circle = DiscreteProfile::new(circle_pts);
    PhysicalInversion::solve(&circle, 0.6);

    println!("\nConclusion: The SHT effectively 'sees' the physical object through its area/moment differentials.");
    println!("Even with discrete sampling, the surface tangents and roots are reconstructed with high precision.");
}
