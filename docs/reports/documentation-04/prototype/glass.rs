// Passo 4: o vidro que o raio atravessa (R2) e a sombra que ele faz (R3).
use std::panic::{catch_unwind, AssertUnwindSafe};
use renderer::{color::Color, cube::Cube, groups::Groups, intersection::{Hit, Intersection, Intersections}, lights::Light};
use renderer::{materials::Material, matrix::Matrix, obj::{build_bvh, parse_obj}, object::{Intersectable, Object}};
use renderer::{plane::Plane, ray::Ray, sphere::Sphere, triangle::Triangle, tuple::Tuple, world::World};

/// Cubo de lado 2, com as faces na ordem do OBJ: vistas de fora, no sentido contrario ao relogio.
const CUBE: &str = "v -1 -1 -1\nv 1 -1 -1\nv 1 1 -1\nv -1 1 -1\nv -1 -1 1\nv 1 -1 1\nv 1 1 1\nv -1 1 1\n\
    f 1 4 3 2\nf 5 6 7 8\nf 1 2 6 5\nf 4 8 7 3\nf 1 5 8 4\nf 2 3 7 6\n";

fn p(x: f64, y: f64, z: f64) -> Tuple { Tuple::point(x, y, z) }
fn v(x: f64, y: f64, z: f64) -> Tuple { Tuple::vector(x, y, z) }
fn shift(x: f64, y: f64, z: f64) -> Matrix<4> { Matrix::translation(v(x, y, z)) }
fn scale(x: f64, y: f64, z: f64) -> Matrix<4> { Matrix::scaling(v(x, y, z)) }
fn lamp(x: f64, y: f64, z: f64) -> Light { Light::point_light(p(x, y, z), Color::white()) }
fn placed(mut object: Object, material: Material, transform: Matrix<4>) -> Object {
    object.set_material(material);
    object.set_transform(transform);
    object
}
fn at(mut group: Groups, transform: Matrix<4>) -> Groups { group.transform = transform; group }
fn world(objects: Vec<Object>, groups: Vec<Groups>, light: Light) -> World {
    let mut world = World::new(objects, vec![light]);
    world.groups = groups;
    world
}
fn glass(index: f64, transparency: f64) -> Material {
    let mut material = Material::glass();
    material.diffuse = 0.3;
    material.reflective = 0.4;
    material.transparency = transparency;
    material.reflactive_index = index;
    material
}
/// Chao colorido: a cor diz em que lugar cada raio foi parar.
fn floor() -> Object {
    let mut material = Material::phong();
    material.pattern = Some(renderer::patterns::DefaultPattern::default().into());
    placed(Plane::default().into(), material, shift(0., -3., 0.))
}
fn close(a: Color, b: Color) -> bool {
    [a.red - b.red, a.green - b.green, a.blue - b.blue].iter().all(|d| d.abs() < 1e-6)
}
/// A cor de 900 raios, vindos de dois lados.
fn colors(world: &World) -> Vec<Color> {
    (0..900).map(|i| {
        let (a, b) = ((i % 30) as f64 * 0.13 - 1.87, (i / 30) as f64 * 0.13 - 1.91);
        let eye = if i % 2 == 0 { p(0.3, 2.1, -7.) } else { p(5.2, 3.3, 4.1) };
        world.color_at(Ray::new(eye, (p(a, b, b * 0.31) - eye).normalize()), 5)
    }).collect()
}
fn same_colors(name: &str, mesh: World, shape: World) {
    let wrong = colors(&mesh).into_iter().zip(colors(&shape)).filter(|(a, b)| !close(*a, *b)).count();
    assert_eq!(wrong, 0, "{name}: raios com cor diferente");
}

