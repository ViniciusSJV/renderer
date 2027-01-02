// Passo 3 (D-27): estes testes existem antes das mudancas de velocidade, porque os 221 de antes deixavam
// passar a maioria dos erros plantados na medicao. Cada um guarda o que uma das mudancas pode estragar.
use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{assert_equivalent, equivalent::Equivalence, EPSILON};
use renderer::{camera::Camera, color::Color, cone::Cone, cube::Cube, cylinder::Cylinder, groups::Groups};
use renderer::{intersection::{Hit, Intersection, Intersections}, lights::Light, materials::Material, matrix::Matrix};
use renderer::{obj::{build_bvh, load_bvh_smooth}, object::{Intersectable, Object}};
use renderer::{plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};

/// Sorteio de -1 a 1. A semente e fixa em cada teste: todo sistema testa os mesmos numeros.
fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 11) as f64 / (1u64 << 53) as f64 * 2. - 1.
}

fn red() -> Color { Color::new(1., 0., 0.) }
fn blue() -> Color { Color::new(0., 0., 1.) }
fn lamp(z: f64) -> Light { Light::point_light(Tuple::point(0., 0., z), Color::white()) }

/// So a cor do objeto, sem luz nem sombra.
fn glow(color: Color) -> Material {
    let mut material = Material::phong();
    material.color = color;
    material.ambient = 1.;
    material.diffuse = 0.;
    material.specular = 0.;
    material
}

/// Triangulo de pe, que o eixo z atravessa.
fn wall(z: f64) -> Object {
    Triangle::new(Tuple::point(-5., -5., z), Tuple::point(5., -5., z), Tuple::point(0., 5., z)).into()
}

fn painted(mut object: Object, color: Color) -> Object { object.set_material(glow(color)); object }
fn moved(mut object: Object, transform: Matrix<4>) -> Object { object.set_transform(transform); object }
fn shift(x: f64, y: f64, z: f64) -> Matrix<4> { Matrix::translation(Tuple::vector(x, y, z)) }

fn world_of(objects: Vec<Object>, groups: Vec<Groups>) -> World {
    let mut world = World::new(objects, vec![lamp(9.)]);
    world.groups = groups;
    world
}

#[test]
fn mesh_in_the_world_is_drawn_and_shadows_only_between_point_and_light() {
    let mut triangle = wall(0.);
    triangle.set_material(glow(red()));
    let mut mesh = Groups::from(vec![triangle]);
    mesh.transform = Matrix::translation(Tuple::vector(0., 0., 5.));
    let world = world_of(vec![], vec![mesh]);

    let ray = Ray::new(Tuple::point(0., 0., 1.), Tuple::vector(0., 0., 1.));
    assert_equivalent!(world.color_at(ray, 1), red());

    let shadowed = |point: f64, light: f64| world.is_shadowed(Tuple::point(0., 0., point), lamp(light));
    assert!(shadowed(1., 10.), "malha entre o ponto e a luz");
    assert!(shadowed(1., 5.5), "malha quase na luz");
    assert!(!shadowed(1., 4.), "malha depois da luz");
    assert!(!shadowed(6., 10.), "malha atras do ponto");
}

#[test]
fn mesh_shadow_is_the_same_as_testing_every_triangle() {
    let mut seed = 7;
    let mut point = |size: f64| Tuple::point(random(&mut seed) * size, random(&mut seed) * size, random(&mut seed) * size);
    let origin = Tuple::point(0., 0., 0.);
    let triangles: Vec<Object> = (0..150).map(|_| {
        let a = point(3.);
        Triangle::new(a, a + (point(0.8) - origin), a + (point(0.8) - origin)).into()
    }).collect();
    let transform = Matrix::translation(Tuple::vector(1., 0.5, -1.)) * Matrix::rotation_y(0.7);
    let mut mesh = build_bvh(triangles.clone());
    mesh.transform = transform;
    let world = world_of(vec![], vec![mesh]);

    let (mut shadows, inverse) = (0, transform.inverse());
    for i in 0..2000 {
        let (from, light) = (point(4.), point(4.));
        let distance = (light - from).length();
        let ray = Ray::new(from, (light - from).normalize()).set_transform(inverse);
        let expected = triangles.iter().any(|t| t.local_intersect(ray).data.iter().any(|x| x.t > 0. && x.t < distance));
        assert_eq!(world.is_shadowed(from, Light::point_light(light, Color::white())), expected, "raio {i}");
        shadows += expected as i32;
    }
    assert!(shadows > 200 && shadows < 1800, "o sorteio precisa ter sombra e luz: {shadows} sombras em 2000");
}

#[test]
fn on_a_tie_the_first_object_of_the_world_wins() {
    let plane = |color| { let mut plane = Plane::default(); plane.set_material(glow(color)); Object::from(plane) };
    let ray = Ray::new(Tuple::point(0., 1., 0.), Tuple::vector(0., -1., 0.));
    assert_equivalent!(world_of(vec![plane(red()), plane(blue())], vec![]).color_at(ray, 1), red());
    assert_equivalent!(world_of(vec![plane(blue()), plane(red())], vec![]).color_at(ray, 1), blue());
}

// Passo 3 (D-4, D-7): bits, e nao "quase igual". Multiplicar por 1/determinante muda 8635 pixels do cap12.
#[test]
fn the_inverse_has_the_same_bits_as_cofactor_over_determinant() {
    let (mut seed, mut checked) = (11, 0);
    for i in 0..500 {
        let mut m = Matrix::identity();
        for row in 0..4 {
            for column in 0..4 {
                // Metade tem a ultima linha 0 0 0 1, como todo transform de cena.
                m.data[row][column] = if row == 3 && i % 2 == 0 { (column == 3) as u8 as f64 } else { random(&mut seed) * 5. };
            }
        }
        if !m.is_invertible() { continue; }
        checked += 1;
        let (inverse, determinant) = (m.inverse(), m.determinant());
        for row in 0..4 {
            for column in 0..4 {
                let expected = m.cofactor(row, column) / determinant;
                assert_eq!(inverse.data[column][row].to_bits(), expected.to_bits(), "matriz {i}, linha {column}, coluna {row}");
            }
        }
    }
    assert!(checked > 450, "so {checked} matrizes conferidas");
}

#[test]
fn a_smooth_triangle_blends_its_three_normals() {
    let (a, b, c) = (Tuple::point(0., 0., 0.), Tuple::point(4., 0., 0.), Tuple::point(0., 2., 0.));
    let (na, nb, nc) = (Tuple::vector(0., 0., 1.), Tuple::vector(1., 0., 0.), Tuple::vector(0., 1., 0.));
    let triangle = Triangle::smooth(a, b, c, na, nb, nc);
    assert_equivalent!(triangle.normal_at(a), na);
    assert_equivalent!(triangle.normal_at(b), nb);
    assert_equivalent!(triangle.normal_at(c), nc);
    assert_equivalent!(triangle.normal_at(Tuple::point(2., 0., 0.)), Tuple::vector(1., 0., 1.).normalize());

    // O mesmo triangulo lido de arquivo, girado um quarto de volta em z e levado a z = 3.
    let file = std::env::temp_dir().join(format!("speed-guard-{}.obj", std::process::id()));
    std::fs::write(&file, "v 0 0 0\nv 4 0 0\nv 0 2 0\nvn 0 0 1\nvn 1 0 0\nvn 0 1 0\nf 1//1 2//2 3//3\n").unwrap();
    let transform = Matrix::translation(Tuple::vector(0., 0., 3.)) * Matrix::rotation_z(std::f64::consts::PI / 2.);
    let mesh = load_bvh_smooth(file.to_str().unwrap(), Material::phong(), transform);
    std::fs::remove_file(&file).unwrap();
    assert_equivalent!(mesh[0].normal_at(Tuple::point(0., 4., 3.)), Tuple::vector(0., 1., 0.));
    assert_equivalent!(mesh[0].normal_at(Tuple::point(-2., 0., 3.)), Tuple::vector(-1., 0., 0.));
}

