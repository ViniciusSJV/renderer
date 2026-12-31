use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{color::Color, groups::Groups, lights::Light, matrix::Matrix, object::{Intersectable, Object}, plane::Plane, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};
fn lamp(z: f64) -> Light { Light::point_light(Tuple::point(0., 0., z), Color::white()) }
fn wall(z: f64) -> Object { Object::from(Triangle::new(Tuple::point(-5., -5., z), Tuple::point(5., -5., z), Tuple::point(0., 5., z))) }
fn breaks(w: &World, p: Tuple, l: Light) -> bool { catch_unwind(AssertUnwindSafe(|| w.is_shadowed(p, l))).is_err() }
fn nan_place() -> Matrix<4> { Matrix::translation(Tuple::vector(f64::NAN, 0., 0.)) }
fn at(mut o: Object, m: Matrix<4>) -> Object { o.set_transform(m); o }
fn with_groups(objects: Vec<Object>, groups: Vec<Groups>) -> World { let mut w = World::new(objects, vec![]); w.groups = groups; w }
fn nan_vertex(z: f64) -> Object { Object::from(Triangle::new(Tuple::point(f64::NAN, -5., z), Tuple::point(5., -5., z), Tuple::point(-5., 5., z))) }

#[test]
fn a_nan_t_alone_in_the_way_of_the_light_breaks_the_program() {
    let (p, l) = (Tuple::point(0., 0., 1.), lamp(9.));
    assert!(breaks(&World::new(vec![at(Plane::default().into(), nan_place())], vec![]), p, l));
    assert!(breaks(&with_groups(vec![], vec![Groups::from(vec![nan_vertex(5.)])]), p, l));
}

#[test]
fn a_nan_t_behind_an_object_that_blocks_the_light_is_shadow() {
    let (p, l) = (Tuple::point(0., 0., 1.), lamp(9.));
    assert!(World::new(vec![wall(2.), at(Sphere::default().into(), nan_place())], vec![]).is_shadowed(p, l));
    assert!(with_groups(vec![wall(2.)], vec![Groups::from(vec![nan_vertex(5.)])]).is_shadowed(p, l));
    assert!(with_groups(vec![], vec![Groups::from(vec![wall(2.), nan_vertex(5.)])]).is_shadowed(p, l));
}
