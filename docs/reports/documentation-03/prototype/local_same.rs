// Imprime um hash de tudo o que local_intersect devolve, na ordem; NaN e quebra contam.
use rayon::prelude::*; use sha2::{Digest, Sha256}; use std::panic::catch_unwind;
use renderer::{cone::Cone, cube::Cube, cylinder::Cylinder, object::{Intersectable, Object}, plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple};
fn rnd(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (*s >> 11) as f64 / (1u64 << 53) as f64 * 2. - 1. }
fn v(s: &mut u64) -> f64 { let a = rnd(s); match ((rnd(s) + 1.) * 10.) as u32 { 0..=3 => 0., 4 => 1., 5 => -1., 6 => a * 1e-6, 7 => a * 1e200, 8 => [f64::NAN, f64::INFINITY][(a > 0.) as usize], _ => a * 3. } }
#[test] fn same() {
    std::panic::set_hook(Box::new(|_| {}));
    for kind in 0..8 {
        let parts: Vec<(Vec<u8>, [usize; 4])> = (0..200u64).into_par_iter().map(|job| {
            let mut s = job * 7919 + kind * 104729 + 1; let mut h = Sha256::new(); let mut n = [0usize; 4];
            for _ in 0..5000 {
                let ray = Ray::new(Tuple::point(v(&mut s), v(&mut s), v(&mut s)), Tuple::vector(v(&mut s), v(&mut s), v(&mut s)));
                let (a, b) = (rnd(&mut s) * 2., rnd(&mut s) * 2.);
                let o = match kind { 0 => Object::from(Sphere::default()), 1 => Object::from(Plane::default()), 2 => Object::from(Cube::default()),
                    3 | 4 => { let mut c = Cylinder::default(); if kind == 4 { c.minimum = a.min(b); c.maximum = a.max(b); c.closed = true; } Object::from(c) }
                    5 | 6 => { let mut c = Cone::default(); if kind == 6 { c.minimum = a.min(b); c.maximum = a.max(b); c.closed = true; } Object::from(c) }
                    _ => { let mut p = || Tuple::point(rnd(&mut s), rnd(&mut s), rnd(&mut s)); let t = (p(), p(), p()); Object::from(Triangle::new(t.0, t.1, t.2)) } };
                match catch_unwind(|| o.local_intersect(ray).data.iter().map(|i| i.t).collect::<Vec<_>>()) {
                    Ok(ts) => { h.update([ts.len() as u8]); n[0] += ts.len(); n[3] += ts.windows(2).any(|w| w[0] > w[1]) as usize; for t in ts { n[1] += t.is_nan() as usize; h.update((if t.is_nan() { f64::NAN } else { t }).to_bits().to_le_bytes()); } }
                    Err(_) => { n[2] += 1; h.update([255]); } }
            } (h.finalize().to_vec(), n) }).collect();
        let mut h = Sha256::new(); let mut n = [0; 4]; for p in &parts { h.update(&p.0); for i in 0..4 { n[i] += p.1[i]; } }
        println!("HASH {kind} {} acertos {} nan {} quebra {} fora de ordem {}", h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect::<String>(), n[0], n[1], n[2], n[3]);
    }
}