/// A mensagem da quebra ao perguntar pela sombra, ou `None` se nao quebrou.
fn shadow_panic(world: &World) -> Option<String> {
    let ask = AssertUnwindSafe(|| world.is_shadowed(Tuple::point(0., 0., 1.), lamp(9.)));
    let error = catch_unwind(ask).err()?;
    let text = error.downcast_ref::<&str>().map(|s| s.to_string());
    Some(text.or_else(|| error.downcast_ref::<String>().cloned()).unwrap_or_default())
}

// Passo 3 (D-31, D-34): `t` NaN no raio de sombra quebra o programa; nunca vira "sem sombra" calado.
// Cada mundo e montado duas vezes, e so o numero `x` muda: com NaN quebra, com -5 nao. Assim a causa
// da quebra e o NaN, e nao outra coisa do mundo.
#[test]
fn a_nan_t_with_nothing_blocking_the_light_breaks_the_program() {
    let mesh = |x: f64, z: f64| {
        let triangle = |z: f64| Triangle::new(Tuple::point(x, -5., z), Tuple::point(5., -5., z), Tuple::point(-5., 5., z)).into();
        Groups::from(vec![triangle(z), triangle(z + 1.)])
    };
    let cases: [(&str, &dyn Fn(f64) -> World); 5] = [
        ("esfera", &|x| world_of(vec![moved(Sphere::default().into(), shift(x, 0., 0.))], vec![])),
        ("plano", &|x| world_of(vec![moved(Plane::default().into(), shift(x, 0., 0.)), wall(20.)], vec![])),
        ("malha com transform", &|x| {
            let mut group = Groups::from(vec![wall(0.), wall(1.)]);
            group.transform = Matrix::translation(Tuple::vector(x, 0., 0.));
            world_of(vec![], vec![group])
        }),
        ("vertice", &|x| world_of(vec![], vec![mesh(x, 5.)])),
        // Pular a caixa pela distancia calaria este NaN.
        ("vertice em caixa depois da luz", &|x| world_of(vec![], vec![Groups::from_subgroups(vec![mesh(x, 30.)])])),
    ];
    for (name, world) in cases {
        assert_eq!(shadow_panic(&world(-5.)), None, "{name}: quebrou sem NaN");
        let message = shadow_panic(&world(f64::NAN)).unwrap_or_else(|| panic!("{name}: o NaN foi calado"));
        // A primeira e a de hoje, da ordenacao, que so falha com NaN. A segunda e a da P6 (D-34).
        let expected = ["called `Option::unwrap()` on a `None` value", "t NaN no raio de sombra"];
        assert!(expected.contains(&message.as_str()), "{name}: quebrou por outro motivo: {message}");
    }
}

// Passo 3 (D-34): a caixa do plano em grupo e errada, so de -1 a 1 (R6). Pular a caixa pela distancia
// apagaria esta sombra: o raio corta o plano em x = -4, a luz esta em x = -3 e a caixa comeca em x = -1.
#[test]
fn a_plane_in_a_group_makes_shadow_even_before_its_box() {
    let world = world_of(vec![], vec![Groups::from(vec![Plane::default().into()])]);
    let light = Light::point_light(Tuple::point(-3., -0.2, 0.), Color::white());
    assert!(world.is_shadowed(Tuple::point(-6., 0.4, 0.), light));
}

// Passo 3 (D-37): daqui para baixo, as conferencias que entraram depois da revisao da P1. Cada uma pega
// um erro que passava pelos 228 testes.

#[test]
fn every_pixel_is_painted_in_any_image_size() {
    let ball = moved(Sphere::default().into(), Matrix::scaling(Tuple::vector(20., 20., 20.)));
    let world = world_of(vec![ball], vec![]);
    // Passo 3 (D-39): com largura ou altura 0, o render sai vazio, sem quebrar; quem quebra e o PNG, como antes.
    for (width, height) in [(0, 0), (0, 5), (5, 0), (1, 1), (1, 7), (7, 1), (3, 17), (17, 3), (5, 9)] {
        let camera = Camera::new(width, height, 1.);
        let canvas = camera.render(world.clone());
        for x in 0..width {
            for y in 0..height {
                let expected = world.color_at(camera.ray_from_pixel(x, y), 4);
                assert_eq!(canvas.get_pixel_color(x, y), expected, "{width}x{height}, pixel {x},{y}");
            }
        }
    }
}

// Passo 3 (D-39): 2^32 x 2^32 da a volta e vira 0 pixel. A mensagem e conferida porque, em debug, a propria
// multiplicacao quebraria; em release, ela passa calada.
#[test]
#[should_panic(expected = "imagem grande demais: 4294967296 x 4294967296 pixels")]
fn an_image_too_big_to_count_breaks_with_a_clear_message() {
    renderer::canvas::Canvas::new(1 << 32, 1 << 32);
}

// Passo 3 (D-37): o atalho da P3 so vale para a identidade exata, e a normal sai com comprimento 1.
#[test]
fn only_the_exact_identity_may_skip_the_transform() {
    let down = |x: f64, y: f64| Ray::new(Tuple::point(x, y, 0.), Tuple::vector(0., -1., 0.));
    // Menor que EPSILON: "quase igual" chamaria de identidade.
    let small = shift(0., 0.000004, 0.);
    assert_eq!(moved(Plane::default().into(), small).intersect(down(0., 1.)).data[0].t, 1. - 0.000004);
    let mut group = Groups::from(vec![Plane::default().into()]);
    group.transform = small;
    assert_eq!(group.intersect(down(0., 1.)).data[0].t, 1. - 0.000004);
    // Diagonal 1 e sem translacao, mas inclinado.
    let leaning = Matrix::shearing(0., 0., 1., 0., 0., 0.);
    assert_equivalent!(moved(Plane::default().into(), leaning).intersect(down(2., 5.)).data[0].t, 3.);
    for shape in [Object::from(Cone::default()), Cylinder::default().into(), Cube::default().into()] {
        assert_equivalent!(shape.normal_at(Tuple::point(0.9, 0.5, 0.2)).length(), 1.);
    }
}

#[test]
fn each_light_has_its_own_shadow() {
    let blocker = moved(Sphere::default().into(), shift(0., 5., -5.));
    let color = |lights: Vec<Light>| {
        let mut world = world_of(vec![Sphere::default().into(), blocker], vec![]);
        world.lights = lights;
        world.color_at(Ray::new(Tuple::point(0., 0., -5.), Tuple::vector(0., 0., 1.)), 1)
    };
    let light = |x: f64, y: f64, z: f64| Light::point_light(Tuple::point(x, y, z), Color::white());
    // Livre, tapada e atras da superficie, em todos os pares e ordens.
    let lights = [light(3., 0., -9.), light(0., 10., -9.), light(0., 0., 9.)];
    for a in lights {
        for b in lights {
            assert_equivalent!(color(vec![a, b]), color(vec![a]) + color(vec![b]));
        }
    }
}

