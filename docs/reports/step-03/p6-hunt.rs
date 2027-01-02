// P6: a sombra nova contra a antiga (P5b, 1c8b17a), em mundos sorteados. Uso: hunt <semente> <mundos por classe>
// `old` e o commit 1c8b17a; `new` e a P6, as duas em copia, sem mudanca. Nao entra no repositorio como teste.
// Tres respostas por raio: a antiga; a nova; e a esperada pela regra da spec, calculada com as formas do codigo
// ANTIGO, na ordem do mundo e sem pular caixa: o primeiro `t` que tapa da sombra; o primeiro NaN antes dele quebra.
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

#[derive(Clone)]
pub struct R(pub u64);
impl R {
    pub fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    pub fn f(&mut self) -> f64 { (self.n() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn u(&mut self, k: f64) -> f64 { (self.f() * 2. - 1.) * k }
    pub fn k(&mut self, n: usize) -> usize { (self.n() % n as u64) as usize }
    pub fn p(&mut self, x: f64) -> bool { self.f() < x }
}
/// Sombra, sem sombra, quebra por NaN, ou quebra por outro motivo (transform sem inversa).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ans { Yes, No, Nan, Broke }
type P = [f64; 3];
const CLASSES: [&str; 8] = ["solto e grupo", "malha BVH", "malha em grade", "grupos aninhados", "numeros ruins", "malha gigante", "transform estranho", "luz ou ponto ruim"];

macro_rules! side { ($m:ident, $k:ident) => { pub mod $m {
    use super::*;
    use $k::{color::Color, cone::Cone, cube::Cube, cylinder::Cylinder, groups::Groups, lights::Light, matrix::Matrix, obj::build_bvh, object::{Intersectable, Object}, plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};
    fn bad(r: &mut R) -> f64 { [f64::NAN, f64::NAN, f64::INFINITY, f64::NEG_INFINITY][r.k(4)] }
    fn place(r: &mut R, class: usize) -> Matrix<4> {
        if r.p(0.2) { return Matrix::identity(); }
        if class == 2 { let s = [0.5, 1., 2.][r.k(3)]; return Matrix::translation(Tuple::vector(r.k(5) as f64 - 2., r.k(5) as f64 - 2., r.k(5) as f64 - 2.)) * Matrix::scaling(Tuple::vector(s, s, s)); }
        let big = class == 5 || (class == 6 && r.p(0.3));
        let k = if big { [1e2, 1e4, 1e5, 1e6][r.k(4)] } else { 0.3 + r.f() * 2. };
        let mut m = Matrix::translation(Tuple::vector(r.u(3.), r.u(3.), r.u(3.))) * Matrix::rotation_x(r.u(3.)) * Matrix::rotation_y(r.u(3.)) * Matrix::scaling(Tuple::vector(k, k, k));
        if class == 6 { match r.k(5) {
            0 => m.data[3][r.k(4)] += r.u(1.),
            1 => { let s = [0.02, 0.01, 1e-3][r.k(3)]; m = m * Matrix::scaling(Tuple::vector(s, s, s)); }
            2 => m = m * Matrix::shearing(r.u(2.), r.u(2.), 0., 0., r.u(2.), 0.),
            3 => m = m * Matrix::scaling(Tuple::vector(1., 1., 0.)),
            _ => {}
        } }
        m
    }
    fn tri(r: &mut R, class: usize, size: f64) -> Object {
        let mut v: [P; 3] = std::array::from_fn(|_| [r.u(size), r.u(size), r.u(size)]);
        if class == 1 || class == 5 { for i in 1..3 { for j in 0..3 { v[i][j] = v[0][j] + v[i][j] * 0.25; } } }
        // Face reta: a caixa tem espessura zero.
        if class == 2 || r.p(0.3) { let ax = r.k(3); let h = if class == 2 { r.k(7) as f64 - 3. } else { v[0][ax] }; for x in &mut v { x[ax] = h; } }
        Triangle::new(pt(v[0]), pt(v[1]), pt(v[2])).into()
    }
    fn shape(r: &mut R, class: usize) -> Object {
        let mut o: Object = match r.k(8) {
            0 => Sphere::default().into(), 1 => Plane::default().into(), 2 => Cube::default().into(),
            3 => { let mut c = Cylinder::default(); c.minimum = -1.; c.maximum = 1.; c.closed = r.p(0.5); c.into() }
            4 => { let mut c = Cone::default(); c.minimum = -1.; c.maximum = 1.; c.closed = r.p(0.5); c.into() }
            5 => Cylinder::default().into(),
            _ => { let t = tri(r, class, 4.); if !(class == 6 && r.p(0.7)) { return t; } t }
        };
        o.set_transform(place(r, class));
        o
    }
    /// Filhos e subgrupos no mesmo grupo: so da para montar pondo os subgrupos depois.
    fn mixed(mut g: Groups, subs: Vec<Groups>) -> Groups { for s in subs { g.local_bounds = g.local_bounds.union(s.bounds()); g.subgroups.push(s); } g }
    fn group(r: &mut R, class: usize, depth: usize) -> Groups {
        let only = r.p(0.5);
        let ch: Vec<Object> = (0..r.k(5)).map(|_| if only { let mut t = tri(r, class, 4.); if class == 6 && r.p(0.4) { t.set_transform(place(r, class)); } t } else { shape(r, class) }).collect();
        let subs: Vec<Groups> = if depth < 3 { (0..r.k(4)).map(|_| group(r, class, depth + 1)).collect() } else { vec![] };
        let mut g = if ch.is_empty() { Groups::from_subgroups(subs) } else { mixed(Groups::from(ch), subs) };
        g.transform = place(r, class);
        g
    }
    fn spoil(r: &mut R, o: &mut Object) {
        let b = bad(r);
        match o {
            Object::Triangle(t) if r.p(0.2) => if r.p(0.5) { t.e1.x = b } else { t.e2.z = b }, // o lado, e nao o vertice
            Object::Triangle(t) if r.p(0.8) => {
                let mut v = [t.p1, t.p2, t.p3]; let i = r.k(3);
                match r.k(3) { 0 => v[i].x = b, 1 => v[i].y = b, _ => v[i].z = b }
                *o = Triangle::new(v[0], v[1], v[2]).into();
            }
            _ => { let mut m = o.transform(); m.data[r.k(3)][r.k(4)] = b; o.set_transform(m); }
        }
    }
    fn leaf(r: &mut R, n: usize, class: usize) -> Groups {
        let mut c: Vec<Object> = (0..n).map(|_| if r.p(0.8) { tri(r, class, 4.) } else { shape(r, class) }).collect();
        if r.p(0.6) { let i = r.k(n); spoil(r, &mut c[i]); }
        Groups::from(c)
    }
    pub fn world(seed: u64, class: usize) -> World {
        let mut r = R(seed); let r = &mut r;
        let size = if class == 5 { [5., 8., 1e2, 9e3, 1e5, 1e9, 1e100, 1e160][r.k(8)] } else { 4. };
        let mut objs: Vec<Object> = (0..r.k(4)).map(|_| shape(r, class)).collect();
        if matches!(class, 1 | 2 | 5) { objs.truncate(r.k(2)); }
        let mut groups = vec![];
        for _ in 0..1 + r.k(3) {
            groups.push(if matches!(class, 1 | 2 | 5) || (class != 4 && r.p(0.4)) {
                let n = 1 + r.k(40);
                let mut g = build_bvh((0..n).map(|_| tri(r, class, size)).collect());
                if class != 5 || r.p(0.3) { g.transform = place(r, class); }
                g
            } else if class == 4 {
                let n = 1 + r.k(9); let (a, b) = (leaf(r, n, class), leaf(r, n, class));
                let mut g = if r.p(0.5) { Groups::from_subgroups(vec![a, b]) } else { mixed(a, vec![b]) };
                g.transform = place(r, class);
                if r.p(0.1) { g.transform.data[r.k(3)][r.k(4)] = bad(r); }
                g
            } else { group(r, class, 1) });
        }
        if class == 4 && !objs.is_empty() && r.p(0.5) { let i = r.k(objs.len()); spoil(r, &mut objs[i]); }
        // Objeto posto depois de `World::new`: as inversas guardadas nao servem.
        let late = if r.p(0.1) { r.k(objs.len() + 1) } else { 0 };
        let rest = objs.split_off(objs.len() - late);
        let mut w = World::new(objs, vec![]);
        w.objects.extend(rest); w.groups = groups;
        w
    }
    pub fn pt(p: P) -> Tuple { Tuple::point(p[0], p[1], p[2]) }
    pub fn lamp(l: P) -> Light { Light::point_light(pt(l), Color::white()) }
    pub fn said(f: impl FnOnce() -> bool) -> Ans {
        match catch_unwind(AssertUnwindSafe(f)) {
            Ok(true) => Ans::Yes, Ok(false) => Ans::No,
            Err(e) => {
                let s = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
                if s.contains("t NaN no raio de sombra") || s.contains("Option::unwrap()") { Ans::Nan } else { Ans::Broke }
            }
        }
    }
    pub fn ask(w: &World, p: P, l: P) -> Ans { said(|| w.is_shadowed(pt(p), lamp(l))) }
    pub fn ray(p: P, l: P) -> (Ray, f64) { let v = pt(l) - pt(p); (Ray::new(pt(p), v.normalize()), v.length()) }
    pub fn at(p: P, l: P, t: f64) -> P { let s = ray(p, l).0.position(t); [s.x, s.y, s.z] }
    /// Os `t` do caminho antigo, ou None se a lista quebra.
    pub fn list(w: &World, p: P, l: P) -> Option<Vec<f64>> { catch_unwind(AssertUnwindSafe(|| w.intersect_world(ray(p, l).0).data.iter().map(|h| h.t).collect())).ok() }
    /// A regra da spec, sem pular caixa.
    pub fn rule(w: &World, p: P, l: P) -> Ans {
        fn see(t: f64, d: f64, found: &mut bool) { if !*found { if t.is_nan() { panic!("t NaN no raio de sombra") } *found = t > 0. && t < d; } }
        fn walk(g: &Groups, ray: Ray, d: f64) -> bool {
            let q = ray.to_local(g.transform);
            if !g.local_bounds.intersects(q) { return false; }
            for c in &g.children { let mut f = false; c.intersect_t(q, &mut |t| see(t, d, &mut f)); if f { return true; } }
            g.subgroups.iter().any(|s| walk(s, q, d))
        }
        said(|| {
            let (ray, d) = ray(p, l);
            for o in &w.objects { let mut f = false; o.each_t(ray.set_transform(o.transform().inverse()), &mut |t| see(t, d, &mut f)); if f { return true; } }
            w.groups.iter().any(|g| walk(g, ray, d))
        })
    }
    pub fn color(w: &mut World, p: P, to: P, l: P) -> Option<[u64; 3]> {
        w.lights = vec![lamp(l)]; let r = ray(p, to).0;
        catch_unwind(AssertUnwindSafe(|| w.color_at(r, 1))).ok().map(|c| [c.red, c.green, c.blue].map(|x| if x.is_nan() { 1 } else { x.to_bits() }))
    }
} } }
side!(a, old);
side!(b, new);

type Out = (BTreeMap<(&'static str, usize), u64>, BTreeMap<&'static str, String>);
fn add(out: &mut Out, class: usize, k: &'static str, yes: bool) { if yes { *out.0.entry((k, class)).or_default() += 1; } }

fn one(seed: u64, class: usize, out: &mut Out) {
    let mut r = R(seed ^ 0xABCDEF); let r = &mut r;
    let (x, y) = (catch_unwind(|| a::world(seed, class)).ok(), catch_unwind(|| b::world(seed, class)).ok());
    if x.is_some() != y.is_some() { out.1.entry("DIF montagem").or_insert(format!("{seed}")); }
    let (Some(mut x), Some(mut y)) = (x, y) else { return add(out, class, "mundos que nao montam", true) };
    add(out, class, "mundos", true);
    let far = if class == 5 { [6., 1e2, 1e3, 1e4, 1e5, 1e7][r.k(6)] } else { 6. };
    let mut q: Vec<(P, P, &'static str)> = vec![];
    for _ in 0..12 {
        let (mut p, mut l) = ([r.u(far), r.u(far), r.u(far)], [r.u(far), r.u(far), r.u(far)]);
        if r.p(0.3) { for v in p.iter_mut().chain(l.iter_mut()) { *v = v.round(); } }
        if r.p(0.25) { let ax = r.k(3); let keep = l[ax]; l = p; l[ax] = keep; } // raio reto, num eixo
        if r.p(0.1) { let ax = r.k(3); l[ax] = p[ax] + r.u(1e-4); } // raio quase rente a um eixo
        if class == 7 && r.p(0.7) { let b = [f64::NAN, f64::INFINITY][r.k(2)]; if r.p(0.8) { l[r.k(3)] = b } else { p[r.k(3)] = b } }
        q.push((p, l, "raios soltos"));
        for t in a::list(&x, p, l).unwrap_or_default().into_iter().filter(|t| t.is_finite()).take(4) {
            let Ok(s) = catch_unwind(|| a::at(p, l, t)) else { continue };
            if s.iter().all(|v| v.is_finite()) { q.push((p, s, "luz posta num acerto")); q.push((s, l, "ponto posto num acerto")); }
        }
    }
    for (p, l, what) in q {
        let (o, n, e) = (a::ask(&x, p, l), b::ask(&y, p, l), a::rule(&x, p, l));
        let ts = a::list(&x, p, l); let nan = ts.as_ref().map_or(o == Ans::Nan, |t| t.iter().any(|t| t.is_nan())); let d = (0..3).map(|i| (l[i] - p[i]).powi(2)).sum::<f64>().sqrt();
        for (k, yes) in [(what, true), ("raios", true), ("resposta: sombra", n == Ans::Yes), ("resposta: sem sombra", n == Ans::No), ("raios com NaN na lista", nan),
            ("t exatamente na luz", ts.iter().flatten().any(|&t| t == d)), ("t exatamente 0", ts.iter().flatten().any(|&t| t == 0.))] { add(out, class, k, yes); }
        let at = || format!("classe {class} semente {seed} ponto {p:?} luz {l:?}: antiga {o:?}, nova {n:?}, regra {e:?}, lista {ts:?}, distancia {d}");
        let name = match (o, n) {
            (Ans::Yes, Ans::Yes) | (Ans::No, Ans::No) if !nan => "igual, sem NaN",
            (Ans::Yes, Ans::Yes) | (Ans::Nan, Ans::Nan) => "igual, com NaN",
            (Ans::Broke, Ans::Broke) => "igual: quebram as duas, sem inversa",
            (Ans::No, Ans::Nan) if nan => "MUDA: NaN sozinho, calado; agora quebra",
            (Ans::Nan, Ans::Yes) => "MUDA: quebrava por NaN; agora sombra",
            (Ans::Broke, Ans::Yes) => "MUDA: quebrava sem inversa; agora sombra",
            (Ans::Broke, Ans::Nan) | (Ans::Nan, Ans::Broke) => "MUDA: quebra, com a outra mensagem",
            (Ans::Yes, Ans::No) => "DIF sombra perdida",
            (Ans::No, Ans::Yes) => "DIF sombra a mais",
            (_, Ans::No) => "DIF calada: antes quebrava ou tinha NaN",
            _ => "DIF quebra nova",
        };
        add(out, class, name, true);
        if name.starts_with("DIF") { out.1.entry(name).or_insert_with(at); }
        if n != e { add(out, class, "DIF contra a regra da spec", true); out.1.entry("DIF contra a regra da spec").or_insert_with(at); }
    }
    for _ in 0..4 {
        let (p, to, mut l) = ([r.u(6.), r.u(6.), r.u(6.)], [r.u(2.), r.u(2.), r.u(2.)], [r.u(8.), r.u(8.), r.u(8.)]);
        if class == 7 { l[r.k(3)] = [f64::NAN, f64::INFINITY][r.k(2)]; }
        let (ca, cb) = (a::color(&mut x, p, to, l), b::color(&mut y, p, to, l));
        let name = if ca == cb { if ca.is_none() { "cor: quebram as duas" } else { "cor: igual" } }
            else if ca.is_none() { "cor: quebrava e agora sai" } else if cb.is_none() { "cor: saia e agora quebra" } else { "DIF cor" };
        add(out, class, name, true);
        // Com a luz ruim, nenhum acerto e valido antes do NaN: a cor que quebrava tem de continuar quebrando.
        let wrong = name == "DIF cor" || (name == "cor: quebrava e agora sai" && class == 7) || (ca != cb && matches!(class, 0..=3));
        if wrong { add(out, class, "DIF da cor", true); out.1.entry("DIF da cor").or_insert_with(|| format!("classe {class} semente {seed} olho {p:?} alvo {to:?} luz {l:?}: {ca:?} {cb:?}")); }
    }
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (seed, n) = (args[0], args[1]);
    std::panic::set_hook(Box::new(|_| {}));
    std::panic::set_hook(Box::new(|i| if i.location().is_some_and(|l| l.file().contains("main.rs") && !i.to_string().contains("t NaN no raio")) { eprintln!("{i}") }));
    let all = Mutex::new(Out::default()); let threads = 22;
    std::thread::scope(|s| for t in 0..threads { let all = &all; s.spawn(move || {
        let mut o = Out::default();
        for c in 0..8u64 { for i in (t..n).step_by(threads as usize) { one(R(seed ^ (c << 56) ^ (i << 20)).n(), c as usize, &mut o); } }
        let mut g = all.lock().unwrap();
        for (k, v) in o.0 { *g.0.entry(k).or_default() += v; }
        for (k, v) in o.1 { g.1.entry(k).or_insert(v); }
    }); });
    let g = all.into_inner().unwrap();
    println!("semente {seed}, {n} mundos por classe: {}", CLASSES.join(" | "));
    let mut names: Vec<_> = g.0.keys().map(|k| k.0).collect(); names.dedup();
    for k in names { let v: Vec<u64> = (0..8).map(|c| *g.0.get(&(k, c)).unwrap_or(&0)).collect(); println!("{k:42}{:>11} |{}", v.iter().sum::<u64>(), v.iter().map(|x| format!("{x:>9}")).collect::<String>()); }
    for (k, v) in &g.1 { println!("{k}: {}", v.chars().take(600).collect::<String>()); }
    println!("{}", if g.1.is_empty() { "SEM DIFERENCA" } else { "DIFERENTE" });
    std::process::exit(!g.1.is_empty() as i32);
}
