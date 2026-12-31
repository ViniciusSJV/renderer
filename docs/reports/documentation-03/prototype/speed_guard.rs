use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{color::Color, groups::Groups, lights::Light, matrix::Matrix, obj::{build_bvh, load_bvh_smooth}, plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};
use renderer::{assert_equivalent, equivalent::Equivalence, materials::Material, object::{Intersectable, Object}};

fn rnd(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (*s >> 11) as f64 / (1u64 << 53) as f64 * 2. - 1. }
fn lamp(z: f64) -> Light { Light::point_light(Tuple::point(0., 0., z), Color::white()) }
fn glow(c: Color) -> Material { let mut m = Material::phong(); m.color = c; m.ambient = 1.; m.diffuse = 0.; m.specular = 0.; m }
fn wall(z: f64) -> Object { Object::from(Triangle::new(Tuple::point(-5., -5., z), Tuple::point(5., -5., z), Tuple::point(0., 5., z))) }
fn moved_mesh(world: &mut World, c: Color) { let mut t = wall(0.); t.set_material(glow(c)); let mut g = Groups::from(vec![t]); g.transform = Matrix::translation(Tuple::vector(0., 0., 5.)); world.groups.push(g); }
fn red() -> Color { Color::new(1., 0., 0.) }
fn blue() -> Color { Color::new(0., 0., 1.) }

#[test]
fn mesh_in_the_world_is_drawn_and_shadows_only_between_point_and_light() {
    let mut w = World::new(vec![], vec![lamp(10.)]);
    moved_mesh(&mut w, red());
    assert_equivalent!(w.color_at(Ray::new(Tuple::point(0., 0., 1.), Tuple::vector(0., 0., 1.)), 1), red());
    let at = |z: f64, l: f64| w.is_shadowed(Tuple::point(0., 0., z), lamp(l));
    assert!(at(1., 10.));
    assert!(at(1., 5.5)); // malha quase na luz
    assert!(!at(1., 4.)); // malha depois da luz
    assert!(!at(6., 10.)); // malha atras do ponto
}

#[test]
fn mesh_shadow_is_the_same_as_testing_every_triangle() {
    let mut s = 7;
    let mut p = |k: f64| Tuple::point(rnd(&mut s) * k, rnd(&mut s) * k, rnd(&mut s) * k);
    let v = |t: Tuple| Tuple::vector(t.x, t.y, t.z);
    let ts: Vec<Object> = (0..150).map(|_| { let a = p(3.); Object::from(Triangle::new(a, a + v(p(0.8)), a + v(p(0.8)))) }).collect();
    let m = Matrix::translation(Tuple::vector(1., 0.5, -1.)) * Matrix::rotation_y(0.7);
    let mut g = build_bvh(ts.clone()); g.transform = m;
    let mut w = World::new(vec![], vec![]); w.groups.push(g);
    let (mut yes, inv) = (0, m.inverse());
    for _ in 0..2000 {
        let (a, b) = (p(4.), p(4.));
        let (dist, ray) = ((b - a).length(), Ray::new(a, (b - a).normalize()).set_transform(inv));
        let brute = ts.iter().any(|t| t.local_intersect(ray).data.iter().any(|x| x.t > 0. && x.t < dist));
        assert_eq!(w.is_shadowed(a, Light::point_light(b, Color::white())), brute);
        yes += brute as i32;
    }
    assert!(yes > 200 && yes < 1800, "{yes}");
}

#[test]
fn on_a_tie_the_first_object_of_the_world_wins() {
    let plane = |c| { let mut p = Plane::default(); p.set_material(glow(c)); Object::from(p) };
    let ray = Ray::new(Tuple::point(0., 1., 0.), Tuple::vector(0., -1., 0.));
    assert_equivalent!(World::new(vec![plane(red()), plane(blue())], vec![lamp(9.)]).color_at(ray, 1), red());
    assert_equivalent!(World::new(vec![plane(blue()), plane(red())], vec![lamp(9.)]).color_at(ray, 1), blue());
}

