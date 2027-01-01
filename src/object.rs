use crate::cone::Cone;
use crate::bounds::Bounds;
use crate::intersection::Intersections;
use crate::ray::Ray;
use crate::sphere::Sphere;
use crate::materials::Material;
use crate::matrix::Matrix;
use crate::plane::Plane;
use crate::cube::Cube;
use crate::cylinder::Cylinder;
use crate::triangle::Triangle;
use crate::tuple::Tuple;

pub trait Intersectable {
    fn local_intersect(&self, local_ray: Ray) -> Intersections;
    /// Entrega cada `t` em que o raio toca a forma, sem criar lista nem copiar o objeto.
    /// Passo 3 (D-35): a ordem e a da conta, sem ordenar; quem chama ordena. Os `t` negativos tambem saem:
    /// o vidro precisa deles para saber de qual material o raio vem.
    fn each_t<F: FnMut(f64)>(&self, local_ray: Ray, emit: &mut F);
    fn local_normal_at(&self, world_point: Tuple) -> Tuple;
    fn material(&self) -> Material;
    fn transform(&self) -> Matrix<4>;
    fn set_material(&mut self, material: Material);
    fn set_transform(&mut self, transform: Matrix<4>);

    fn bounds(&self) -> Bounds {
        Bounds::new(
            Tuple::point(-1., -1., -1.),
            Tuple::point(1., 1., 1.),
        ).transformed(self.transform())
    }

    fn intersect(&self, original_ray: Ray) -> Intersections {
        crate::count!();
        let local_ray = original_ray.to_local(self.transform());
        self.local_intersect(local_ray)
    }

    /// O mesmo que `intersect`, entregando so cada `t`, sem lista. Passo 3 (D-30): o contador e novo;
    /// objeto em grupo e a soma dos contadores de `intersect` e daqui.
    fn intersect_t<F: FnMut(f64)>(&self, original_ray: Ray, emit: &mut F) {
        crate::count!();
        self.each_t(original_ray.to_local(self.transform()), emit)
    }