#[test]
fn a_glass_cube_made_of_triangles_looks_like_the_cube() {
    let light = lamp(-6., 9., -5.);
    let clear = glass(1.5, 0.9);
    let cube = |material: Material, transform: Matrix<4>| placed(Cube::default().into(), material, transform);
    let mesh = |material: Material| build_bvh(parse_obj(CUBE, material));
    let none = Matrix::identity();
    let moved = shift(0.2, 0.1, 0.3) * scale(1.2, 0.7, 0.9);
    same_colors("sem transform", world(vec![floor()], vec![mesh(clear)], light), world(vec![floor(), cube(clear, none)], vec![], light));
    same_colors("grupo com transform", world(vec![floor()], vec![at(mesh(clear), moved)], light), world(vec![floor(), cube(clear, moved)], vec![], light));
    let mirror = scale(-1., 1., 1.);
    same_colors("grupo espelhado", world(vec![floor()], vec![at(mesh(clear), mirror)], light), world(vec![floor(), cube(clear, mirror)], vec![], light));
    let loose: Vec<Object> = [floor()].into_iter().chain(parse_obj(CUBE, clear)).collect();
    same_colors("triangulos soltos", world(loose, vec![], light), world(vec![floor(), cube(clear, none)], vec![], light));
    // Cada triangulo girado meia volta, ou espelhado: o raio do grupo nao serve para saber o lado da face.
    for turn in [scale(-1., 1., -1.), scale(-1., 1., 1.)] {
        let turned = parse_obj(CUBE, clear).into_iter().map(|face| placed(face, clear, turn)).collect::<Vec<_>>();
        same_colors("triangulo com transform proprio", world(vec![floor()], vec![Groups::from(turned)], light), world(vec![floor(), cube(clear, turn)], vec![], light));
    }
}

#[test]
fn two_glass_meshes_are_two_bodies() {
    let light = lamp(-6., 9., -5.);
    let cube = |index: f64, transform: Matrix<4>| placed(Cube::default().into(), glass(index, 0.9), transform);
    let mesh = |index: f64, transform: Matrix<4>| at(build_bvh(parse_obj(CUBE, glass(index, 0.9))), transform);
    let small = scale(0.5, 0.4, 0.6);
    let beside = shift(0.9, 0.3, 0.2);
    for (name, index, other) in [("uma dentro da outra", 1.5, small), ("outro vidro dentro", 2., small), ("cruzadas", 1.5, beside), ("cruzadas, outro vidro", 2., beside)] {
        same_colors(name, world(vec![floor()], vec![mesh(1.5, Matrix::identity()), mesh(index, other)], light),
            world(vec![floor(), cube(1.5, Matrix::identity()), cube(index, other)], vec![], light));
    }
    // Tres cruzadas: sair da primeira nao pode tirar da conta a terceira, que e do mesmo vidro.
    let (second, third) = (shift(0.5, 0.2, 0.3), shift(0.9, 0.4, 0.7));
    same_colors("tres cruzadas", world(vec![floor()], vec![mesh(1.5, Matrix::identity()), mesh(2., second), mesh(1.5, third)], light),
        world(vec![floor(), cube(1.5, Matrix::identity()), cube(2., second), cube(1.5, third)], vec![], light));
}

