//! Passo 3, P5b: o caminho novo do render contra o antigo, em mundos sorteados, bit a bit.
//! `old` e o commit 66bb227 (P5a); `new` e a P5b, em copia, so com `trace` aberto (`pub`).
//! Nao entra no repositorio como teste. Uso: compare [semente] [mundos por classe] [threads]
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

// ---------- a cena em numeros, sem depender de nenhuma das duas versoes ----------
#[derive(Clone, Debug)]
enum Kind { Sphere(f64), Plane, Cube, Cylinder(f64, f64, bool), Cone(f64, f64, bool), Tri([[f64; 3]; 3], bool) }
#[derive(Clone, Debug)]
struct Shape { kind: Kind, color: [f64; 3], reflective: f64, transparency: f64, index: f64, m: M }
#[derive(Clone, Debug)]
struct Group { children: Vec<Shape>, subs: Vec<Group>, m: M }
#[derive(Clone, Debug)]
struct Scene { objects: Vec<Shape>, groups: Vec<Group>, lights: Vec<[f64; 3]>, late: usize, moved: Option<(usize, M)> }
type M = [[f64; 4]; 4];
type Key = Vec<u64>;

macro_rules! side { ($name:ident, $k:ident) => { mod $name {
    use super::{Group, Kind, Scene, Shape, Key, M};
    pub use $k::{color::Color, groups::Groups, lights::Light, matrix::Matrix, object::{Intersectable, Object}, ray::Ray, tuple::Tuple, world::World};
    use $k::{cone::Cone, cube::Cube, cylinder::Cylinder, materials::Material, plane::Plane, sphere::Sphere, triangle::Triangle};
    pub fn p(a: [f64; 3]) -> Tuple { Tuple::point(a[0], a[1], a[2]) }
    pub fn v(a: [f64; 3]) -> Tuple { Tuple::vector(a[0], a[1], a[2]) }
    pub fn mat(m: M) -> Matrix<4> { Matrix { data: m } }
    pub fn shape(s: &Shape) -> Object {
        let mut o: Object = match s.kind {
            Kind::Sphere(r) => Sphere::new(Tuple::point(0., 0., 0.), r).into(),
            Kind::Plane => Plane::default().into(),
            Kind::Cube => Cube::default().into(),
            Kind::Cylinder(a, b, c) => { let mut x = Cylinder::default(); x.minimum = a; x.maximum = b; x.closed = c; x.into() }
            Kind::Cone(a, b, c) => { let mut x = Cone::default(); x.minimum = a; x.maximum = b; x.closed = c; x.into() }
            Kind::Tri(t, false) => Triangle::new(p(t[0]), p(t[1]), p(t[2])).into(),
            Kind::Tri(t, true) => Triangle::smooth(p(t[0]), p(t[1]), p(t[2]), v([1., 0., 0.]), v([0., 1., 0.]), v([0., 0., 1.])).into(),
        };
        let mut material = Material::phong();
        material.color = Color::new(s.color[0], s.color[1], s.color[2]);
        material.reflective = s.reflective; material.transparency = s.transparency; material.reflactive_index = s.index;
        o.set_material(material); o.set_transform(mat(s.m)); o
    }
    pub fn group(g: &Group) -> Groups {
        let mut out = Groups::from(g.children.iter().map(shape).collect::<Vec<_>>());
        let subs = Groups::from_subgroups(g.subs.iter().map(group).collect());
        out.local_bounds = out.local_bounds.union(subs.local_bounds);
        out.subgroups = subs.subgroups; out.transform = mat(g.m); out
    }
    pub fn light(l: [f64; 3]) -> Light { Light::point_light(p(l), Color::new(0.9, 0.8, 0.7)) }
    pub fn world(s: &Scene) -> World {
        // Os `late` ultimos entram depois de `World::new`: a lista de inversas guardadas fica curta e nao pode ser usada.
        let (now, late) = s.objects.split_at(s.objects.len() - s.late);
        let mut w = World::new(now.iter().map(shape).collect(), s.lights.iter().map(|&l| light(l)).collect());
        w.objects.extend(late.iter().map(shape));
        // D-31: transform mudado depois de `World::new` continua ignorado na lista.
        if let Some((i, m)) = s.moved { w.objects[i].set_transform(mat(m)); }
        w.groups = s.groups.iter().map(group).collect(); w
    }
    /// Quem e o objeto: a cor e unica por forma sorteada, menos nas copias exatas, que sao o mesmo valor.
    pub fn key(o: &Object) -> Key {
        let (m, t) = (o.material(), o.transform());
        let mut k = vec![m.color.red.to_bits(), m.color.green.to_bits(), m.color.blue.to_bits(), m.reflactive_index.to_bits()];
        k.push(match o { Object::Sphere(_) => 0, Object::Plane(_) => 1, Object::Cube(_) => 2, Object::Cylinder(_) => 3, Object::Cone(_) => 4, Object::Triangle(t) => 5 + (t.p1.x.to_bits() >> 3) });
        k.extend(t.data.iter().flatten().map(|x| x.to_bits())); k
    }
    pub fn rgb(c: Color) -> [u64; 3] { [c.red.to_bits(), c.green.to_bits(), c.blue.to_bits()] }
    /// Tudo o que `prepare_computations` responde, em bits.
    pub fn comps(c: $k::intersection::Computations) -> Key {
        let mut k = vec![c.t.to_bits(), c.n1.to_bits(), c.n2.to_bits(), c.inside as u64];
        for t in [c.point, c.over_point, c.under_point, c.eye_v, c.normal_v, c.reflect_v] { k.extend([t.x.to_bits(), t.y.to_bits(), t.z.to_bits(), t.w.to_bits()]); }
        k.extend(key(&c.object)); k
    }
} } }
side!(a, old);
side!(b, new);