#[test]
fn shadow_looks_at_every_t_of_every_object() {
    let shadowed = |world: World, point: f64| world.is_shadowed(Tuple::point(0., 0., point), lamp(9.));
    // De dentro da forma, o primeiro `t` fica atras do ponto e o segundo tapa a luz.
    let mut can = Cylinder::default();
    (can.minimum, can.maximum, can.closed) = (-1., 1., true);
    for shape in [Object::from(Sphere::default()), Cube::default().into(), can.into()] {
        assert!(shadowed(world_of(vec![shape], vec![]), 0.1));
        assert!(shadowed(world_of(vec![], vec![Groups::from(vec![shape])]), 0.1));
    }
    // Uma parede depois da luz nao encerra a busca: a outra tapa a luz.
    let (far, near) = (wall(20.), wall(5.));
    let group = |object: Object| Groups::from(vec![object]);
    assert!(shadowed(world_of(vec![far, near], vec![]), 1.));
    assert!(shadowed(world_of(vec![near, far], vec![]), 1.));
    assert!(shadowed(world_of(vec![], vec![Groups::from(vec![far, near])]), 1.));
    assert!(shadowed(world_of(vec![], vec![group(far), group(near)]), 1.));
    assert!(shadowed(world_of(vec![far], vec![group(near)]), 1.));
    assert!(shadowed(world_of(vec![near], vec![group(far)]), 1.));
}

#[test]
fn objects_and_groups_compete_for_the_same_hit() {
    let ray = Ray::new(Tuple::point(0., 0., 1.), Tuple::vector(0., 0., 1.));
    let color = |object: f64, group: f64| {
        world_of(vec![painted(wall(object), red())], vec![Groups::from(vec![painted(wall(group), blue())])]).color_at(ray, 1)
    };
    assert_equivalent!(color(3., 5.), red());
    assert_equivalent!(color(5., 3.), blue());
    assert_equivalent!(color(5., 5.), red()); // empate: o objeto vem antes do grupo
}

#[test]
fn a_scaled_group_keeps_the_distances_of_the_world() {
    for size in [0.25, 4.] {
        let mut group = Groups::from(vec![moved(wall(0.), shift(0., 0., 5. / size))]);
        group.transform = Matrix::scaling(Tuple::vector(size, size, size));
        let ray = Ray::new(Tuple::point(0., 0., 1.), Tuple::vector(0., 0., 1.));
        assert_equivalent!(group.intersect(ray).data[0].t, 4.);
        let world = world_of(vec![], vec![group]);
        assert!(world.is_shadowed(Tuple::point(0., 0., 1.), lamp(6.)));
        assert!(!world.is_shadowed(Tuple::point(0., 0., 1.), lamp(4.)));
    }
}

// Passo 3 (D-37): `n1` e `n2` precisam da lista inteira, inclusive do que ficou atras do olho.
#[test]
fn from_inside_the_glass_a_slanted_ray_is_fully_reflected() {
    let mut glass = Material::glass();
    (glass.ambient, glass.diffuse, glass.specular, glass.reflective) = (0., 0., 0., 0.);
    let mut ball = Object::from(Sphere::default());
    ball.set_material(glass);
    let world = world_of(vec![ball, painted(wall(5.), red())], vec![]);
    let look = |y: f64| world.color_at(Ray::new(Tuple::point(0., y, 0.), Tuple::vector(0., 0., 1.)), 4);
    assert_equivalent!(look(0.), red());
    assert_equivalent!(look(0.8), Color::black());
}

// Passo 3 (D-43): quem ignora o transform de um subgrupo passava por todos os testes e pela regua.
#[test]
fn a_subgroup_keeps_its_own_transform_inside_the_group() {
    let mut subgroup = Groups::from(vec![painted(Sphere::default().into(), red())]);
    subgroup.transform = shift(5., 0., 0.);
    let mut group = Groups::from_subgroups(vec![subgroup]);
    group.transform = shift(0., 3., 0.);
    let ray = Ray::new(Tuple::point(5., 3., -5.), Tuple::vector(0., 0., 1.));
    assert_eq!(group.intersect(ray).data.iter().map(|x| x.t).collect::<Vec<_>>(), vec![4., 6.]);
    // Pelo mundo tambem: a cor e a sombra podem ter caminho proprio.
    let world = world_of(vec![], vec![group]);
    assert_equivalent!(world.color_at(ray, 1), red());
    assert!(world.is_shadowed(ray.origin, Light::point_light(Tuple::point(5., 3., 9.), Color::white())));
}

// Passo 3 (D-43): a ultima linha da matriz so mexe no `w`, e a conta da esfera usa o `w`.
#[test]
fn the_last_row_also_decides_if_it_is_the_identity() {
    let mut almost = Matrix::identity();
    almost.data[3][0] = 0.25;
    let ray = Ray::new(Tuple::point(0.5, 0., -5.), Tuple::vector(0., 0., 1.));
    let hits = moved(Sphere::default().into(), almost).intersect(ray).data;
    // A inversa tira 0,25 * 0,5 do `w` da origem.
    let half = (1. - 0.5f64.powi(2) - 0.125f64.powi(2)).sqrt();
    assert_equivalent!(hits[0].t, 5. - half);
    assert_equivalent!(hits[1].t, 5. + half);
}

// Passo 3 (D-43): com a conta exatamente 0, a luz nao esta atras: nao ha difusa, mas ainda ha brilho.
#[test]
fn a_light_exactly_level_with_the_surface_still_shines() {
    let mut material = Material::phong();
    material.shininess = 1.;
    let mut floor = Object::from(Plane::default());
    floor.set_material(material);
    let ray = Ray::new(Tuple::point(-1., 1., 0.), Tuple::vector(1., -1., 0.).normalize());
    let xs = floor.intersect(ray);
    let comps = xs.hit().unwrap().prepare_computations(ray, &xs);
    let light = Light::point_light(Tuple::point(4., comps.over_point.y, 0.), Color::white());
    assert_eq!((light.position - comps.over_point).normalize().dot(comps.normal_v), 0., "a conta precisa dar exatamente 0");
    let mut world = world_of(vec![floor], vec![]);
    world.lights = vec![light];
    // Ambiente 0,1 mais brilho 0,9 vezes o cosseno de 45 graus.
    assert_equivalent!(world.color_at(ray, 1).red, 0.1 + 0.9 * std::f64::consts::FRAC_1_SQRT_2);
}

// Passo 3 (D-37): o limite da P4 e zero. A luz quase rente ainda ilumina: 0,5 de altura em 1000 de distancia.
#[test]
fn a_grazing_light_still_lights_the_surface() {
    let mut floor = Object::from(Plane::default());
    let mut material = glow(Color::white());
    (material.ambient, material.diffuse) = (0., 1.);
    floor.set_material(material);
    let mut world = world_of(vec![floor], vec![]);
    world.lights = vec![Light::point_light(Tuple::point(1000., 0.5, 0.), Color::white())];
    let red = world.color_at(Ray::new(Tuple::point(0., 1., 0.), Tuple::vector(0., -1., 0.)), 1).red;
    assert!((red - 0.0005).abs() < 0.0000001, "{red}");
}

/// Passo 3 (D-37): copia congelada da conta da inversa em `387e27a`, antes da P7. Nao chama nada de
/// `src/matrix.rs`, porque o esperado nao pode sair do codigo testado. **Nao acompanha mudanca la.**
fn frozen_inverse(m: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let without = |skip: usize| { let mut kept = (0..4).filter(move |i| *i != skip); [(); 3].map(|_| kept.next().unwrap()) };
    let cofactor = |row: usize, column: usize| {
        let ([a, b, c], [i, j, k]) = (without(row), without(column));
        let minor = ((m[a][i] * ((m[b][j] * m[c][k]) - (m[b][k] * m[c][j])))
            + (m[a][j] * -((m[b][i] * m[c][k]) - (m[b][k] * m[c][i]))))
            + (m[a][k] * ((m[b][i] * m[c][j]) - (m[b][j] * m[c][i])));
        if (row + column) % 2 == 0 { minor } else { -minor }
    };
    let determinant = (((m[0][0] * cofactor(0, 0)) + (m[0][1] * cofactor(0, 1))) + (m[0][2] * cofactor(0, 2))) + (m[0][3] * cofactor(0, 3));
    let mut inverse = [[0.; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            inverse[column][row] = cofactor(row, column) / determinant;
        }
    }
    inverse
}