#[test]
fn the_side_of_the_face_says_if_the_ray_enters_or_leaves() {
    let face = |z: f64, index: f64| placed(Triangle::new(p(-5., -5., z), p(5., -5., z), p(0., 5., z)).into(), glass(index, 1.), Matrix::identity());
    let (a, b, c) = (face(1., 1.5), face(2., 1.5), face(3., 2.));
    let ray = Ray::new(p(0., 0., 0.), v(0., 0., 1.));
    let hit = |t: f64, object, body, entering| Hit { t, object, body, entering };
    let indexes = |hits: &[Hit], i: usize| { let comps = hits[i].prepare_computations(ray, hits); (comps.n1, comps.n2) };
    let closed = [hit(1., &a, 1, true), hit(2., &b, 1, false)];
    assert_eq!([indexes(&closed, 0), indexes(&closed, 1)], [(1., 1.5), (1.5, 1.)], "malha fechada");
    // Copo sem tampa: o raio entra pela boca e sai pela parede.
    assert_eq!(indexes(&[hit(2., &b, 1, false)], 0), (1.5, 1.), "sai por uma face, entrou por um buraco");
    let twice = [hit(1., &a, 1, true), hit(2., &b, 1, true), hit(3., &a, 1, false), hit(4., &b, 1, false)];
    assert_eq!([indexes(&twice, 1), indexes(&twice, 2), indexes(&twice, 3)], [(1.5, 1.5), (1.5, 1.5), (1.5, 1.)], "dois solidos cruzados na mesma malha");
    // Dois vidros no mesmo grupo: o que os separa e o material.
    let mixed = [hit(1., &a, 1, true), hit(2., &c, 1, true), hit(3., &b, 1, false), hit(4., &c, 1, false)];
    assert_eq!([indexes(&mixed, 2), indexes(&mixed, 3)], [(2., 2.), (2., 1.)], "dois vidros no mesmo grupo");
    // Duas bolas de mesmo valor, em dois subgrupos: sao dois corpos.
    let (x, y): (Object, Object) = (placed(Sphere::default().into(), glass(1.5, 1.), Matrix::identity()), placed(Sphere::default().into(), glass(1.5, 1.), Matrix::identity()));
    let equal = [hit(1., &x, 1, false), hit(2., &y, 1, false), hit(3., &x, 1, false), hit(4., &y, 1, false)];
    assert_eq!([0, 1, 2, 3].map(|i| indexes(&equal, i)), [(1., 1.5), (1.5, 1.5), (1.5, 1.5), (1.5, 1.)], "duas formas iguais");
    // A mesma malha em dois grupos: o triangulo e igual, o corpo nao.
    let copies = [hit(1., &a, 1, true), hit(1., &a, 2, true), hit(3., &a, 1, false), hit(4., &c, 3, true)];
    assert_eq!([indexes(&copies, 1), indexes(&copies, 2), indexes(&copies, 3)], [(1.5, 1.5), (1.5, 1.5), (1.5, 2.)], "a mesma malha duas vezes");
}

#[test]
fn the_old_path_refuses_a_glass_mesh() {
    let face = parse_obj(CUBE, glass(1.5, 1.))[0];
    let ray = Ray::new(p(0., 0., -5.), v(0., 0., 1.));
    let ask = |material: Material| catch_unwind(AssertUnwindSafe(|| {
        let hit = Intersection::new(4., placed(face, material, Matrix::identity()));
        hit.prepare_computations(ray, &Intersections::new(vec![hit]))
    }));
    assert!(ask(glass(1.5, 1.)).is_err(), "malha de vidro");
    assert!(ask(Material::phong()).is_ok(), "malha opaca");
}

#[test]
fn a_mirrored_model_keeps_its_inside() {
    let file = std::env::temp_dir().join(format!("espelho-{}.obj", std::process::id()));
    std::fs::write(&file, CUBE).unwrap();
    let mirror = shift(0.1, 0., 0.) * scale(-1.1, 0.9, 1.);
    // Aqui o que importa e dentro ou fora, e nao a normal suave: os indices dos dois lados de cada acerto.
    let mesh = renderer::obj::load_bvh_smooth(file.to_str().unwrap(), glass(1.5, 1.), mirror);
    std::fs::remove_file(&file).unwrap();
    fn faces(group: &Groups) -> Vec<Object> { group.children.iter().copied().chain(group.subgroups.iter().flat_map(faces)).collect() }
    let ray = Ray::new(p(0.2, 0.1, -5.), v(0., 0., 1.));
    let mut sides: Vec<(f64, bool)> = vec![];
    for face in faces(&mesh) { face.intersect_t(ray, &mut |t| sides.push((t, face.enters(ray)))); }
    sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(sides, [(4., true), (6., false)]);
}