// ---------- sorteio ----------
struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn f(&mut self) -> f64 { (self.n() >> 11) as f64 / (1u64 << 53) as f64 }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn k(&mut self, n: usize) -> usize { (self.n() % n as u64) as usize }
    fn p(&mut self, x: f64) -> bool { self.f() < x }
}
fn id() -> M { let mut m = [[0.; 4]; 4]; for i in 0..4 { m[i][i] = 1.; } m }
fn mul(x: M, y: M) -> M { let mut m = [[0.; 4]; 4]; for i in 0..4 { for j in 0..4 { for k in 0..4 { m[i][j] += x[i][k] * y[k][j]; } } } m }
fn ts(t: [f64; 3], s: [f64; 3]) -> M { let mut m = id(); for i in 0..3 { m[i][3] = t[i]; m[i][i] = s[i]; } m }
fn rot(r: &mut R) -> M { let (i, j) = [(0, 1), (0, 2), (1, 2)][r.k(3)]; let (s, c) = r.u(-3., 3.).sin_cos(); let mut m = id(); m[i][i] = c; m[j][j] = c; m[i][j] = -s; m[j][i] = s; m }

/// Em grade, os numeros sao redondos, e os empates acontecem; solto, quase nunca.
fn place(r: &mut R, grid: bool) -> M {
    if grid {
        if r.p(0.45) { return id(); }
        let s = [0.5, 1., 1., 2.][r.k(4)];
        ts([r.k(3) as f64 - 1., r.k(3) as f64 - 1., r.k(3) as f64 - 1.], [s, s, s])
    } else {
        let t = ts([r.u(-3., 3.), r.u(-3., 3.), r.u(-3., 3.)], [r.u(0.4, 2.), r.u(0.4, 2.), r.u(0.4, 2.)]);
        let q = rot(r); mul(t, q)
    }
}
struct Gen { next: u64, left: usize, made: Vec<Shape>, glass: bool, grid: bool }
impl Gen {
    fn shape(&mut self, r: &mut R) -> Option<Shape> {
        if !self.made.is_empty() && r.p(0.12) { // copia exata de outra forma do mundo: mesmo valor, outro lugar
            let s = self.made[r.k(self.made.len())].clone(); let c = cost(&s.kind);
            if c <= self.left { self.left -= c; return Some(s); }
        }
        // Mesmo material em outra forma ou em outro lugar: so o objeto inteiro separa os dois.
        let twin = if !self.made.is_empty() && r.p(0.15) { Some(self.made[r.k(self.made.len())].clone()) } else { None };
        let kind = if self.glass && r.p(0.75) { if r.p(0.6) { Kind::Sphere(1.) } else { Kind::Cube } } else { match r.k(8) {
            0 | 1 => Kind::Sphere(1.), 2 => Kind::Plane, 3 => Kind::Cube,
            4 => Kind::Cylinder(-1., 1., r.p(0.6)), 5 => Kind::Cone(-1., 1., r.p(0.6)),
            _ => { let t = if self.grid { [[-1., -1., 0.], [1., -1., 0.], [0., 1., 0.]] } else { std::array::from_fn(|_| [r.u(-2., 2.), r.u(-2., 2.), r.u(-2., 2.)]) }; Kind::Tri(t, r.p(0.4)) } } };
        let c = cost(&kind); if c > self.left { return None; } self.left -= c;
        self.next += 1;
        let clear = self.glass || r.p(0.4);
        let s = Shape { kind, color: [0.1 + self.next as f64 * 0.013, r.u(0., 1.), r.u(0., 1.)],
            reflective: if r.p(0.35) { r.u(0.1, 0.9) } else { 0. }, transparency: if clear { r.u(0.3, 1.) } else { 0. },
            index: if clear { [1.0, 1.33, 1.5, 2.0, 2.42][r.k(5)] } else { 1. },
            m: if self.glass && r.p(0.7) { let s = [0.5, 1., 1.5, 2., 2.5, 3.][r.k(6)]; ts([0., 0., 0.], [s, s, s]) } else { place(r, self.grid) } };
        let s = match twin { Some(t) => { let m = if r.p(0.6) { t.m } else { s.m }; Shape { kind: s.kind, m, ..t } } None => s };
        self.made.push(s.clone()); Some(s)
    }
    fn group(&mut self, r: &mut R, depth: usize) -> Group {
        let mut g = Group { children: vec![], subs: vec![], m: place(r, self.grid) };
        for _ in 0..r.k(6) { g.children.extend(self.shape(r)); }
        if depth < 4 { for _ in 0..(1 + r.k(4)) { if self.left > 0 && r.p(0.85) { g.subs.push(self.group(r, depth + 1)); } } }
        g
    }
}
fn cost(k: &Kind) -> usize { match k { Kind::Plane | Kind::Tri(..) => 1, Kind::Sphere(_) | Kind::Cube => 2, Kind::Cylinder(_, _, c) | Kind::Cone(_, _, c) => if *c { 4 } else { 2 } } }