#[test]
fn the_inverse_has_the_same_bits_as_the_frozen_math() {
    let mut seed = 11;
    for i in 0..500 {
        let mut m = Matrix::identity();
        for row in 0..4 {
            for column in 0..4 {
                if row < 3 || i % 2 == 1 { m.data[row][column] = random(&mut seed) * 5.; }
            }
        }
        let (inverse, expected) = (m.inverse().data, frozen_inverse(m.data));
        for row in 0..4 {
            for column in 0..4 {
                assert_eq!(inverse[row][column].to_bits(), expected[row][column].to_bits(), "matriz {i}, linha {row}, coluna {column}");
            }
        }
    }
}

// Passo 3 (D-44): daqui ao fim, os t esperados sao numeros fixos, calculados a mao. Comparar each_t com
// local_intersect nao basta, porque um usa o outro: os dois errariam juntos.
fn ray(origin: [f64; 3], direction: [f64; 3]) -> Ray {
    let ([x, y, z], [dx, dy, dz]) = (origin, direction);
    Ray::new(Tuple::point(x, y, z), Tuple::vector(dx, dy, dz))
}

fn each(shape: &impl Intersectable, ray: Ray) -> Vec<f64> {
    let mut list = vec![];
    shape.each_t(ray, &mut |t| list.push(t));
    list
}

/// Confere os t, na ordem, pelos tres caminhos: a forma, `Object`, e a lista de `local_intersect`.
fn check<S: Intersectable + Into<Object> + Copy>(name: &str, shape: S, ray: Ray, expected: &[f64]) {
    let object: Object = shape.into();
    assert_eq!(each(&shape, ray), expected, "{name}: each_t da forma");
    assert_eq!(each(&object, ray), expected, "{name}: each_t de Object");
    let list: Vec<f64> = object.local_intersect(ray).data.iter().map(|hit| hit.t).collect();
    assert_eq!(list, expected, "{name}: local_intersect");
}

fn closed_cylinder(minimum: f64, maximum: f64) -> Cylinder {
    let mut cylinder = Cylinder::default();
    (cylinder.minimum, cylinder.maximum, cylinder.closed) = (minimum, maximum, true);
    cylinder
}

fn closed_cone(minimum: f64, maximum: f64) -> Cone {
    let mut cone = Cone::default();
    (cone.minimum, cone.maximum, cone.closed) = (minimum, maximum, true);
    cone
}

#[test]
fn each_shape_gives_every_t_in_the_expected_order() {
    let (forward, far) = ([0., 0., 1.], [9., 9., -5.]);

    let sphere = Sphere::new(Tuple::point(0., 0., 1.), 1.);
    check("esfera", sphere, ray([0., 0., -5.], forward), &[5., 7.]);
    check("esfera, raio fora", sphere, ray(far, forward), &[]);
    check("esfera, tangente", sphere, ray([1., 0., -5.], forward), &[6., 6.]);

    let plane = Plane::default();
    check("plano", plane, ray([0., 10., 0.], [0., -2., 0.]), &[5.]);
    check("plano, no limite do paralelo", plane, ray([0., -EPSILON, 0.], [1., EPSILON, 0.]), &[1.]);
    check("plano, logo abaixo do limite", plane, ray([0., -EPSILON, 0.], [1., EPSILON * 0.999, 0.]), &[]);
    check("plano, raio que nasce nele", plane, ray([0., 0., 0.], [0., -2., 0.]), &[0.]);
    check("plano, raio paralelo", plane, ray([0., 10., 0.], forward), &[]);

    let cube = Cube::new(Tuple::point(0., 0., 0.), Tuple::point(2., 3., 4.));
    check("cubo, eixo x", cube, ray([-5., 0., 0.], [1., 0., 0.]), &[3., 7.]);
    check("cubo, eixo y", cube, ray([0., -5., 0.], [0., 1., 0.]), &[2., 8.]);
    check("cubo, eixo z", cube, ray([0., 0., -5.], forward), &[1., 9.]);
    check("cubo, raio fora", cube, ray(far, forward), &[]);

    let triangle = Triangle::new(Tuple::point(0., 0., 0.), Tuple::point(1., 0., 0.), Tuple::point(0., 1., 0.));
    for (x, y) in [(0.25, 0.25), (0., 0.), (1., 0.), (0., 1.), (0.5, 0.5)] {
        check(&format!("triangulo em {x}, {y}"), triangle, ray([x, y, -5.], forward), &[5.]);
    }
    for (x, y) in [(-0.25, 0.25), (0.25, -0.25), (0.75, 0.75), (1.25, 0.)] {
        check(&format!("triangulo, fora em {x}, {y}"), triangle, ray([x, y, -5.], forward), &[]);
    }

    // A tampa de baixo sai antes da de cima, e as tampas saem depois da lateral, mesmo com t menor.
    let cylinder = closed_cylinder(-1., 1.);
    check("cilindro, lateral", cylinder, ray([0., 0., -5.], forward), &[4., 6.]);
    check("cilindro, paralelo ao eixo", cylinder, ray([0., 3., 0.], [0., -1., 0.]), &[4., 2.]);
    check("cilindro, lateral e tampa", cylinder, ray([0., 2., 0.], [0.5, -1., 0.]), &[2., 1.]);
    check("cilindro, raio fora", cylinder, ray(far, forward), &[]);
    check("cilindro, tangente", cylinder, ray([1., 0., -5.], forward), &[5., 5.]);
    check("cilindro, acima", cylinder, ray([0., 2., -5.], forward), &[]);
    check("cilindro, abaixo", cylinder, ray([0., -2., -5.], forward), &[]);

    let cone = closed_cone(-1., 1.);
    check("cone, lateral", cone, ray([0., 0.5, -5.], forward), &[4.5, 5.5]);
    check("cone, pelo eixo", cone, ray([0., 3., 0.], [0., -1., 0.]), &[3., 3., 4., 2.]);
    check("cone, acima", cone, ray([0., 2., -5.], forward), &[]);
    check("cone, abaixo", cone, ray([0., -2., -5.], forward), &[]);

    // O raio que ja passou da forma, ou nasce dentro dela: o t negativo tambem sai. O vidro precisa dele.
    let (inside, behind) = ([0., 0., 0.], [0., 0., 5.]);
    check("esfera, de dentro", sphere, ray([0., 0., 1.], forward), &[-1., 1.]);
    check("esfera, atras", sphere, ray(behind, forward), &[-5., -3.]);
    check("plano, atras", plane, ray([0., -10., 0.], [0., -2., 0.]), &[-5.]);
    check("cubo, de dentro", cube, ray(inside, [1., 0., 0.]), &[-2., 2.]);
    check("cubo, atras", cube, ray([5., 0., 0.], [1., 0., 0.]), &[-7., -3.]);
    check("triangulo, atras", triangle, ray([0.25, 0.25, 5.], forward), &[-5.]);
    check("cilindro, de dentro", cylinder, ray(inside, forward), &[-1., 1.]);
    check("cilindro, atras", cylinder, ray(behind, forward), &[-6., -4.]);
    check("cilindro, tampas atras", cylinder, ray([0., -3., 0.], [0., -1., 0.]), &[-2., -4.]);
    check("cone, de dentro", cone, ray([0., 0.5, 0.], forward), &[-0.5, 0.5]);
    check("cone, atras", cone, ray([0., 0.5, 5.], forward), &[-5.5, -4.5]);
    check("cone, lateral e tampas atras", cone, ray([0., -3., 0.], [0., -1., 0.]), &[-3., -3., -2., -4.]);

    // So aqui o esperado vem da lista: no raio paralelo a lateral do cone o t de hoje e errado (defeito
    // conhecido, passo 5), e um numero fixo gravaria o erro como certo.
    // Passo 3 (D-46): a contagem 1 tambem so vale por causa de um defeito: a tampa de cima e menor do que devia
    // em y = 9. Com a tampa certa o raio a toca, e sao 2: rever no passo 5.
    let (open, parallel) = (closed_cone(-9., 9.), ray([0., 0., -5.], [0., 1., 1.]));
    let list: Vec<f64> = open.local_intersect(parallel).data.iter().map(|hit| hit.t).collect();
    assert_eq!(list.len(), 1, "cone, paralelo a lateral");
    assert_eq!(each(&open, parallel), list, "cone, paralelo a lateral: each_t da forma");
    assert_eq!(each(&Object::from(open), parallel), list, "cone, paralelo a lateral: each_t de Object");

    // Com NaN, each_t entrega o NaN, sem calar. So aqui: a lista quebra ao ordenar dois t quando um e NaN.
    assert!(matches!(each(&plane, ray([0., 1., 0.], [0., f64::NAN, 0.]))[..], [t] if t.is_nan()), "plano com NaN");
    let corner = each(&Cube::default(), ray([1., 1., 1.], [0., 0., 0.]));
    assert!(matches!(corner[..], [_, t] if t.is_nan()), "cubo com NaN: {corner:?}");
}