#[test]
fn the_order_of_the_faces_is_checked_when_the_model_is_read() {
    use renderer::obj::{face_order, FaceOrder};
    let read = |text: &str| {
        let (mut vertices, mut faces) = (vec![], vec![]);
        for line in text.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            match fields.first() {
                Some(&"v") => { let n: Vec<f64> = fields[1..4].iter().map(|n| n.parse().unwrap()).collect(); vertices.push(p(n[0], n[1], n[2])) }
                Some(&"f") => { let n: Vec<usize> = fields[1..].iter().map(|n| n.split('/').next().unwrap().parse::<usize>().unwrap() - 1).collect();
                    for i in 1..n.len() - 1 { faces.push([n[0], n[i], n[i + 1]]) } }
                _ => {}
            }
        }
        (vertices, faces)
    };
    let order = |pieces, backwards, crossed| FaceOrder { pieces, backwards, crossed };
    let flip = |faces: &[[usize; 3]]| faces.iter().map(|[a, b, c]| [*a, *c, *b]).collect::<Vec<_>>();
    let (vertices, faces) = read(CUBE);
    assert_eq!(face_order(&vertices, &faces), order(1, 0, 0), "cubo certo");
    assert_eq!(face_order(&vertices, &flip(&faces)), order(1, 1, 0), "cubo ao contrario");
    assert_eq!(face_order(&vertices, &faces[2..]), order(1, 0, 0), "cubo sem um lado");
    assert_eq!(face_order(&vertices, &flip(&faces[2..])), order(1, 1, 0), "cubo sem um lado, ao contrario");
    let mut one = faces.clone();
    one[0].swap(1, 2);
    assert_eq!(face_order(&vertices, &one), order(1, 0, 3), "uma face virada");
    assert_eq!(face_order(&vertices, &faces[..2]), order(1, 0, 0), "folha: nao tem lado de dentro");
    assert_eq!(face_order(&vertices, &flip(&faces[..2])), order(1, 0, 0), "folha virada");
    // Garrafa: a casca de dentro, virada para o vao, e o certo. Virada inteira, a de fora denuncia.
    let hollow: Vec<Tuple> = vertices.iter().copied().chain(vertices.iter().map(|q| p(q.x * 0.8, q.y * 0.8, q.z * 0.8))).collect();
    let both: Vec<[usize; 3]> = faces.iter().copied().chain(flip(&faces).iter().map(|f| f.map(|i| i + 8))).collect();
    assert_eq!(face_order(&hollow, &both), order(2, 0, 0), "garrafa");
    assert_eq!(face_order(&hollow, &flip(&both)), order(2, 1, 0), "garrafa ao contrario");
    // Os modelos do repositorio tem buracos; as pecas sao as soltas: corpo, bico e tampa, no bule.
    for (file, pieces) in [("teapot.obj", 3), ("suzanne.obj", 1), ("suzanne-suave.obj", 3)] {
        let (vertices, faces) = read(&std::fs::read_to_string(file).unwrap());
        assert_eq!(face_order(&vertices, &faces), order(pieces, 0, 0), "{file}");
        assert!(face_order(&vertices, &flip(&faces)).backwards > 0, "{file}, ao contrario");
    }
}

#[test]
fn a_backwards_glass_model_warns_when_it_is_read() {
    use renderer::obj::parse_obj_smooth;
    // O aviso sai no stderr: o teste chama a si mesmo, uma vez para cada modelo.
    let text = |kind: &str| if kind.contains("virado") {
        CUBE.lines().map(|l| if l.starts_with('f') { let f: Vec<&str> = l.split(' ').collect(); format!("f {} {} {} {}\n", f[4], f[3], f[2], f[1]) } else { format!("{l}\n") }).collect()
    } else { CUBE.to_string() };
    if let Ok(kind) = std::env::var("MODELO_DO_AVISO") {
        let material = if kind.contains("opaco") { Material::phong() } else { glass(1.5, 1.) };
        if kind.contains("suave") { parse_obj_smooth(&text(&kind), material, Matrix::identity()); } else { parse_obj(&text(&kind), material); }
        return;
    }
    for (kind, warns) in [("virado", true), ("virado suave", true), ("certo", false), ("certo suave", false), ("virado opaco", false), ("virado opaco suave", false)] {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a_backwards_glass_model_warns_when_it_is_read", "--nocapture"]).env("MODELO_DO_AVISO", kind).output().unwrap();
        assert!(child.status.success(), "{kind}");
        assert_eq!(String::from_utf8_lossy(&child.stderr).contains("AVISO malha de vidro com faces ao contrario"), warns, "{kind}");
    }
}

// ---- A sombra (R3) ----