    fn normal_at(&self, point: Tuple) -> Tuple {
        let transform = self.transform();
        // Passo 3 (D-27): com a identidade, o ponto e a normal passam direto; senao, inverte uma vez so.
        let mut world_normal = if transform.is_identity() {
            self.local_normal_at(point)
        } else {
            let inverse = transform.inverse();
            inverse.transpose() * self.local_normal_at(inverse * point)
        };
        world_normal.w = 0.;
        world_normal.normalize()
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Object {
    Sphere(Sphere),
    Plane(Plane),
    Cube(Cube),
    Cylinder(Cylinder),
    Cone(Cone),
    Triangle(Triangle)
}

impl From<Sphere> for Object {
    fn from(sphere: Sphere) -> Self {
        Object::Sphere(sphere)
    }
}

impl From<Plane> for Object {
    fn from(plane: Plane) -> Self {
        Object::Plane(plane)
    }
}

impl From<Cube> for Object {
    fn from(cube: Cube) -> Self {
        Object::Cube(cube)
    }
}

impl From<Cylinder> for Object {
    fn from(cylinder: Cylinder) -> Self {
        Object::Cylinder(cylinder)
    }
}

impl From<Cone> for Object {
    fn from(cone: Cone) -> Self {
        Object::Cone(cone)
    }
}

impl From<Triangle> for Object {
    fn from(triangle: Triangle) -> Self {
        Object::Triangle(triangle)
    }
}

impl Intersectable for Object {
    fn local_intersect(&self, local_ray: Ray) -> Intersections {
        match *self {
            Object::Sphere(ref sphere) => sphere.local_intersect(local_ray),
            Object::Plane(ref plane) => plane.local_intersect(local_ray),
            Object::Cube(ref cube) => cube.local_intersect(local_ray),
            Object::Cylinder(ref cylinder) => cylinder.local_intersect(local_ray),
            Object::Cone(ref cone) => cone.local_intersect(local_ray),
            Object::Triangle(ref triangle) => triangle.local_intersect(local_ray),
        }
    }

    fn each_t<F: FnMut(f64)>(&self, local_ray: Ray, emit: &mut F) {
        match *self {
            Object::Sphere(ref sphere) => sphere.each_t(local_ray, emit),
            Object::Plane(ref plane) => plane.each_t(local_ray, emit),
            Object::Cube(ref cube) => cube.each_t(local_ray, emit),
            Object::Cylinder(ref cylinder) => cylinder.each_t(local_ray, emit),
            Object::Cone(ref cone) => cone.each_t(local_ray, emit),
            Object::Triangle(ref triangle) => triangle.each_t(local_ray, emit),
        }
    }

    fn local_normal_at(&self, point: Tuple) -> Tuple {
        match *self {
            Object::Sphere(ref sphere) => sphere.local_normal_at(point),
            Object::Plane(ref plane) => plane.local_normal_at(point),
            Object::Cube(ref cube) => cube.local_normal_at(point),
            Object::Cylinder(ref cylinder) => cylinder.local_normal_at(point),
            Object::Cone(ref cone) => cone.local_normal_at(point),
            Object::Triangle(ref triangle) => triangle.local_normal_at(point),
        }
    }

    fn material(&self) -> Material {
        match *self {
            Object::Sphere(ref sphere) => sphere.material,
            Object::Plane(ref plane) => plane.material,
            Object::Cube(ref cube) => cube.material,
            Object::Cylinder(ref cylinder) => cylinder.material,
            Object::Cone(ref cone) => cone.material,
            Object::Triangle(ref triangle) => triangle.material,
        }
    }

    fn transform(&self) -> Matrix<4> {
        match *self {
            Object::Sphere(ref sphere) => sphere.transform,
            Object::Plane(ref plane) => plane.transform,
            Object::Cube(ref cube) => cube.transform,
            Object::Cylinder(ref cylinder) => cylinder.transform,
            Object::Cone(ref cone) => cone.transform,
            Object::Triangle(ref triangle) => triangle.transform,
        }
    }

    fn set_material(&mut self, material: Material) {
        match *self {
            Object::Sphere(ref mut sphere) => sphere.material = material,
            Object::Plane(ref mut plane) => plane.material = material,
            Object::Cube(ref mut cube) => cube.material = material,
            Object::Cylinder(ref mut cylinder) => cylinder.material = material,
            Object::Cone(ref mut cone) => cone.material = material,
            Object::Triangle(ref mut triangle) => triangle.material = material,
        }
    }

    fn set_transform(&mut self, transform: Matrix<4>) {
        match *self {
            Object::Sphere(ref mut sphere) => sphere.transform = transform,
            Object::Plane(ref mut plane) => plane.transform = transform,
            Object::Cube(ref mut cube) => cube.transform = transform,
            Object::Cylinder(ref mut cylinder) => cylinder.transform = transform,
            Object::Cone(ref mut cone) => cone.transform = transform,
            Object::Triangle(ref mut triangle) => triangle.transform = transform,
        }
    }

    fn bounds(&self) -> Bounds {
        match *self {
            Object::Triangle(ref triangle) => {
                let mut bounds = Bounds::empty();
                bounds.add_point(triangle.p1);
                bounds.add_point(triangle.p2);
                bounds.add_point(triangle.p3);
                bounds.transformed(triangle.transform)
            }
            Object::Sphere(ref sphere) => Bounds::new(
                Tuple::point(-sphere.radius, -sphere.radius, -sphere.radius),
                Tuple::point(sphere.radius, sphere.radius, sphere.radius),
            ).transformed(sphere.transform),
            _ => Bounds::new(
                Tuple::point(-1., -1., -1.),
                Tuple::point(1., 1., 1.),
            ).transformed(self.transform()),
        }
    }
}

#[cfg(test)]
mod tests_object {
    use crate::intersection::Intersection;
    use crate::object::Object;
    use crate::sphere::Sphere;
    use crate::tuple::Tuple;

    #[test]
    pub fn an_intersection_encapsulate_t_and_object() {
        let sphere = Sphere::new(Tuple::point(0., 0., 0.), 1.);
        let object = Object::from(sphere);

        let intersect = Intersection::new(3.5, object);

        assert_eq!(intersect.t, 3.5);
        assert_eq!(intersect.object, Object::from(sphere));
    }
}