#[test]
fn a_cone_tests_its_caps_only_when_the_side_math_reaches_the_end() {
    // O raio corre sobre a lateral: a conta para, e as tampas nao entram. Testadas fora de hora, dariam -2 e 0.
    check("raio sobre a lateral", closed_cone(-1., 1.), ray([1., 1., 0.], [1., 1., 0.]), &[]);
    // O raio erra a lateral perto da tampa de cima. Testada fora de hora, ela daria 0.
    // So tem forca enquanto a tampa do cone for maior do que devia (defeito conhecido, passo 5). Com a tampa
    // certa, este raio nao a toca em nenhuma hora: rever este caso la.
    check("raio que erra a lateral", closed_cone(-0.5, 0.5), ray([0.6, 0.5, 0.], [0., 0.1, 1.]), &[]);
}

#[test]
fn a_ray_that_misses_the_cylinder_side_never_touches_its_caps() {
    // Raio na quina da tampa, achado pelo revisor da P5a: a lateral diz que errou por 7e-15, e a conta da
    // tampa, sozinha, aceitaria t = 3. Na conta exata ele toca a quina por um fio: o [] e a resposta da conta de
    // antes da P5a, que nao pode mudar.
    let corner = ray([0.8977832265025368, 0.720805929620788, -3.032158517988579],
        [0.03388088384809683, -0.07360197654026268, 0.9994258780468274]);
    check("quina da tampa", closed_cylinder(-1., 0.5), corner, &[]);
}

#[test]
fn a_hit_carries_its_own_object_with_material_and_normals() {
    let forward = ray([0.25, 0.25, -5.], [0., 0., 1.]);
    let down = ray([0.25, 5., 0.25], [0., -1., 0.]);
    let (point, vector) = (Tuple::point, Tuple::vector);
    let normals = [vector(1., 0., 0.), vector(0., 1., 0.), vector(0., 0., -1.)];
    let smooth = Triangle::smooth(point(0., 0., 0.), point(1., 0., 0.), point(0., 1., 0.), normals[0], normals[1], normals[2]);

    // Nenhum campo fica no valor padrao, senao um acerto com a forma padrao passaria.
    let at = point(0.5, 0.5, 0.5);
    let shapes: [(&str, Object, Ray, usize); 8] = [
        ("esfera", Sphere::new(point(0., 0., 1.), 4.).into(), forward, 2),
        ("plano", Plane::new(point(0., 0., 3.)).into(), down, 1),
        ("cubo", Cube::new(at, point(1., 2., 3.)).into(), forward, 2),
        ("cilindro, lateral", Cylinder { origin: at, ..closed_cylinder(-1., 1.) }.into(), forward, 2),
        ("cilindro, tampas", Cylinder { origin: at, ..closed_cylinder(-1., 1.) }.into(), down, 2),
        ("cone, lateral", Cone { origin: at, ..closed_cone(-1., 1.) }.into(), ray([0., 0.5, -5.], [0., 0., 1.]), 2),
        ("cone, lateral e tampas", Cone { origin: at, ..closed_cone(-1., 1.) }.into(), down, 4),
        ("triangulo suave", smooth.into(), forward, 1),
    ];
    for (name, shape, ray, hits) in shapes {
        let object = moved(painted(shape, Color::new(0.2, 0.4, 0.6)), shift(1., 2., 3.));
        let list = object.local_intersect(ray).data;
        assert_eq!(list.len(), hits, "{name}");
        for hit in list {
            assert_eq!(hit.object.material().color, Color::new(0.2, 0.4, 0.6), "{name}: material");
            assert_eq!(hit.object.transform(), shift(1., 2., 3.), "{name}: transform");
            assert_eq!(hit.object, object, "{name}: o objeto inteiro");
            if let Object::Triangle(triangle) = hit.object {
                assert_eq!(triangle.normals, Some(normals), "{name}: normais");
            }
        }
    }
}

// Passo 3 (D-46): daqui ao fim, os erros que so o comparador da P5b pegava, e ele nao roda no CI. Os t sao
// calculados a mao. O cone vai de y = -1 a 1 porque nessas duas alturas a tampa de hoje tem o raio certo; nas
// outras, nao (defeito conhecido, passo 5).
#[test]
fn caps_are_hit_by_a_rising_ray_too() {
    let (cylinder, cone) = (closed_cylinder(-1., 1.), closed_cone(-1., 1.));
    // Cada raio sobe inclinado para x e para z, e tambem quatro vezes mais devagar: ai cada t e quatro vezes maior.
    for (axis, speed) in [("x", 1.), ("x", 0.25), ("z", 1.), ("z", 0.25)] {
        let rising = |side: f64, y: f64, lean: f64| {
            let (lean, up) = (lean * speed, speed);
            if axis == "x" { ray([side, y, 0.], [lean, up, 0.]) } else { ray([0., y, side], [0., up, lean]) }
        };
        let verify = |name: &str, shape: Object, ray: Ray, expected: &[f64]| {
            let expected: Vec<f64> = expected.iter().map(|t| t / speed).collect();
            check(&format!("{name}, para {axis}, velocidade {speed}"), shape, ray, &expected);
        };
        verify("cilindro, subindo pelo eixo", cylinder.into(), rising(0., -3., 0.), &[2., 4.]);
        verify("cilindro, subindo, tampa de baixo e lateral", cylinder.into(), rising(0., -2., 0.5), &[2., 1.]);
        verify("cilindro, subindo pelas duas tampas", cylinder.into(), rising(0., 0., 0.5), &[-1., 1.]);
        // No eixo, a lateral e tocada duas vezes na ponta, em t = 3.
        verify("cone, subindo pelo eixo", cone.into(), rising(0., -3., 0.), &[3., 3., 2., 4.]);
        verify("cone, subindo, tampa de baixo e lateral", cone.into(), rising(0., -1.5, 0.5), &[1., 0.5]);
        verify("cone, subindo, lateral e tampa de cima", cone.into(), rising(-0.75, 0., 0.5), &[0.5, 1.]);
    }
}