/// Vidro sem borda nem cor, para a conta ficar a vista.
fn plain(transparency: f64) -> Material {
    let mut material = Material::phong();
    material.transparency = transparency;
    material
}
fn tinted(color: Color, transparency: f64) -> Material { let mut m = plain(transparency); m.color = color; m }
fn ball(y: f64, material: Material) -> Object { placed(Sphere::default().into(), material, shift(0., y, 0.)) }
/// A luz que chega na origem, com a lampada no alto do eixo y.
fn left(objects: Vec<Object>, groups: Vec<Groups>) -> Color {
    let light = lamp(0., 50., 0.);
    world(objects, groups, light).light_left(p(0., 0., 0.), light, false)
}
fn gray(k: f64) -> Color { Color::new(k, k, k) }
fn check(name: &str, got: Color, expected: Color) { assert!(close(got, expected), "{name}: {got:?}, esperado {expected:?}"); }
fn message<T>(ask: impl FnOnce() -> T) -> String {
    match catch_unwind(AssertUnwindSafe(ask)) {
        Ok(_) => "nao quebrou".into(),
        Err(e) => e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
    }
}

#[test]
fn each_glass_surface_takes_its_part_of_the_light() {
    let (half, solid) = (ball(5., plain(0.5)), ball(9., Material::phong()));
    check("sem nada", left(vec![], vec![]), gray(1.));
    check("um vidro, duas superficies", left(vec![half], vec![]), gray(0.25));
    check("dois vidros", left(vec![half, ball(12., plain(0.4))], vec![]), gray(0.04));
    check("quase opaco", left(vec![ball(5., plain(0.01))], vec![]), gray(0.0001));
    check("vidro e opaco", left(vec![half, solid], vec![]), gray(0.));
    check("opaco e vidro", left(vec![solid, half], vec![]), gray(0.));
    check("vidro depois da luz", left(vec![ball(60., plain(0.5))], vec![]), gray(1.));
    check("transparencia acima de 1", left(vec![ball(5., plain(3.))], vec![]), gray(1.));
    check("cor", left(vec![ball(5., tinted(Color::new(0.5, 1., 0.2), 0.5))], vec![]), Color::new(0.0625, 0.25, 0.01));
    check("cor acima de 1", left(vec![ball(5., tinted(Color::new(7., 1., 1.), 0.5))], vec![]), gray(0.25));
    let (red, blue) = (ball(5., tinted(Color::new(1., 0.2, 0.2), 1.)), ball(9., tinted(Color::new(0.2, 0.2, 1.), 1.)));
    check("duas cores", left(vec![red, blue], vec![]), left(vec![blue, red], vec![]));
    let (light, inside) = (lamp(0., 5., 0.), lamp(0., 20., 0.));
    check("luz dentro do vidro", world(vec![half], vec![], light).light_left(p(0., 0., 0.), light, false), gray(0.5));
    check("ponto dentro do vidro", world(vec![half], vec![], inside).light_left(p(0., 5., 0.), inside, false), gray(0.5));
    let one = world(vec![half], vec![], light);
    assert!(!one.is_shadowed(p(0., 0., 0.), inside), "um resto de luz nao e sombra");
}

#[test]
fn a_glass_in_a_group_does_not_end_the_search() {
    let half = |y: f64| ball(y, plain(0.5));
    let group = |objects: Vec<Object>| Groups::from(objects);
    let solid = || ball(20., Material::phong());
    check("irmaos", left(vec![], vec![group(vec![half(5.), half(9.)])]), gray(0.0625));
    check("vidro e opaco irmaos", left(vec![], vec![group(vec![half(5.), solid()])]), gray(0.));
    check("dois grupos", left(vec![], vec![group(vec![half(5.)]), group(vec![half(9.)])]), gray(0.0625));
    check("opaco no outro grupo", left(vec![], vec![group(vec![half(5.)]), group(vec![solid()])]), gray(0.));
    check("objeto e grupo", left(vec![half(5.)], vec![group(vec![half(9.)])]), gray(0.0625));
    check("dois subgrupos", left(vec![], vec![Groups::from_subgroups(vec![group(vec![half(5.)]), group(vec![half(9.)])])]), gray(0.0625));
    check("opaco no outro subgrupo", left(vec![], vec![Groups::from_subgroups(vec![group(vec![half(5.)]), group(vec![solid()])])]), gray(0.));
    let mut mixed = Groups::from_subgroups(vec![group(vec![half(5.)])]);
    mixed.children.push(half(9.));
    check("filho e subgrupo", left(vec![], vec![mixed]), gray(0.0625));
    // Uma malha deixa passar o mesmo que a forma dela. Fora da diagonal das faces: na aresta a luz conta duas vezes.
    let light = lamp(0.3, 50., 0.1);
    let cube = world(vec![placed(Cube::default().into(), glass(1.5, 0.5), shift(0., 5., 0.))], vec![], light);
    let mesh = world(vec![], vec![at(build_bvh(parse_obj(CUBE, glass(1.5, 0.5))), shift(0., 5., 0.))], light);
    check("malha", mesh.light_left(p(0.3, 0., 0.1), light, false), cube.light_left(p(0.3, 0., 0.1), light, false));
}