const CLASSES: [&str; 5] = ["solto", "grade", "vidro", "nan", "longa"];
fn scene(r: &mut R, class: usize) -> Scene {
    // Ate 20 acertos, a ordem antiga e garantida; a classe "longa" passa disso de proposito.
    let mut g = Gen { next: 0, left: if class == 4 { 70 } else { 20 }, made: vec![], glass: class == 2, grid: class != 0 && !(class == 2 && r.p(0.3)) };
    let mut s = Scene { objects: vec![], groups: vec![], lights: vec![], late: 0, moved: None };
    let loose = if class == 4 { 12 + r.k(20) } else { r.k(6) };
    for _ in 0..loose { s.objects.extend(g.shape(r)); }
    for _ in 0..(r.k(6) + (loose == 0) as usize) { s.groups.push(g.group(r, 1)); }
    for _ in 0..(1 + r.k(2)) { s.lights.push([r.u(-9., 9.), r.u(-9., 9.), r.u(-9., 9.)]); }
    if class == 3 { spoil(r, &mut s); }
    if r.p(0.15) { s.late = r.k(s.objects.len() + 1); }
    else if class < 3 && !s.objects.is_empty() && r.p(0.1) { s.moved = Some((r.k(s.objects.len()), place(r, true))); }
    s
}
/// Estraga um numero de uma forma ou de um grupo qualquer.
fn spoil(r: &mut R, s: &mut Scene) {
    let bad = if r.p(0.75) { f64::NAN } else { f64::INFINITY };
    fn all<'a>(g: &'a mut Group, out: &mut Vec<&'a mut Shape>, ms: &mut Vec<&'a mut M>) { ms.push(&mut g.m); out.extend(g.children.iter_mut()); for x in &mut g.subs { all(x, out, ms); } }
    let (mut shapes, mut ms): (Vec<&mut Shape>, Vec<&mut M>) = (s.objects.iter_mut().collect(), vec![]);
    for g in &mut s.groups { all(g, &mut shapes, &mut ms); }
    if !ms.is_empty() && r.p(0.25) { let i = r.k(ms.len()); ms[i][r.k(3)][r.k(4)] = bad; return; }
    if shapes.is_empty() { return; }
    let i = r.k(shapes.len()); let sh = &mut shapes[i];
    match &mut sh.kind { Kind::Tri(t, _) if r.p(0.8) => t[r.k(3)][r.k(3)] = bad, _ => sh.m[r.k(3)][r.k(4)] = bad }
}
fn ray(r: &mut R, class: usize) -> ([f64; 3], [f64; 3]) {
    let grid = class != 0 && r.p(0.6);
    if grid {
        // Metade nasce dentro da cena: t negativo e vidro visto de dentro.
        let far = r.p(0.5); let axis = r.k(3); let mut o = [0.; 3]; let mut d = [0.; 3];
        for i in 0..3 { o[i] = [0., 0., 0.25, -0.25, 0.5][r.k(5)]; }
        d[axis] = if r.p(0.5) { 1. } else { -1. }; if far { o[axis] = -6. * d[axis]; }
        if class == 3 && r.p(0.05) { d[(axis + 1) % 3] = f64::NAN; }
        (o, d)
    } else {
        let s = if r.p(0.5) { 7. } else { 1.5 }; let o = [r.u(-s, s), r.u(-s, s), r.u(-s, s)];
        let to = [r.u(-1.5, 1.5), r.u(-1.5, 1.5), r.u(-1.5, 1.5)]; (o, std::array::from_fn(|i| to[i] - o[i]))
    }
}