// Passo 3 (D-46): paralelo a uma lateral, o raio toca a outra uma vez so, e pode tocar uma tampa. Ele nasce
// em cima da lateral porque ali o t certo e 0. Longe dela, o t de hoje e errado (defeito conhecido, passo 5).
#[test]
fn a_ray_parallel_to_the_cone_side_still_reaches_the_cap() {
    let cone = closed_cone(-1., 1.);
    // Cada raio passa pelo centro da tampa, em t = 0,5 ou -0,5. O sinal e o do `b` da conta.
    check("tampa de baixo, b > 0", cone, ray([0., -0.5, 0.5], [0., 1., 1.]), &[0., -0.5]);
    check("tampa de baixo, b < 0", cone, ray([0., -0.5, 0.5], [0., -1., -1.]), &[0., 0.5]);
    check("tampa de cima, b > 0", cone, ray([0.5, 0.5, 0.], [1., -1., 0.]), &[0., -0.5]);
    check("tampa de cima, b < 0", cone, ray([0.5, 0.5, 0.], [-1., 1., 0.]), &[0., 0.5]);
    // Longe da lateral, so o que ja e certo hoje: um acerto, do lado certo do raio. O valor fica para o passo 5.
    let side = |z: f64| each(&Cone::default(), ray([0., 0., z], [0., 1., 1.]));
    assert!(matches!(side(-5.)[..], [t] if t > 0.), "lateral a frente, b < 0: {:?}", side(-5.));
    assert!(matches!(side(5.)[..], [t] if t < 0.), "lateral atras, b > 0: {:?}", side(5.));
}

// Passo 3 (D-46): os outros casos do triangulo olham todos para +z.
#[test]
fn a_triangle_is_hit_from_both_faces() {
    let (a, b, c) = (Tuple::point(0., 0., 0.), Tuple::point(1., 0., 0.), Tuple::point(0., 1., 0.));
    let normal = Tuple::vector(0., 0., -1.);
    for (name, triangle) in [("comum", Triangle::new(a, b, c)), ("suave", Triangle::smooth(a, b, c, normal, normal, normal))] {
        for (z, direction) in [(-5., 1.), (5., -1.)] {
            let look = |x: f64, y: f64| ray([x, y, z], [0., 0., direction]);
            for (x, y) in [(0.25, 0.25), (0., 0.), (1., 0.), (0., 1.), (0.5, 0.5)] {
                check(&format!("triangulo {name} em {x}, {y}, olhando para z {direction}"), triangle, look(x, y), &[5.]);
            }
            for (x, y) in [(-0.25, 0.25), (0.25, -0.25), (0.75, 0.75), (1.25, 0.)] {
                check(&format!("triangulo {name}, fora em {x}, {y}, olhando para z {direction}"), triangle, look(x, y), &[]);
            }
        }
    }
}

// Passo 3 (D-46): como no livro, a lateral nao inclui a altura do limite, e a tampa inclui a borda.
#[test]
fn the_cone_rim_belongs_to_the_cap_and_not_to_the_side() {
    let open = |minimum: f64, maximum: f64| Cone { closed: false, ..closed_cone(minimum, maximum) };
    for y in [1., -1.] {
        let level = |y: f64| ray([0., y, -5.], [0., 0., 1.]);
        check(&format!("lateral em y = {y}, longe do limite"), open(-2., 2.), level(y), &[4., 6.]);
        check(&format!("lateral em y = {y}, no limite"), open(-1., 1.), level(y), &[]);
        let inside = y * (1. - 1e-9);
        assert_eq!(each(&open(-1., 1.), level(inside)).len(), 2, "lateral em y = {y}, logo antes do limite");
    }
    let cone = closed_cone(-1., 1.);
    check("borda das duas tampas, descendo", cone, ray([1., 3., 0.], [0., -1., 0.]), &[4., 2.]);
    check("borda das duas tampas, subindo", cone, ray([1., -3., 0.], [0., 1., 0.]), &[2., 4.]);
    // Um quarto de EPSILON: ao quadrado, ainda e menos que EPSILON. Uma folga na borda apareceria aqui.
    check("logo fora da borda", cone, ray([1. + EPSILON / 4., 3., 0.], [0., -1., 0.]), &[]);
}

// Passo 3 (D-46): a cor nao mostra este erro, porque o render so pergunta pelo primeiro acerto com aquele t.
// Aqui a pergunta e por todos, inclusive o segundo.
#[test]
fn two_glasses_at_the_same_t_keep_their_own_indexes() {
    let glass = |ball: Sphere, index: f64| {
        let mut material = Material::glass();
        material.reflactive_index = index;
        let mut ball = Object::from(ball);
        ball.set_material(material);
        ball
    };
    // Sem transform, o que separa uma bola da outra e so o centro.
    let plain = |center: f64, index: f64| glass(Sphere::new(Tuple::point(0., 0., center), 1.), index);
    let eye = ray([0., 0., 0.], [0., 0., 1.]);
    // Cada linha: t, objeto, e os indices antes e depois daquela superficie. O ar e 1.
    let verify = |name: &str, list: [(f64, &Object, f64, f64); 4]| {
        let hits: Vec<Hit> = list.iter().map(|&(t, object, ..)| Hit { t, object }).collect();
        let copies = Intersections { data: list.iter().map(|&(t, object, ..)| Intersection::new(t, *object)).collect() };
        for (i, &(.., n1, n2)) in list.iter().enumerate() {
            let comps = hits[i].prepare_computations(eye, &hits);
            assert_eq!((comps.n1, comps.n2), (n1, n2), "{name}, acerto {i}, por Hit");
            let comps = copies.data[i].prepare_computations(eye, &copies);
            assert_eq!((comps.n1, comps.n2), (n1, n2), "{name}, acerto {i}, por Intersection");
        }
    };
    // O mesmo vidro nas duas bolas tambem: o que separa uma da outra e o objeto, e nao o material.
    for (a, b) in [(1.5, 2.), (1.5, 1.5)] {
        let (first, second) = (&plain(2., a), &plain(4., b));
        verify("encostadas", [(1., first, 1., a), (3., first, a, 1.), (3., second, 1., b), (5., second, b, 1.)]);
        let (outer, inner) = (&moved(plain(0., a), shift(0., 0., 3.) * Matrix::scaling(Tuple::vector(2., 2., 2.))), &moved(plain(0., b), shift(0., 0., 2.)));
        verify("uma dentro da outra", [(1., outer, 1., a), (1., inner, a, b), (3., inner, b, a), (5., outer, a, 1.)]);
        // Sem empate: tirar da conta o ultimo vidro, e nao o que o raio deixou, passava pelos testes e muda o cap12.
        let (first, second) = (&plain(2., a), &plain(3., b));
        verify("cruzadas", [(1., first, 1., a), (2., second, a, b), (3., first, b, b), (4., second, b, 1.)]);
    }
}

/// Grupo com filhos e subgrupos. Cada lista comeca por uma parede preta la atras, em z = 9, para os dois nao serem
/// os primeiros. Nenhum construtor monta filhos e subgrupos juntos, entao a caixa e somada aqui.
fn mixed(child: Object, grandchild: Object) -> Groups {
    let far = painted(wall(9.), Color::black());
    let mut group = Groups::from(vec![far, child]);
    for subgroup in [Groups::from(vec![far]), Groups::from(vec![grandchild])] {
        group.local_bounds = group.local_bounds.union(subgroup.bounds());
        group.subgroups.push(subgroup);
    }
    group
}