#[test]
fn the_edge_of_the_glass_lets_less_light_through() {
    let mut clear = plain(1.);
    clear.reflective = 0.1;
    clear.reflactive_index = 1.5;
    // De frente: 1 - 0,04 por superficie. Com o angulo de cosseno 0,6: 1 - (0,04 + 0,96 * 0,4^5), ou 0,9501696.
    check("de frente", left(vec![ball(5., clear)], vec![]), gray(0.96 * 0.96));
    check("de lado", left(vec![placed(Sphere::default().into(), clear, shift(0.8, 5., 0.))], vec![]), gray(0.9501696 * 0.9501696));
    clear.reflective = 0.;
    check("sem reflexo, sem borda", left(vec![placed(Sphere::default().into(), clear, shift(0.8, 5., 0.))], vec![]), gray(1.));
    // O angulo e o do mundo: a mesma bola deformada, solta, num grupo e em dois grupos.
    clear.reflective = 0.1;
    let (outer, inner) = (shift(0.5, 5., 0.) * scale(1., 1., 8.), Matrix::rotation_x(0.6) * scale(1., 3., 1.));
    let alone = left(vec![placed(Sphere::default().into(), clear, outer * inner)], vec![]);
    let sphere = |transform| Groups::from(vec![placed(Sphere::default().into(), clear, transform)]);
    check("num grupo", left(vec![], vec![at(sphere(inner), outer)]), alone);
    check("em dois grupos", left(vec![], vec![at(Groups::from_subgroups(vec![at(sphere(Matrix::identity()), inner)]), outer)]), alone);
    assert!(alone.red < 0.92, "o caso tem de ter borda: {alone:?}");
}

#[test]
fn a_pattern_on_the_glass_tints_the_shadow_where_the_light_crosses() {
    let stripes = |x: f64| {
        let mut material = plain(1.);
        material.pattern = Some(renderer::patterns::Stripe::new(Color::new(1., 0.5, 0.), Color::new(0., 0.5, 1.)).into());
        left(vec![placed(Cube::default().into(), material, shift(x, 5., 0.) * scale(3., 1., 1.))], vec![])
    };
    check("primeira listra", stripes(-1.5), Color::new(1., 0.25, 0.));
    check("segunda listra", stripes(1.5), Color::new(0., 0.25, 1.));
    // Em grupo deslocado, a cor e a que `lighting` mostra naquele ponto do mundo.
    let mut material = plain(1.);
    let stripe = renderer::patterns::Stripe::new(Color::new(1., 0.5, 0.), Color::new(0., 0.5, 1.));
    material.pattern = Some(stripe.into());
    let cube = placed(Cube::default().into(), material, Matrix::identity());
    for shift_x in [-0.5, 0.5, 0.9] {
        let seen = { use renderer::patterns::Incuse; stripe.color_at_object(cube, p(0., 5., 0.)) };
        check("em grupo", left(vec![], vec![at(Groups::from(vec![cube]), shift(shift_x, 5., 0.))]), seen * seen);
    }
}

#[test]
fn filtered_light_dims_diffuse_and_highlight_but_not_ambient() {
    // Lampada e olho de frente: difusa 0,9, brilho 0,9 e ambiente 0,1. O vidro entre a luz e o ponto deixa 0,25.
    let light = lamp(0., 50., 0.);
    let (eye, up) = (Ray::new(p(0., 3., 0.), v(0., -1., 0.)), Plane::default().into());
    let open = world(vec![up], vec![], light).color_at(eye, 0);
    check("sem vidro", open, gray(1.9));
    check("com vidro", world(vec![up, ball(6., plain(0.5))], vec![], light).color_at(eye, 0), gray(0.1 + 1.8 * 0.25));
}

