// Passo 3 (D-34): o `t` NaN no raio de sombra. Antes de um acerto valido, quebra com a mensagem; depois de um
// objeto que ja tapa a luz, nao muda nada: e sombra. Nunca vira "sem sombra" calado.
use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{color::Color, groups::Groups, lights::Light, matrix::Matrix, object::{Intersectable, Object}};
use renderer::{plane::Plane, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};

/// Triangulo de pe em `z`, entre o ponto (z = 1) e a luz (z = 9); `x` e um dos vertices.
fn triangle(x: f64, z: f64) -> Object {
    Triangle::new(Tuple::point(x, -5., z), Tuple::point(5., -5., z), Tuple::point(0., 5., z)).into()
}
fn wall(z: f64) -> Object { triangle(-5., z) }

fn lost(mut object: Object) -> Object {
    object.set_transform(Matrix::translation(Tuple::vector(f64::NAN, 0., 0.)));
    object
}

fn world(objects: Vec<Object>, groups: Vec<Groups>) -> World {
    let mut world = World::new(objects, vec![]);
    world.groups = groups;
    world
}

fn shadow(world: World) -> Result<bool, String> {
    let light = Light::point_light(Tuple::point(0., 0., 9.), Color::white());
    catch_unwind(AssertUnwindSafe(|| world.is_shadowed(Tuple::point(0., 0., 1.), light)))
        .map_err(|error| error.downcast_ref::<&str>().map_or("outra quebra".to_string(), |text| text.to_string()))
}

#[test]
fn a_nan_t_alone_in_the_way_of_the_light_breaks_the_program() {
    let message = Err("t NaN no raio de sombra".to_string());
    assert_eq!(shadow(world(vec![lost(Plane::default().into())], vec![])), message);
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![triangle(f64::NAN, 5.)])])), message);
    // Daqui para baixo, a malha esta toda depois da luz, e pular a caixa dela calaria o NaN. `BEYOND` fica abaixo de
    // 10, o tamanho ate o qual a caixa pode ser pulada: acima dele, o teste passaria sem conferir nada.
    const BEYOND: f64 = 9.9;
    // Numeros validos, mas tao grandes que a conta do triangulo estoura para NaN.
    let huge = |x: f64, y: f64| Tuple::point(x * 1e160, y * 1e160, 30.);
    let giant = Triangle::new(huge(-1., -1.), huge(1., -1.), huge(0., 1.));
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![giant.into()])])), message, "gigante");
    // O lado do triangulo estragado a mao: os vertices estao certos, e a conta usa os lados.
    let Object::Triangle(mut side) = wall(BEYOND) else { unreachable!() };
    side.e1.x = f64::NAN;
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![side.into()])])), message, "lado NaN");
    let Object::Triangle(mut side) = wall(BEYOND) else { unreachable!() };
    side.e2.y = f64::NAN;
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![side.into()])])), message, "outro lado NaN");
    let far = Triangle::new(Tuple::new(-5., -5., BEYOND, f64::INFINITY), Tuple::point(5., -5., BEYOND), Tuple::point(0., 5., BEYOND));
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![far.into()])])), message, "w infinito");
    // A malha e valida, e o transform do grupo, tambem; juntos, estouram para NaN.
    let corner = |x: f64, y: f64, z: f64| Tuple::point(x, y, z);
    let pair = [
        Triangle::new(corner(-8.845180376276533, 5.291231424834576, -7.433198640157319), corner(-3.389032185774595, -4.31667059673665, -0.08324337311922769), corner(5.277085354488437, 6.698660345841219, -2.176699626564579)),
        Triangle::new(corner(-8.256116262651902, -6.671713515751862, -0.4493549120427447), corner(5.1841183593137465, -1.4430132052227402, -1.103086207984309), corner(-7.283525582253979, 8.136919778556788, 2.474403664047353)),
    ];
    let mut stretched = Groups::from(pair.map(Object::from).to_vec());
    stretched.transform = Matrix::translation(Tuple::vector(0., 0., 30.)) * Matrix::scaling(Tuple::vector(1e268, 1e34, 1.0000000000000002e-306));
    assert_eq!(shadow(world(vec![], vec![stretched])), message, "escala extrema");
    // Filho e subgrupo no mesmo grupo: o subgrupo so entra depois de o grupo ser montado.
    let mut mixed = Groups::from(vec![wall(BEYOND)]);
    mixed.subgroups.push(Groups::from(vec![triangle(f64::NAN, BEYOND)]));
    assert_eq!(shadow(world(vec![], vec![mixed])), message, "subgrupo posto depois");
}

#[test]
fn a_nan_t_behind_an_object_that_blocks_the_light_is_shadow() {
    let broken = || triangle(f64::NAN, 5.);
    assert_eq!(shadow(world(vec![wall(2.), lost(Sphere::default().into())], vec![])), Ok(true), "objeto solto");
    assert_eq!(shadow(world(vec![wall(2.)], vec![Groups::from(vec![broken()])])), Ok(true), "malha");
    assert_eq!(shadow(world(vec![], vec![Groups::from(vec![wall(2.), broken()])])), Ok(true), "na mesma malha");
}
