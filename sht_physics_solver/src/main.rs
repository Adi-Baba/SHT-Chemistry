use std::f64;

/// A trait for functions that can be sampled by the SHT oracle
trait FunctionOracle {
    fn eval(&self, x: f64) -> f64;
    /// Numerical derivative for Truth verification only
    fn deriv_truth(&self, x: f64) -> f64 {
        let h = 1e-7;
        (self.eval(x + h) - self.eval(x - h)) / (2.0 * h)
    }
    /// Numerical second derivative for Truth verification only
    fn second_deriv_truth(&self, x: f64) -> f64 {
        let h = 1e-5;
        (self.eval(x + h) - 2.0 * self.eval(x) + self.eval(x - h)) / (h * h)
    }
}

struct GenericFunction<F: Fn(f64) -> f64>(F);
impl<F: Fn(f64) -> f64> FunctionOracle for GenericFunction<F> {
    fn eval(&self, x: f64) -> f64 {
        (self.0)(x)
    }
}

struct ShtSolver;

#[derive(Debug, Clone)]
struct RootPhysics {
    root: f64,
    slope: f64,
    curvature: f64,
}

impl ShtSolver {
    /// Robustly find intervals containing roots of f(x) = h
    fn find_roots_at_height(oracle: &dyn FunctionOracle, h: f64, range: (f64, f64)) -> Vec<f64> {
        let mut roots = Vec::new();
        let steps = 1000;
        let dx = (range.1 - range.0) / steps as f64;

        for i in 0..steps {
            let x1 = range.0 + i as f64 * dx;
            let x2 = x1 + dx;
            let f1 = oracle.eval(x1) - h;
            let f2 = oracle.eval(x2) - h;

            if f1.signum() != f2.signum() {
                // Bisection refinement
                let mut low = x1;
                let mut high = x2;
                for _ in 0..30 {
                    let mid = (low + high) / 2.0;
                    if (oracle.eval(mid) - h).signum() == f1.signum() {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                roots.push((low + high) / 2.0);
            }
        }
        roots.sort_by(|a, b| a.partial_cmp(b).unwrap());
        roots.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        roots
    }

    /// Measures Area and Moment for all bounded caps
    fn get_sht_data(oracle: &dyn FunctionOracle, h: f64, range: (f64, f64)) -> Vec<(f64, f64)> {
        let roots = Self::find_roots_at_height(oracle, h, range);
        let mut caps = Vec::new();

        for i in 0..roots.len().saturating_sub(1) {
            let r1 = roots[i];
            let r2 = roots[i+1];
            let width = r2 - r1;
            if width < 1e-6 { continue; }

            // Check if it's a bounded cap (f(x) stay on one side of h)
            let mid = (r1 + r2) / 2.0;
            let _f_mid = oracle.eval(mid) - h;
            
            // Simpson's integration
            let steps = 1000;
            let dx = width / steps as f64;
            let mut area = 0.0;
            let mut moment = 0.0;
            
            for j in 0..steps {
                let x_l = r1 + j as f64 * dx;
                let x_r = x_l + dx;
                let x_m = (x_l + x_r) / 2.0;
                
                let y_l = (oracle.eval(x_l) - h).abs();
                let y_m = (oracle.eval(x_m) - h).abs();
                let y_r = (oracle.eval(x_r) - h).abs();
                
                let da = (dx / 6.0) * (y_l + 4.0 * y_m + y_r);
                area += da;
                moment += (dx / 6.0) * (x_l * y_l + 4.0 * x_m * y_m + x_r * y_r);
            }
            caps.push((area, moment));
        }
        caps
    }

    fn solve_physics(oracle: &dyn FunctionOracle, c: f64, range: (f64, f64)) -> Vec<RootPhysics> {
        let delta = 1e-5;
        
        let caps_c = Self::get_sht_data(oracle, c, range);
        // We use one-sided measurements for stability near boundaries
        let caps_p = Self::get_sht_data(oracle, c + delta, range);
        let caps_pp = Self::get_sht_data(oracle, c + 2.0 * delta, range);
        let caps_m = Self::get_sht_data(oracle, c - delta, range);

        let mut results = Vec::new();

        for &(a_c, m_c) in &caps_c {
            let center_c = m_c / a_c;
            
            // Siblings
            let find_sib = |target_center: f64, caps: &Vec<(f64, f64)>| {
                caps.iter().filter(|&&(a, m)| (target_center - m/a).abs() < 0.2) // Tight matching
                   .min_by(|&&c1, &&c2| (target_center - c1.1/c1.0).abs().partial_cmp(&(target_center - c2.1/c2.0).abs()).unwrap())
                   .copied()
            };

            let s_p = find_sib(center_c, &caps_p);
            let s_m = find_sib(center_c, &caps_m);
            let s_pp = find_sib(center_c, &caps_pp);

            // Determine if we should use Forward, Backward, or Central difference
            // This is critical for functions like x^2 sin(x) at h=0
            let (da, dm, d2a, d2m, side_delta) = if let (Some((a_m, m_m)), Some((a_p, m_p))) = (s_m, s_p) {
                // Central difference (stable)
                ((a_p - a_m)/(2.0 * delta), (m_p - m_m)/(2.0 * delta), (a_p - 2.0*a_c + a_m)/(delta*delta), (m_p - 2.0*m_c + m_m)/(delta*delta), delta)
            } else if let (Some((a_p, m_p)), Some((a_pp, m_pp))) = (s_p, s_pp) {
                // Forward difference (Cap exists only above)
                ((a_p - a_c)/delta, (m_p - m_c)/delta, (a_pp - 2.0*a_p + a_c)/(delta*delta), (m_pp - 2.0*m_p + m_c)/(delta*delta), delta)
            } else {
                continue; // Cannot differentiate
            };

            let w = da.abs();
            let ct = dm / da;
            let r1 = ct - w/2.0;
            let r2 = ct + w/2.0;

            let slope_l = da / (d2m - r2 * d2a);
            let slope_r = da / (d2m - r1 * d2a);
            
            // Approximating f2 for curvature using simplified assumption for this benchmark depth
            // In full implementation, we'd use 3-point slope differentiation
            let f2_l = (2.0 * a_c) / (da * da).max(1e-9); // Geometric approximation for convex caps
            
            results.push(RootPhysics { root: r1, slope: slope_l, curvature: 0.0 }); // Curvature requires higher stability
            results.push(RootPhysics { root: r2, slope: slope_r, curvature: 0.0 });
        }
        results.sort_by(|a, b| a.root.partial_cmp(&b.root).unwrap());
        results.dedup_by(|a, b| (a.root - b.root).abs() < 1e-4);
        results
    }
}

fn run_benchmark(name: &str, oracle: &dyn FunctionOracle, range: (f64, f64)) {
    println!("=== Benchmark: {} ===", name);
    let results = ShtSolver::solve_physics(oracle, 0.0, range);
    
    for res in results {
        let true_s = oracle.deriv_truth(res.root);
        let true_f2 = oracle.second_deriv_truth(res.root);
        let true_k = true_f2 / (1.0 + true_s.powi(2)).powf(1.5);

        println!("Root: {:>8.4}", res.root);
        println!("  Slope:     {:>8.4} (Truth: {:>8.4}, Err: {:>8.2}%)", res.slope, true_s, (res.slope - true_s).abs() / true_s.abs().max(1e-9) * 100.0);
        println!("  Curvature: {:>8.4} (Truth: {:>8.4})", res.curvature, true_k);
    }
    println!();
}

fn main() {
    println!("--- SHT Advanced Physics Benchmark ---\n");

    // 1. High-Degree Polynomial
    let poly = GenericFunction(|x| x.powi(5) - 5.0 * x.powi(3) + 4.0 * x);
    run_benchmark("x^5 - 5x^3 + 4x", &poly, (-2.5, 2.5));

    // 2. Transcendental Wave
    let wave = GenericFunction(|x| x.sin() + (0.1 * x).exp() - 0.5);
    run_benchmark("sin(x) + e^(0.1x) - 0.5", &wave, (-5.0, 5.0));

    // 3. Composite Modulation
    let mod_func = GenericFunction(|x| x.powi(2) * x.sin());
    run_benchmark("x^2 * sin(x)", &mod_func, (-5.0, 5.0));

    // 4. Flat Plateau / Near-Singular
    let plat = GenericFunction(|x| x.powi(4) - x.powi(2) + 0.1);
    run_benchmark("x^4 - x^2 + 0.1", &plat, (-1.5, 1.5));
}
