// Compara a sombra nova com a de hoje (intersect_world, que nao mudou) em mundos sorteados.
use rayon::prelude::*; use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{color::Color, cone::Cone, cube::Cube, cylinder::Cylinder, groups::Groups, lights::Light, matrix::Matrix, obj::build_bvh, object::{Intersectable, Object}, plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};
fn rnd(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (*s >> 11) as f64 / (1u64 << 53) as f64 }
fn r(s: &mut u64, k: f64) -> f64 { (rnd(s) * 2. - 1.) * k }
fn pt(s: &mut u64, k: f64) -> Tuple { Tuple::point(r(s, k), r(s, k), r(s, k)) }
fn bad(s: &mut u64) -> f64 { [f64::NAN, f64::INFINITY, f64::NEG_INFINITY][(rnd(s) * 3.) as usize] }
fn tri(s: &mut u64, nan: bool) -> Object { let mut v = [pt(s, 5.), pt(s, 5.), pt(s, 5.)]; if nan { let i = (rnd(s) * 3.) as usize; let b = bad(s); match (rnd(s) * 3.) as usize { 0 => v[i].x = b, 1 => v[i].y = b, _ => v[i].z = b } } Object::from(Triangle::new(v[0], v[1], v[2])) }
fn place(s: &mut u64, nan: bool, big: bool) -> Matrix<4> {
    let mut m = Matrix::translation(pt(s, 4.) - Tuple::point(0., 0., 0.)) * Matrix::rotation_x(r(s, 3.)) * Matrix::rotation_y(r(s, 3.)); let k = if big { [1e4, 1e5, 1e6, 1e9][(rnd(s) * 4.) as usize] } else { 0.3 + rnd(s) * 2. };
    m = m * Matrix::scaling(Tuple::vector(k, k, k)); if nan { let b = bad(s); m.data[(rnd(s) * 3.) as usize][(rnd(s) * 4.) as usize] = b; } m }
fn shape(s: &mut u64, nan: bool, big: bool) -> Object {
    let mut o: Object = match (rnd(s) * 7.) as usize { 0 => Sphere::default().into(), 1 => Plane::default().into(), 2 => Cube::default().into(), 3 => { let mut c = Cylinder::default(); c.minimum = -1.; c.maximum = 1.; c.closed = rnd(s) < 0.5; c.into() }, 4 => { let mut c = Cone::default(); c.minimum = -1.; c.maximum = 1.; c.closed = rnd(s) < 0.5; c.into() }, 5 => Cylinder::default().into(), _ => tri(s, false) };
    o.set_transform(place(s, nan, big)); o }
#[test]
fn hunt_shadow() {
    std::panic::set_hook(Box::new(|_| {}));
    let k: Vec<[u64; 9]> = (0..60_000u64).into_par_iter().map(|w| { let mut s = w * 104729 + 5; let s = &mut s; let mut c = [0u64; 9];
        let nan = w % 3 == 0; let big = w % 5 == 0; let mut objs = vec![];
        for _ in 0..(rnd(s) * 4.) as usize { let b = nan && rnd(s) < 0.3; let g = big && rnd(s) < 0.5; objs.push(shape(s, b, g)); }
        let Ok(mut world) = catch_unwind(AssertUnwindSafe(|| World::new(objs.clone(), vec![]))) else { c[8] += 1; return c };
        for _ in 0..(rnd(s) * 3.) as usize { let mut ch = vec![]; for _ in 0..1 + (rnd(s) * 14.) as usize { let b = nan && rnd(s) < 0.1; ch.push(if rnd(s) < 0.8 { tri(s, b) } else { let g = big && rnd(s) < 0.3; shape(s, b, g) }); }
            let Ok(mut g) = catch_unwind(AssertUnwindSafe(|| if ch.len() > 8 && !nan { build_bvh(ch.clone()) } else { let q = ch.split_off(ch.len() / 2); Groups::from_subgroups(vec![Groups::from(ch.clone()), Groups::from(q)]) })) else { c[8] += 1; return c };
            if rnd(s) < 0.5 { let b = nan && rnd(s) < 0.2; g.transform = place(s, b, false); } world.groups.push(g); }
        for _ in 0..40 { let mut p = pt(s, 6.); 
            if big && rnd(s) < 0.5 { if let Some(o) = objs.first() { let q = o.transform() * Tuple::point(1., 1., 1.); if q.x.is_finite() && q.y.is_finite() && q.z.is_finite() { p = Tuple::point(q.x, q.y, q.z); } } } // canto do primeiro objeto
            let l = Light::point_light(pt(s, 6.), Color::white()); let v = l.position - p; let d = v.length(); let ray = Ray::new(p, v.normalize());
            let list = catch_unwind(AssertUnwindSafe(|| world.intersect_world(ray)));
            let new = catch_unwind(AssertUnwindSafe(|| world.is_shadowed(p, l))).ok();
            let today = list.as_ref().ok().map(|x| x.hit().map_or(false, |h| h.t < d));
            let lone = list.as_ref().map_or(false, |x| x.data.iter().any(|h| h.t.is_nan()));
            match (today, new) {
                (Some(a), Some(b)) if lone && !b => { let _ = a; c[7] += 1 } // NaN sozinho calado
                (Some(a), Some(b)) if a == b => c[0] += 1,
                (Some(_), Some(_)) => c[1] += 1, // resposta diferente
                (Some(_), None) if lone => c[2] += 1, // NaN sozinho: agora quebra
                (Some(_), None) => c[3] += 1, // quebra nova sem NaN
                (None, None) => c[4] += 1,
                (None, Some(true)) => { // hoje quebra, agora da sombra: tem de haver objeto valido no caminho, sozinho
                    let one = |o: &Object, r: Ray| catch_unwind(AssertUnwindSafe(|| o.intersect(r).data.iter().any(|h| h.t > 0. && h.t < d))).unwrap_or(false);
                    let mut ok = objs.iter().any(|o| one(o, ray));
                    for g in &world.groups { let lr = ray.set_transform(g.transform.inverse()); ok |= g.subgroups.iter().flat_map(|q| { let mut st = vec![q]; let mut out = vec![]; while let Some(x) = st.pop() { out.extend(x.children.iter()); st.extend(x.subgroups.iter()); } out }).chain(g.children.iter()).any(|o| one(o, lr)); }
                    if ok { c[5] += 1 } else { c[1] += 1 } }
                (None, Some(false)) => c[6] += 1, // hoje quebra, agora "sem sombra" calada
            } }
        c }).collect();
    let t = k.iter().fold([0u64; 9], |mut a, b| { for i in 0..9 { a[i] += b[i]; } a });
    println!("iguais {}; DIFERENTE {}; NaN sozinho agora quebra {}; QUEBRA NOVA SEM NaN {}; quebram os dois {}; hoje quebra, agora sombra com objeto valido na frente {}; CALADO SEM SOMBRA {}; NaN SOZINHO CALADO {}; mundos invalidos {}", t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8]);
}