#[test]
fn the_inverse_has_the_same_bits_as_cofactor_over_determinant() {
    let mut s = 11;
    for i in 0..500 {
        let mut m = Matrix::identity();
        for r in 0..4 { for c in 0..4 { m.data[r][c] = if r == 3 && i % 2 == 0 { (c == 3) as u8 as f64 } else { rnd(&mut s) * 5. } } }
        if !m.is_invertible() { continue; }
        let (inv, det) = (m.inverse(), m.determinant());
        for r in 0..4 { for c in 0..4 { assert_eq!(inv.data[c][r].to_bits(), (m.cofactor(r, c) / det).to_bits()); } }
    }
}

#[test]
fn a_smooth_triangle_blends_its_three_normals() {
    let (a, b, c) = (Tuple::point(0., 0., 0.), Tuple::point(4., 0., 0.), Tuple::point(0., 2., 0.));
    let (na, nb, nc) = (Tuple::vector(0., 0., 1.), Tuple::vector(1., 0., 0.), Tuple::vector(0., 1., 0.));
    let t = Triangle::smooth(a, b, c, na, nb, nc);
    assert_equivalent!(t.normal_at(a), na); assert_equivalent!(t.normal_at(b), nb); assert_equivalent!(t.normal_at(c), nc);
    assert_equivalent!(t.normal_at(Tuple::point(2., 0., 0.)), Tuple::vector(1., 0., 1.).normalize());
    let f = std::env::temp_dir().join(format!("speed-guard-{}.obj", std::process::id()));
    std::fs::write(&f, "v 0 0 0\nv 4 0 0\nv 0 2 0\nvn 0 0 1\nvn 1 0 0\nvn 0 1 0\nf 1//1 2//2 3//3\n").unwrap();
    let g = load_bvh_smooth(f.to_str().unwrap(), Material::phong(), Matrix::translation(Tuple::vector(0., 0., 3.)) * Matrix::rotation_z(std::f64::consts::PI / 2.));
    std::fs::remove_file(&f).unwrap();
    assert_equivalent!(g[0].normal_at(Tuple::point(0., 4., 3.)), Tuple::vector(0., 1., 0.));
    assert_equivalent!(g[0].normal_at(Tuple::point(-2., 0., 3.)), Tuple::vector(-1., 0., 0.));
}


fn breaks(w: &World, p: Tuple, l: Light) -> bool { catch_unwind(AssertUnwindSafe(|| w.is_shadowed(p, l))).is_err() }
fn nan_place() -> Matrix<4> { Matrix::translation(Tuple::vector(f64::NAN, 0., 0.)) }
fn at(mut o: Object, m: Matrix<4>) -> Object { o.set_transform(m); o }
fn with_groups(objects: Vec<Object>, groups: Vec<Groups>) -> World { let mut w = World::new(objects, vec![]); w.groups = groups; w }
fn nan_vertex(z: f64) -> Object { Object::from(Triangle::new(Tuple::point(f64::NAN, -5., z), Tuple::point(5., -5., z), Tuple::point(-5., 5., z))) }

#[test]
fn a_nan_t_with_nothing_blocking_the_light_breaks_the_program() {
    let (p, l) = (Tuple::point(0., 0., 1.), lamp(9.));
    assert!(breaks(&World::new(vec![at(Sphere::default().into(), nan_place())], vec![]), p, l));
    assert!(breaks(&World::new(vec![at(Plane::default().into(), nan_place()), wall(20.)], vec![]), p, l));
    let mut moved = Groups::from(vec![wall(0.), wall(1.)]); moved.transform = nan_place();
    assert!(breaks(&with_groups(vec![], vec![moved]), p, l));
    assert!(breaks(&with_groups(vec![], vec![Groups::from(vec![nan_vertex(5.), nan_vertex(6.)])]), p, l));
    // Caixa inteira depois da luz: pular pela distancia calaria o NaN.
    let far = Groups::from_subgroups(vec![Groups::from(vec![nan_vertex(30.), nan_vertex(31.)])]);
    assert!(breaks(&with_groups(vec![], vec![far]), p, l));
}

#[test]
fn a_plane_in_a_group_makes_shadow_even_before_its_box() {
    // R6: a caixa do plano vai so de -1 a 1. O raio corta o plano em x = -4, a luz esta em x = -3
    // e a caixa so comeca em x = -1.
    let w = with_groups(vec![], vec![Groups::from(vec![Plane::default().into()])]);
    assert!(w.is_shadowed(Tuple::point(-6., 0.4, 0.), Light::point_light(Tuple::point(-3., -0.2, 0.), Color::white())));
}