#[test]
fn the_inner_wall_of_the_glass_stays_as_it_was() {
    // So a difusa: o que aparece e a luz que chega na parede. A conta de antes do passo 4 e `solid`.
    let mut wall = plain(1.);
    wall.ambient = 0.;
    wall.specular = 0.;
    let shapes = |material: Material| [
        ("esfera", world(vec![placed(Sphere::default().into(), material, Matrix::identity())], vec![], lamp(0., 0., 0.))),
        ("malha", world(vec![], vec![build_bvh(parse_obj(CUBE, material))], lamp(0., 0., 0.))),
        ("triangulos soltos", world(parse_obj(CUBE, material), vec![], lamp(0., 0., 0.))),
    ];
    // O olho dentro do vidro, e a parede em frente.
    let inside = Ray::new(p(0.1, 0.2, 0.), v(0., 0., 1.));
    for (name, mut world) in shapes(wall) {
        for (place, light, lit) in [("fora", lamp(0.1, 0.2, -9.), false), ("dentro", lamp(0.1, 0.2, -0.5), true)] {
            world.lights = vec![light];
            let color = world.color_at(inside, 0).red;
            assert_eq!(color > 0.5, lit, "{name}, lampada {place}: {color}");
            assert_eq!(color > 0., lit, "{name}, lampada {place}: {color}");
        }
        // Com a lampada dentro, outro vidro no caminho tapa por inteiro, como antes.
        world.lights = vec![lamp(0.1, 0.2, -0.5)];
        world.objects.push(placed(Sphere::default().into(), wall, shift(0.1, 0.2, 0.1) * scale(0.2, 0.2, 0.2)));
        let behind = Ray::new(p(0.1, 0.2, 0.5), v(0., 0., 1.));
        assert_eq!(world.color_at(behind, 0).red, 0., "{name}, lampada dentro e outro vidro no meio");
        // Por fora, a parede do lado da lampada recebe a luz inteira.
        world.lights = vec![lamp(0.1, 0.2, -9.)];
        assert!(world.color_at(Ray::new(p(0.1, 0.2, -5.), v(0., 0., 1.)), 0).red > 0.5, "{name}, por fora");
    }
}

#[test]
fn a_nan_or_a_flat_object_after_a_glass_breaks() {
    let (half, solid) = (ball(5., plain(0.5)), ball(5., Material::phong()));
    let invalid: Object = Triangle::new(p(f64::NAN, 9., 0.), p(1., 9., 0.), p(0., 9., 1.)).into();
    let flat = || { let mut world = World::default(); world.objects = vec![ball(9., Material::phong())]; world.objects[0].set_transform(scale(1., 0., 1.)); world.objects[0] };
    let ask = |first: Object, second: Object, grouped: bool| message(|| {
        let light = lamp(0., 50., 0.);
        let mut world = World::default();
        if grouped { world.groups = vec![Groups::from(vec![first]), Groups::from(vec![second])] } else { world.objects = vec![first, second] }
        world.light_left(p(0., 0., 0.), light, false)
    });
    for grouped in [false, true] {
        assert_eq!(ask(half, invalid, grouped), "t NaN no raio de sombra", "em grupo: {grouped}");
        assert_eq!(ask(solid, invalid, grouped), "nao quebrou", "opaco antes, em grupo: {grouped}");
    }
    assert_ne!(ask(half, flat(), false), "nao quebrou", "sem inversa, depois do vidro");
    assert_eq!(ask(solid, flat(), false), "nao quebrou", "sem inversa, depois do opaco");
}

