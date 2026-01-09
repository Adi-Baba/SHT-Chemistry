use std::f64;

/// Represents a Cubic equation: ax^3 + bx^2 + cx + d = 0
struct Cubic {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

impl Cubic {
    fn new(a: f64, b: f64, c: f64, d: f64) -> Self {
        Cubic { a, b, c, d }
    }

    /// Evaluates the cubic at x
    fn eval(&self, x: f64) -> f64 {
        ((self.a * x + self.b) * x + self.c) * x + self.d
    }

    /// Analytical derivative (for finding extrema and Newton probing)
    fn deriv(&self, x: f64) -> f64 {
        (3.0 * self.a * x + 2.0 * self.b) * x + self.c
    }

    /// Finds real roots of f(x) = h using Cardano's formula or numerical probing.
    /// Returns a list of real roots sorted.
    fn find_roots_at_height(&self, h: f64) -> Vec<f64> {
        let a = self.a;
        let b = self.b;
        let c = self.c;
        let _d_prime = self.d - h;

        let mut crit_points = Vec::new();
        if a.abs() < 1e-12 {
            if b.abs() > 1e-12 {
                crit_points.push(-c / (2.0 * b));
            }
        } else {
            let disc = 4.0 * b * b - 12.0 * a * c;
            if disc >= 0.0 {
                let sqrt_disc = disc.sqrt();
                crit_points.push((-2.0 * b - sqrt_disc) / (6.0 * a));
                crit_points.push((-2.0 * b + sqrt_disc) / (6.0 * a));
                crit_points.sort_by(|x, y| x.partial_cmp(y).unwrap());
            }
        }
        crit_points.sort_by(|x, y| x.partial_cmp(y).unwrap());
        crit_points.dedup_by(|a, b| (*a - *b).abs() < 1e-7);

        let mut bounds = Vec::new();
        bounds.push(-100.0); 
        for &p in &crit_points {
            bounds.push(p);
        }
        bounds.push(100.0);

        let mut roots = Vec::new();

        for i in 0..bounds.len() - 1 {
            let mut x_low = bounds[i];
            let mut x_high = bounds[i+1];
            
            let f_low = self.eval(x_low) - h;
            let f_high = self.eval(x_high) - h;

            if f_low.abs() < 1e-10 { roots.push(x_low); continue; }
            if f_high.abs() < 1e-10 { roots.push(x_high); continue; }

            if f_low.signum() != f_high.signum() {
                for _ in 0..20 {
                    let mid = (x_low + x_high) / 2.0;
                    if (self.eval(mid) - h).signum() == f_low.signum() {
                        x_low = mid;
                    } else {
                        x_high = mid;
                    }
                }
                
                let mut x = (x_low + x_high) / 2.0;
                for _ in 0..5 {
                    let f = self.eval(x) - h;
                    let df = self.deriv(x);
                    if df.abs() < 1e-9 { break; }
                    x -= f / df;
                }
                roots.push(x);
            }
        }
        roots.sort_by(|x, y| x.partial_cmp(y).unwrap());
        roots.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        roots
    }