// ---------- o gabarito de listas longas ----------
/// Cada acerto, na ordem do mundo, com `intersect` (o caminho antigo) em cada forma, sem ordenar.
fn flat<'x>(w: &'x b::World, ray: b::Ray) -> Vec<(f64, &'x b::Object)> {
    use b::Intersectable;
    fn walk<'x>(g: &'x b::Groups, ray: b::Ray, out: &mut Vec<(f64, &'x b::Object)>) {
        let local = ray.to_local(g.transform); if !g.local_bounds.intersects(local) { return; }
        for c in &g.children { out.extend(c.intersect(local).data.iter().map(|h| (h.t, c))); }
        for s in &g.subgroups { walk(s, local, out); }
    }
    let mut out = vec![];
    for o in &w.objects { out.extend(o.local_intersect(ray.set_transform(o.transform().inverse())).data.iter().map(|h| (h.t, o))); }
    for g in &w.groups { walk(g, ray, &mut out); }
    out
}
fn paths(w: &b::World) -> HashMap<*const b::Object, Vec<usize>> {
    fn walk(g: &b::Groups, path: Vec<usize>, out: &mut HashMap<*const b::Object, Vec<usize>>) {
        for c in &g.children { out.insert(c, path.clone()); }
        for (i, s) in g.subgroups.iter().enumerate() { let mut p = path.clone(); p.push(i); walk(s, p, out); }
    }
    let mut out = HashMap::new();
    for o in &w.objects { out.insert(o as *const _, vec![]); }
    for (i, g) in w.groups.iter().enumerate() { walk(g, vec![i], &mut out); }
    out
}
fn safe<T>(f: impl FnOnce() -> T) -> Option<T> { catch_unwind(AssertUnwindSafe(f)).ok() }