#[test]
fn a_glass_with_invalid_numbers_is_refused_in_the_shadow() {
    let seen = |material: Material| message(|| world(vec![ball(5., material)], vec![], lamp(0., 50., 0.)).color_at(Ray::new(p(0., 0., 0.), v(0., 1., 0.)), 3));
    for index in [f64::INFINITY, f64::NAN, -1., -1.5, 0.] {
        let mut material = plain(1.);
        material.reflactive_index = index;
        assert!(message(|| left(vec![ball(5., material)], vec![])).starts_with("vidro com indice de refracao invalido"), "indice {index}");
        assert!(seen(material).starts_with("vidro com indice de refracao invalido"), "visto de frente, indice {index}");
    }
    let nan = tinted(Color::new(1., f64::NAN, 1.), 1.);
    assert_eq!(message(|| left(vec![ball(5., nan)], vec![])), "vidro com cor invalida");
    assert_eq!(seen(nan), "vidro com cor invalida");
    for clear in [f64::INFINITY, f64::NAN, -0.5] {
        assert!(seen(plain(clear)).starts_with("transparencia invalida"), "transparencia {clear}");
        assert!(message(|| left(vec![ball(5., plain(clear))], vec![])).starts_with("transparencia invalida"), "na sombra, transparencia {clear}");
    }
    let mut drawn = plain(1.);
    drawn.pattern = Some(renderer::patterns::Stripe::new(Color::new(f64::NAN, 1., 1.), Color::new(f64::NAN, 1., 1.)).into());
    assert_eq!(message(|| left(vec![ball(5., drawn)], vec![])), "vidro com cor invalida", "desenho");
    // Bolha de ar dentro do vidro: indice menor que 1 e valido.
    let mut bubble = plain(1.);
    bubble.reflactive_index = 0.66;
    check("bolha", left(vec![ball(5., bubble)], vec![]), gray(1.));
}

#[test]
fn a_surface_a_hair_away_from_the_point_still_counts() {
    // 5e-8: menos que isso e so arredondamento; `t > 1e-7` perderia esta superficie.
    let light = lamp(0., 50., 0.);
    for (name, object, expected) in [("vidro", ball(1. + 5e-8, plain(0.5)), 0.25),
        ("opaco", Triangle::new(p(-5., 5e-8, -5.), p(5., 5e-8, -5.), p(0., 5e-8, 5.)).into(), 0.)] {
        check(name, world(vec![object], vec![], light).light_left(p(0., 0., 0.), light, false), gray(expected));
        check(name, world(vec![], vec![Groups::from(vec![object])], light).light_left(p(0., 0., 0.), light, false), gray(expected));
    }
}

#[test]
fn a_box_a_hair_behind_the_point_is_not_skipped() {
    // Achado por sorteio: o arredondamento poe a caixa 6,6e-10 atras do ponto, e o triangulo 3,5e-15 a frente dele.
    let corners = [p(8.832469099033295, 4.707342137027821, 7.783728644429853), p(-9.331602430107264, -0.584318261422601, 5.713816211936646),
        p(-1.5062541513219707, -6.404322708058854, -5.243330102589832)];
    let point = p(-9.33160243010727, -0.584318261422601, 5.713816211936646);
    let light = lamp(-9.331700598405732, -7.366130437147242, -0.3973412496127668);
    for (name, material, expected) in [("opaco", Material::phong(), 0.), ("vidro", plain(0.5), 0.5)] {
        let face = placed(Triangle::new(corners[0], corners[1], corners[2]).into(), material, Matrix::identity());
        check(name, world(vec![face], vec![], light).light_left(point, light, false), gray(expected));
        check(name, world(vec![], vec![Groups::from(vec![face])], light).light_left(point, light, false), gray(expected));
    }
}

#[test]
fn the_wall_of_a_glass_without_lid_has_one_color() {
    // O mesmo ponto da parede de dentro, visto pela boca e de dentro. Contar faces daria duas respostas.
    let mut wall = plain(1.);
    wall.ambient = 0.;
    wall.specular = 0.;
    let mut tube = renderer::cylinder::Cylinder::default();
    (tube.minimum, tube.maximum, tube.closed) = (-1., 1., false);
    let object = placed(tube.into(), wall, Matrix::identity());
    for (place, light, lit) in [("fora", lamp(0., 0., -9.), false), ("dentro", lamp(0., 0., 0.), true)] {
        let world = world(vec![object], vec![], light);
        for (from, eye) in [("pela boca", p(0., 3., -0.5)), ("de dentro", p(0., 0., -0.9))] {
            let color = world.color_at(Ray::new(eye, (p(0., 0., 1.) - eye).normalize()), 0).red;
            assert_eq!(color > 0.5, lit, "{from}, lampada {place}: {color}");
        }
    }
}