    /// Measures SHT Data (Area and Moment) for ALL bounded caps at height h
    fn sht_data_analytical(&self, h: f64) -> Vec<(f64, f64)> {
        let roots = self.find_roots_at_height(h);
        let mut caps = Vec::new();

        if roots.len() < 2 {
            return caps;
        }

        for i in 0..roots.len() - 1 {
            let lower = roots[i];
            let upper = roots[i+1];
            let width = upper - lower;
            if width.abs() < 1e-8 { continue; }

            let steps = 1000;
            let dx = width / (steps as f64);
            let mut area = 0.0;
            let mut moment = 0.0;

            for j in 0..steps {
                let x_left = lower + (j as f64) * dx;
                let x_right = x_left + dx;
                let x_mid = (x_left + x_right) / 2.0;

                let f_l = (h - self.eval(x_left)).abs();
                let f_m = (h - self.eval(x_mid)).abs();
                let f_r = (h - self.eval(x_right)).abs();

                area += (dx / 6.0) * (f_l + 4.0 * f_m + f_r);
                moment += (dx / 6.0) * (x_left * f_l + 4.0 * x_mid * f_m + x_right * f_r);
            }
            caps.push((area, moment));
        }
        caps
    }
}

struct ShtSolver;

impl ShtSolver {
    /// Solves for ALL roots and their physical properties (tangent, curvature)
    fn solve_with_physics(c: f64, oracle: &dyn Fn(f64) -> Vec<(f64, f64)>) -> Vec<RootPhysics> {
        let delta = 1e-4; // Delta for numerical stability of derivatives
        
        let caps_c = oracle(c);
        let caps_m1 = oracle(c - delta);
        let caps_p1 = oracle(c + delta);
        let caps_m2 = oracle(c - 2.0 * delta);
        let caps_p2 = oracle(c + 2.0 * delta);

        let mut physics_results = Vec::new();

        for &(a_c, m_c) in &caps_c {
            let center_c = m_c / a_c;
            
            let find_sib = |target_center: f64, caps: &Vec<(f64, f64)>| -> Option<(f64, f64)> {
                caps.iter().min_by(|&&c1, &&c2| {
                    (target_center - c1.1/c1.0).abs().partial_cmp(&(target_center - c2.1/c2.0).abs()).unwrap()
                }).copied()
            };

            let sib_m1 = find_sib(center_c, &caps_m1);
            let sib_p1 = find_sib(center_c, &caps_p1);
            let sib_m2 = find_sib(center_c, &caps_m2);
            let sib_p2 = find_sib(center_c, &caps_p2);

            if let (Some((a_m1, m_m1)), Some((a_p1, m_p1)), Some((a_m2, m_m2)), Some((a_p2, m_p2))) = (sib_m1, sib_p1, sib_m2, sib_p2) {
                
                // --- 1. Root Locations (1st Order) ---
                let da: f64 = (a_p1 - a_m1) / (2.0 * delta);
                let dm: f64 = (m_p1 - m_m1) / (2.0 * delta);
                let width = da.abs();
                let center = dm / da;
                let r1 = center - width / 2.0;
                let r2 = center + width / 2.0;

                // --- 2. Slopes (2nd Order) ---
                let d2a = (a_p1 - 2.0 * a_c + a_m1) / (delta * delta);
                let d2m = (m_p1 - 2.0 * m_c + m_m1) / (delta * delta);

                let slope_l = da / (d2m - r2 * d2a);
                let slope_r = da / (d2m - r1 * d2a);

                // --- 3. Curvature (3rd Order Equivalent) ---
                let get_slopes = |a_prev: f64, m_prev: f64, a_curr: f64, m_curr: f64, a_next: f64, m_next: f64| -> (f64, f64) {
                    let da_l = (a_next - a_prev) / (2.0 * delta);
                    let dm_l = (m_next - m_prev) / (2.0 * delta);
                    let d2a_l = (a_next - 2.0 * a_curr + a_prev) / (delta * delta);
                    let d2m_l = (m_next - 2.0 * m_curr + m_prev) / (delta * delta);
                    let w = da_l.abs();
                    let ct = dm_l/da_l;
                    (da_l / (d2m_l - (ct + w/2.0) * d2a_l), da_l / (d2m_l - (ct - w/2.0) * d2a_l))
                };

                let (sl_m, sr_m) = get_slopes(a_m2, m_m2, a_m1, m_m1, a_c, m_c);
                let (sl_p, sr_p) = get_slopes(a_c, m_c, a_p1, m_p1, a_p2, m_p2);

                let f2_l = slope_l * (sl_p - sl_m) / (2.0 * delta);
                let f2_r = slope_r * (sr_p - sr_m) / (2.0 * delta);

                physics_results.push(RootPhysics {
                    root: r1,
                    slope: slope_l,
                    curvature: f2_l / (1.0 + slope_l*slope_l).powf(1.5),
                });
                physics_results.push(RootPhysics {
                    root: r2,
                    slope: slope_r,
                    curvature: f2_r / (1.0 + slope_r*slope_r).powf(1.5),
                });
            }
        }

        physics_results.sort_by(|x, y| x.root.partial_cmp(&y.root).unwrap());
        physics_results.dedup_by(|a, b| (a.root - b.root).abs() < 1e-4);
        physics_results
    }
}

#[derive(Debug)]
struct RootPhysics {
    root: f64,
    slope: f64,
    curvature: f64,
}

fn main() {
    println!("--- SHT Physics-Enabled Solver ---");
    println!("Recovering Roots, Tangents, and Curvature from Geometric Slices.\n");

    // f(x) = x^3 - x. Roots: -1, 0, 1.
    // f' = 3x^2 - 1. f'' = 6x.
    let cubic = Cubic::new(1.0, 0.0, -1.0, 0.0);
    
    println!("Equation: x^3 - x = 0");
    let oracle = |h: f64| cubic.sht_data_analytical(h);
    let results = ShtSolver::solve_with_physics(0.0001, &oracle); // Use slight offset from h=0 to avoid cap overlap issues
    
    for res in results {
        println!("Root: {:.4}", res.root);
        println!("  Recovered Slope:     {:.4}", res.slope);
        let true_s = cubic.deriv(res.root);
        println!("  Analytical Truth:    {:.4}", true_s);
        println!("  Recovered Curvature: {:.6}", res.curvature);
        
        let true_f2 = 6.0 * cubic.a * res.root + 2.0 * cubic.b;
        let true_k = true_f2 / (1.0 + true_s * true_s).powf(1.5);
        println!("  Analytical Truth:    {:.6}", true_k);
        println!();
    }
}