// Passo 3 (D-46): no empate ganha o primeiro da lista, e os filhos entram antes dos subgrupos (D-27).
#[test]
fn on_a_tie_the_child_comes_before_the_subgroup() {
    let eye = ray([0., 0., 1.], [0., 0., 1.]);
    for (name, child, grandchild) in [("vermelho", red(), blue()), ("azul", blue(), red())] {
        let group = mixed(painted(wall(5.), child), painted(wall(5.), grandchild));
        // O caminho antigo serve de gabarito, e tem de dar o mesmo dono.
        let first = group.intersect(eye).data[0].object.material().color;
        assert_eq!(first, child, "filho {name}, subgrupo na mesma distancia: lista");
        let color = world_of(vec![], vec![group]).color_at(eye, 1);
        assert!(color.equivalent(child), "filho {name}, subgrupo na mesma distancia: cor {color:?}");
    }
}

#[test]
fn a_group_uses_its_children_and_its_subgroups() {
    let eye = ray([0., 0., 1.], [0., 0., 1.]);
    for (child, grandchild, nearest) in [(3., 5., red()), (5., 3., blue())] {
        let name = format!("filho em {child}, subgrupo em {grandchild}");
        // O grupo esta 2 adiante: quem usar o raio do mundo dentro dele erra a distancia.
        let mut group = mixed(painted(wall(child - 2.), red()), painted(wall(grandchild - 2.), blue()));
        group.transform = shift(0., 0., 2.);
        let list: Vec<f64> = group.intersect(eye).data.iter().map(|hit| hit.t).collect();
        assert_eq!(list, [2., 4., 10., 10.], "{name}: lista");
        let world = world_of(vec![], vec![group]);
        let color = world.color_at(eye, 1);
        assert!(color.equivalent(nearest), "{name}: cor {color:?}");
        // A luz em 4 fica entre as duas paredes: so a mais perto tapa.
        assert!(world.is_shadowed(eye.origin, lamp(4.)), "{name}: sombra");
        assert!(!world.is_shadowed(eye.origin, lamp(2.)), "{name}: luz livre");
    }
}

// Passo 3 (D-49): daqui para baixo, os erros da sombra que so a caca da P6 pegava, e ela nao roda no CI.

/// As formas com uma face em `y`, no caminho do eixo y: `inside` diz se o corpo fica acima (1) ou abaixo (-1) dela.
/// Todos os numeros sao exatos em binario, e a conta da distancia tambem.
fn faces(y: f64, inside: f64) -> Vec<(&'static str, Object)> {
    let triangle = Triangle::new(Tuple::point(-4., y, -4.), Tuple::point(4., y, -4.), Tuple::point(0., y, 4.));
    vec![
        ("triangulo", triangle.into()),
        ("plano", moved(Plane::default().into(), shift(0., y, 0.))),
        ("esfera", moved(Sphere::default().into(), shift(0., y + inside, 0.))),
        ("cubo", moved(Cube::default().into(), shift(0., y + inside, 0.))),
    ]
}

/// Se ha sombra entre dois pontos do eixo y, com a forma solta e em grupo. As duas respostas tem de ser iguais.
fn shadowed_on_y(name: &str, object: Object, point: f64, light: f64) -> bool {
    let light = Light::point_light(Tuple::point(0., light, 0.), Color::white());
    let [loose, grouped] = [world_of(vec![object], vec![]), world_of(vec![], vec![Groups::from(vec![object])])]
        .map(|world| world.is_shadowed(Tuple::point(0., point, 0.), light));
    assert_eq!(loose, grouped, "{name}: solta e em grupo");
    loose
}

// Com `t <= distancia`, a superficie em que a luz esta encostada taparia a propria luz.
#[test]
fn a_surface_exactly_at_the_light_makes_no_shadow() {
    let hair = 1. / 1048576.;
    for (name, face) in faces(4., 1.) {
        assert!(!shadowed_on_y(name, face, 0., 4.), "{name}: luz na superficie");
        assert!(shadowed_on_y(name, face, 0., 4. + hair), "{name}: luz logo depois da superficie");
    }
}

// Com `t >= 0`, a superficie em que o ponto esta faria sombra nele mesmo.
#[test]
fn a_surface_exactly_at_the_point_makes_no_shadow() {
    let hair = 1. / 1048576.;
    for (name, face) in faces(4., -1.) {
        assert!(!shadowed_on_y(name, face, 4., 9.), "{name}: ponto na superficie");
        assert!(shadowed_on_y(name, face, 4. - hair, 9.), "{name}: ponto logo antes da superficie");
    }
}

// A luz dentro da forma: o raio entra antes dela e sai depois. O `t` da saida nao desfaz a sombra.
#[test]
fn a_light_inside_a_shape_is_blocked_by_its_near_side() {
    let mut can = Cylinder::default();
    (can.minimum, can.maximum, can.closed) = (-1., 1., true);
    for (name, shape) in [("esfera", Object::from(Sphere::default())), ("cubo", Cube::default().into()), ("cilindro", can.into())] {
        for side in [-3., 3.] {
            assert!(shadowed_on_y(name, shape, side, 0.), "{name}, ponto em y = {side}");
        }
    }
}

// A borda da caixa e a superficie sao o mesmo plano, e a luz esta um fio alem dele. A conta da caixa arredonda para
// depois da luz: sem a folga, a malha seria pulada e a sombra, perdida. Nos quatro casos a luz esta mesmo tapada,
// conferido fora daqui com a conta exata, em numeros inteiros. O teste depende do ultimo bit da conta do triangulo:
// se ela for escrita de outro jeito, mesmo certo, ele pode falhar, e os casos tem de ser escolhidos de novo.
#[test]
fn a_mesh_a_hair_before_the_light_keeps_its_shadow() {
    let corner = |p: [f64; 3]| Tuple::point(p[0], p[1], p[2]);
    for (i, ([a, b, c], point, light)) in [
        ([[1.125, -2., 1.5], [2.5, -2., 1.625], [-2.75, -2., -1.625]], [0., 2.625, -5.875], [-0.5895978005306692, -2.0000000000000004, 0.04399966736189754]),
        ([[-1.5, 0.125, 3.5], [-2.5, -3.125, 3.5], [-0.875, 1.875, 3.5]], [-4.875, 2.875, -1.], [-1.537849385711418, -0.03625413195492691, 3.5000000000000004]),
        ([[3.875, 0.125, 2.375], [1.875, 0.125, 0.625], [-2.875, 0.125, -3.]], [-5.625, 4.375, 2.375], [-0.038817451865690425, 0.12499999999999993, -0.8063936509125474]),
        ([[0.375, -1.375, -1.125], [0.5, -1.375, 1.125], [-3.625, -1.375, -1.25]], [1.125, -3.5, -2.875], [-0.8434289297621471, -1.3749999999999998, -0.5696076005369793]),
    ].into_iter().enumerate() {
        let mesh = Groups::from(vec![Triangle::new(corner(a), corner(b), corner(c)).into()]);
        let light = Light::point_light(corner(light), Color::white());
        assert!(world_of(vec![], vec![mesh]).is_shadowed(corner(point), light), "caso {i}: sombra perdida");
    }
}

// Com a luz em NaN ou no infinito, a conta do lado da superficie da NaN. Contar isso como "atras" pularia o raio de
// sombra, e a cor sairia calada. Com NaN, quem quebra e a criacao do raio; com infinito, o `t`.
#[test]
fn a_light_with_a_broken_position_is_not_behind_the_surface() {
    let eye = ray([0., 0., -5.], [0., 0., 1.]);
    for (name, x, expected) in [
        ("luz boa", 0., None),
        ("luz NaN", f64::NAN, Some("Invalid args. to Ray. origin = Tuple::point | direction = Tuple::vector")),
        ("luz no infinito", f64::INFINITY, Some("t NaN no raio de sombra")),
    ] {
        let mut world = world_of(vec![Sphere::default().into()], vec![]);
        world.lights = vec![Light::point_light(Tuple::point(x, 0., -9.), Color::white())];
        let error = catch_unwind(AssertUnwindSafe(|| world.color_at(eye, 1))).err();
        let message = error.as_ref().map(|error| *error.downcast_ref::<&str>().unwrap_or(&"outra quebra"));
        assert_eq!(message, expected, "{name}");
    }
}