#[derive(Default)]
struct Out { count: HashMap<(usize, &'static str), u64>, first: HashMap<&'static str, String> }
impl Out {
    fn add(&mut self, class: usize, what: &'static str, yes: bool) { if yes { *self.count.entry((class, what)).or_default() += 1; } }
    fn differ(&mut self, class: usize, what: &'static str, yes: bool, at: impl FnOnce() -> String) { self.add(class, what, yes); if yes { self.first.entry(what).or_insert_with(at); } }
}

fn one(seed: u64, class: usize, out: &mut Out) {
    let mut r = R(seed); let s = scene(&mut r, class);
    out.add(class, "mundos", true); out.add(class, "mundo com objeto posto depois", s.late > 0); out.add(class, "mundo com transform mudado depois", s.moved.is_some());
    let (wa, wb) = (safe(|| a::world(&s)), safe(|| b::world(&s)));
    out.differ(class, "DIF montagem", wa.is_some() != wb.is_some(), || format!("semente {seed}"));
    let (Some(wa), Some(wb)) = (wa, wb) else { out.add(class, "mundo que nao monta", true); return };
    let where_is = paths(&wb);
    for n in 0..20 {
        let (o, d) = ray(&mut r, class); let at = || format!("semente {seed}, classe {}, raio {n}: {o:?} {d:?}", CLASSES[class]);
        let (ra, rb) = (a::Ray::new(a::p(o), a::v(d)), b::Ray::new(b::p(o), b::v(d)));
        out.add(class, "raios", true);

        let xs = safe(|| wa.intersect_world(ra)); let hits = safe(|| wb.trace(rb));
        out.differ(class, "DIF quebra da lista", xs.is_some() != hits.is_some(), at);
        out.add(class, "listas que quebram", hits.is_none());
        let mut long_tie = false;
        if let (Some(xs), Some(hits)) = (&xs, &hits) {
            let ptr_tie = |x: &new::intersection::Hit, y: &new::intersection::Hit| x.t == y.t && !std::ptr::eq(x.object, y.object);
            long_tie = hits.len() > 20;
            if !long_tie {
                let (ta, tb): (Vec<u64>, Vec<u64>) = (xs.data.iter().map(|h| h.t.to_bits()).collect(), hits.iter().map(|h| h.t.to_bits()).collect());
                out.differ(class, "DIF t", ta != tb, at);
                out.differ(class, "DIF objeto", ta == tb && xs.data.iter().zip(hits).any(|(x, y)| a::key(&x.object) != b::key(y.object)), at);
                let (ha, hb) = (xs.hit().map(|h| (h.t.to_bits(), a::key(&h.object))), hits.iter().find(|h| h.t > 0.).map(|h| (h.t.to_bits(), b::key(h.object))));
                out.differ(class, "DIF acerto", ha != hb, at);
                for (x, y) in xs.data.iter().zip(hits) {
                    let (ca, cb) = (safe(|| x.prepare_computations(ra, xs)), safe(|| y.prepare_computations(rb, hits)));
                    if let Some(c) = &cb { out.add(class, "acerto de vidro para vidro", c.n1 != 1. && c.n2 != 1.); }
                    out.differ(class, "DIF n1, n2 e resto", ca.map(a::comps) != cb.map(b::comps), at);
                }
            }
            // Contra a lista na ordem do mundo, ordenada com ordenacao estavel; aqui vale o endereco do objeto.
            if let (None, Some(mut f)) = (s.moved, safe(|| flat(&wb, rb))) { if f.iter().all(|x| !x.0.is_nan()) {
                f.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
                let same = f.len() == hits.len() && f.iter().zip(hits).all(|(x, y)| x.0.to_bits() == y.t.to_bits() && std::ptr::eq(x.1, y.object));
                out.differ(class, "DIF contra a ordem do mundo", !same, at);
                // Lista longa: n1, n2 e resto saem do `prepare_computations` antigo, com a lista ja na ordem estavel.
                if long_tie && same {
                    let xs = new::intersection::Intersections { data: f.iter().map(|x| new::intersection::Intersection::new(x.0, *x.1)).collect() };
                    out.differ(class, "DIF n1, n2 e resto, lista longa", xs.data.iter().zip(hits).any(|(x, y)| safe(|| b::comps(x.prepare_computations(rb, &xs))) != safe(|| b::comps(y.prepare_computations(rb, hits)))), at);
                }
            } }
            out.add(class, "raios com t negativo", hits.iter().any(|h| h.t < 0.));
            out.add(class, "t NaN sozinho na lista", hits.len() == 1 && hits[0].t.is_nan());
            out.add(class, "listas com mais de 20", hits.len() > 20);
            out.add(class, "listas com mais de 20 e empate", hits.len() > 20 && hits.windows(2).any(|w| ptr_tie(&w[0], &w[1])));
            let (mut oo, mut og, mut gg, mut cs, mut win) = (false, false, false, false, false);
            for (i, w) in hits.windows(2).enumerate() { if ptr_tie(&w[0], &w[1]) {
                let (x, y) = (&where_is[&(w[0].object as *const _)], &where_is[&(w[1].object as *const _)]);
                match (x.is_empty(), y.is_empty()) { (true, true) => oo = true, (false, false) => { gg = true; cs |= (x.len() < y.len() && y.starts_with(x)) || (y.len() < x.len() && x.starts_with(y)) } _ => og = true }
                win |= w[0].t > 0. && (i == 0 || hits[i - 1].t <= 0.);
            } }
            out.add(class, "empate objeto com objeto", oo); out.add(class, "empate objeto com grupo", og);
            out.add(class, "empate grupo com grupo", gg); out.add(class, "empate filho com subgrupo", cs); out.add(class, "empate no acerto que ganha", win);
            let ps: Vec<_> = hits.iter().map(|h| &where_is[&(h.object as *const _)]).collect();
            out.add(class, "acerto no 3o nivel", ps.iter().any(|p| p.len() >= 3));
            out.add(class, "filho e subgrupo do mesmo grupo", ps.iter().any(|x| !x.is_empty() && ps.iter().any(|y| y.len() > x.len() && y.starts_with(x))));
            out.add(class, "objeto solto e grupo", ps.iter().any(|p| p.is_empty()) && ps.iter().any(|p| !p.is_empty()));
        }
        // Em listas longas com empate, a cor antiga nao e garantida: o gabarito ali e a ordem do mundo, acima.
        if class != 4 && !long_tie {
            let (ca, cb) = (safe(|| a::rgb(wa.color_at(ra, 5))), safe(|| b::rgb(wb.color_at(rb, 5))));
            out.differ(class, "DIF cor", ca != cb, at);
            out.add(class, "cores que nao sao pretas", cb.is_some_and(|c| c.iter().any(|&x| f64::from_bits(x) > 0.)));
            out.add(class, "cores que quebram", cb.is_none());
            out.add(class, "cores NaN", cb.is_some_and(|c| c.iter().any(|&x| f64::from_bits(x).is_nan())));
        }
        {
            // A luz tambem cai exatamente numa superficie, para separar `<` de `<=` na sombra.
            let on: Vec<[f64; 3]> = hits.iter().flatten().filter(|h| h.t > 0. && h.t.is_finite()).take(3).map(|h| { let p = rb.position(h.t); [p.x, p.y, p.z] }).collect();
            out.add(class, "luz numa superficie", !on.is_empty());
            for l in s.lights.iter().copied().chain(on) {
                let (sa, sb) = (safe(|| wa.is_shadowed(a::p(o), a::light(l))), safe(|| wb.is_shadowed(b::p(o), b::light(l))));
                out.differ(class, "DIF sombra", sa != sb, at); out.add(class, "sombras", sb == Some(true)); out.add(class, "sombras que quebram", sb.is_none());
            }
        }
    }
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (seed, worlds) = (args.first().copied().unwrap_or(20270101), args.get(1).copied().unwrap_or(40000));
    std::panic::set_hook(Box::new(|_| {}));
    let total = Mutex::new(Out::default()); let threads = args.get(2).copied().unwrap_or(20);
    std::thread::scope(|scope| for t in 0..threads { let total = &total; scope.spawn(move || {
        let mut out = Out::default();
        for class in 0..5u64 { for i in (t..worlds).step_by(threads as usize) { one(R(seed ^ (class << 56) ^ (i << 20)).n(), class as usize, &mut out); } }
        let mut all = total.lock().unwrap();
        for (k, v) in out.count { *all.count.entry(k).or_default() += v; }
        for (k, v) in out.first { let e = all.first.entry(k).or_insert_with(|| v.clone()); if v < *e { *e = v; } }
    }); });
    let all = total.into_inner().unwrap();
    let mut names: Vec<_> = all.count.keys().map(|k| k.1).collect(); names.sort(); names.dedup();
    println!("semente {seed}, {worlds} mundos por classe\n{:34}{}", "", CLASSES.map(|c| format!("{c:>10}")).join(""));
    for n in names { println!("{n:34}{}", (0..5).map(|c| format!("{:>10}", all.count.get(&(c, n)).unwrap_or(&0))).collect::<String>()); }
    let mut first: Vec<_> = all.first.iter().collect(); first.sort();
    for (k, v) in &first { println!("{k}: {v}"); }
    println!("{}", if first.is_empty() { "IGUAL" } else { "DIFERENTE" });
    std::process::exit(!first.is_empty() as i32);
}