// Passo 3 (D-48): transform sem inversa quebra, e continua quebrando com a malha toda depois da luz. Se a caixa dela
// fosse pulada, o erro ficaria calado. O 9,5 fica abaixo de 10, o tamanho ate o qual a caixa pode ser pulada.
#[test]
fn a_mesh_with_a_flattened_part_breaks_even_beyond_the_light() {
    for (name, depth, expected) in [("inteira", 1., None), ("achatada", 0., Some("Its is not invertible"))] {
        let place = shift(0., 0., 9.5) * Matrix::scaling(Tuple::vector(1., 1., depth));
        let (good, child) = (wall(9.5), moved(wall(0.), place));
        let part = || {
            let mut part = Groups::from(vec![wall(0.)]);
            part.transform = place;
            part
        };
        let whole = || Groups::from(vec![good]);
        // A peca vem sozinha, no fim e no comeco: conferir so uma ponta da malha nao basta.
        for (which, mesh) in [
            ("triangulo sozinho", Groups::from(vec![child])),
            ("triangulo no fim", Groups::from(vec![good, child])),
            ("triangulo no comeco", Groups::from(vec![child, good])),
            ("subgrupo sozinho", Groups::from_subgroups(vec![part()])),
            ("subgrupo no fim", Groups::from_subgroups(vec![whole(), part()])),
            ("subgrupo no comeco", Groups::from_subgroups(vec![part(), whole()])),
        ] {
            assert_eq!(shadow_panic(&world_of(vec![], vec![mesh])).as_deref(), expected, "{which}, peca {name}");
        }
    }
}

// Passo 3 (D-47, D-50): guarda a resposta de hoje, nao a da geometria. Com coordenadas de milhares, a conta do
// triangulo erra mais que a da caixa. Pular a caixa daria uma resposta para a malha e outra para o mesmo triangulo
// solto. O teste cobra que as duas sejam iguais, sem dizer qual e a certa: pela geometria exata, a luz esta livre, e
// a conta do triangulo diz que nao. Nao se conhece caso em que o limite de 10 guarde uma sombra que a geometria
// confirme. So vigia enquanto o triangulo solto disser "sombra".
#[test]
fn a_huge_mesh_answers_like_its_loose_triangle() {
    let corner = |p: [f64; 3]| Tuple::point(p[0], p[1], p[2]);
    for (i, ([a, b, c], point, light)) in [
        (
            [[2890.3182902587564, -1562.778490420491, 817.9636658049732], [2154.1755462687934, -2216.79454523497, -1633.3286586770334], [499.94534984785986, -2538.3425434828796, -1635.616748911032]],
            [502.9970078652501, -2537.7549973741534, -1635.6395416707082],
            [502.9688047871719, -2537.7662020443427, -1635.6670247831935],
        ),
        (
            [[-8446.489586952088, 8055.467455967453, 2328.2297430622134], [-4974.352962988654, -2670.538588234007, 4657.655051430474], [402.3897102010092, -1298.3497246830434, -9653.793911628818]],
            [-4959.492173731589, -2671.576807299264, 4622.913451293965],
            [-4960.36169659708, -2673.261477374181, 4626.685509379329],
        ),
        (
            [[-2948.9503112395246, 7391.06001120923, -4503.878172954965], [9416.30595470219, -7391.67228548981, 5644.406712678463], [-5486.537883985508, -7190.77892937417, 2216.6987679328113]],
            [9396.752188866834, -7393.937093260669, 5641.172818177076],
            [9398.00179688861, -7396.95261842064, 5642.9587946916245],
        ),
    ].into_iter().enumerate() {
        let huge: Object = Triangle::new(corner(a), corner(b), corner(c)).into();
        let light = Light::point_light(corner(light), Color::white());
        let loose = world_of(vec![huge], vec![]).is_shadowed(corner(point), light);
        let mesh = world_of(vec![], vec![Groups::from(vec![huge])]).is_shadowed(corner(point), light);
        assert_eq!(mesh, loose, "caso {i}: malha e triangulo solto");
    }
}

// Passo 3 (D-51): guarda o limite de hoje, 0,00001, sem dizer se ele e o melhor. Com o determinante mais perto de zero
// que isso, o programa trata a matriz como sem inversa; exatamente no limite, ja nao. Desde a P7 o limite esta escrito
// em dois lugares, is_invertible e inverse, e os dois tem de responder igual. O numero vai escrito aqui, e nao EPSILON,
// para a troca dele tambem aparecer. NaN e infinito nao sao "perto de zero": hoje contam como quem tem inversa.
#[test]
fn the_inverse_limit_is_the_same_in_both_places() {
    let limit = 0.00001_f64;
    let (below, above) = (f64::from_bits(limit.to_bits() - 1), f64::from_bits(limit.to_bits() + 1));
    let mut wrong = vec![];
    let mut check = |place: &str, m: Matrix<4>, determinant: f64, invertible: bool| {
        assert!(determinant.is_nan() || m.determinant() == determinant, "o determinante saiu do lugar: {determinant:e}");
        if m.is_invertible() != invertible { wrong.push(format!("is_invertible {place} {determinant:e}")); }
        let broke = catch_unwind(|| m.inverse()).err().map(|e| {
            e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default()
        });
        if broke.as_deref() != (!invertible).then_some("Its is not invertible") { wrong.push(format!("inverse {place} {determinant:e}")); }
    };
    for (place, size, invertible) in [
        ("zero", 0., false), ("no meio", limit / 2., false), ("logo abaixo", below, false),
        ("em cima", limit, true), ("logo acima", above, true), ("longe", 1., true), ("NaN", f64::NAN, true),
    ] {
        for determinant in [size, -size] {
            // A diagonal tem 1 nas outras: o determinante e o proprio numero, sem arredondar. O deslocamento grande nao
            // o muda, e mostra que o limite nao cresce com ele.
            for (i, far) in [(0, 0.), (1, 0.), (2, 0.), (3, 0.), (0, 1e7), (1, 1e7), (2, 1e7)] {
                let mut m = Matrix::translation(Tuple::vector(far, far, far));
                m.data[i][i] = determinant;
                check(&format!("{place} (deslocada {far})"), m, determinant, invertible);
            }
            // Um eixo muito esticado e outro encolhido, em potencias de 2: o determinante continua exato. Mostra que o
            // limite nao cresce com o maior numero da escala, nem recusa um eixo so por ser pequeno.
            for i in 0..4 {
                let (big, mut m) = ((1u64 << 20) as f64, Matrix::identity());
                m.data[i][i] = determinant;
                m.data[(i + 1) % 4][(i + 1) % 4] = big;
                m.data[(i + 2) % 4][(i + 2) % 4] = 1. / big;
                check(&format!("{place} (esticada)"), m, determinant, invertible);
            }
        }
    }
    check("infinito", Matrix::scaling(Tuple::vector(1e200, 1e200, 1.)), f64::INFINITY, true);
    check("infinito", Matrix::scaling(Tuple::vector(-1e200, 1e200, 1.)), f64::NEG_INFINITY, true);
    wrong.dedup();
    assert!(wrong.is_empty(), "limite trocado: {}", wrong.join("; "));
}
