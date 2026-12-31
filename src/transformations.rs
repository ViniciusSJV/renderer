use crate::matrix::Matrix;
use crate::tuple::Tuple;

pub trait Transform {
    fn view_transform(self, to: Tuple, up: Tuple) -> Matrix<4>;
}

impl Transform for Tuple {
    fn view_transform(self, to: Tuple, up: Tuple) -> Matrix<4> {
        let forward = (to - self).normalize();
        let upn = up.normalize();
        // Passo 2 (D-20): eixo lateral com comprimento 1; o vertical sai dele e fica certo junto. O livro nao faz isso:
        // com a camera inclinada, os eixos encolhem e a imagem abre mais que o angulo pedido (60 graus viravam 78, a 45).
        let left = forward.cross(upn).normalize();
        let true_up = left.cross(forward);

        let orientation = Matrix::from([
            [left.x, left.y, left.z, 0.],
            [true_up.x, true_up.y, true_up.z, 0.],
            [-forward.x, -forward.y, -forward.z, 0.],
            [0., 0., 0., 1.]
        ]);

        orientation * Matrix::translation(Tuple::vector(-self.x, -self.y, -self.z))
    }
}

#[cfg(test)]
mod tests_transformations {
    use crate::assert_equivalent;
    use crate::equivalent::*;
    use crate::matrix::Matrix;
    use crate::transformations::Transform;
    use crate::tuple::Tuple;

    #[test]
    fn the_transformation_matrix_for_the_default_orientation() {
        let from = Tuple::point(0., 0., 0.);
        let to = Tuple::point(0., 0., -1.);
        let up = Tuple::vector(0., 1., 0.);

        let t = from.view_transform(to, up);

        assert_equivalent!(t, Matrix::identity());
    }

    #[test]
    fn the_view_transformation_matrix_looking_in_positive_z_direction() {
        let from = Tuple::point(0., 0., 0.);
        let to = Tuple::point(0., 0., 1.);
        let up = Tuple::vector(0., 1., 0.);

        let t = from.view_transform(to, up);

        assert_equivalent!(t, Matrix::scaling(Tuple::vector(-1., 1., -1.)));
    }

    #[test]
    fn the_view_transformation_moves_the_world() {
        let from = Tuple::point(0., 0., 8.);
        let to = Tuple::point(0., 0., 0.);
        let up = Tuple::vector(0., 1., 0.);

        let t = from.view_transform(to, up);

        assert_equivalent!(t, Matrix::translation(Tuple::vector(0., 0., -8.)));
    }

    #[test]
    fn an_arbitrary_view_transformation() {
        let from = Tuple::point(1., 3., 2.);
        let to = Tuple::point(4., -2., 8.);
        let up = Tuple::vector(1., 1., 0.);

        let t = from.view_transform(to, up);

        // Passo 2 (D-19, D-20): os numeros sao os do livro, com as 5 casas que ele publica, e nao os que o codigo da.
        // No livro, os eixos lateral e vertical saem com comprimento k, menor que 1, e o zoom abre. Aqui eles medem 1:
        // por isso as duas primeiras linhas sao divididas por k. A conta: o olhar e (3, -5, 6)/raiz(70) e o up,
        // (1, 1, 0)/raiz(2); o produto escalar dos dois e -2/raiz(140), entao k = raiz(1 - 4/140) = raiz(34/35).
        let k = (34.0_f64 / 35.0).sqrt();
        let mat4: Matrix<4> = Matrix::from([
            [-0.50709 / k, 0.50709 / k, 0.67612 / k, -2.36643 / k],
            [0.76772 / k, 0.60609 / k, 0.12122 / k, -2.82843 / k],
            [-0.35857, 0.59761, -0.71714, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ]);

        assert_equivalent!(t, mat4);
    }

    // Passo 2 (D-1): conta feita a mao. O olhar e (0, -0.8, 0.6) e a origem esta a 5 da camera;
    // o ponto (0, 1, 0) fica 0.8 mais perto. Olhando ao longo de z, sem inclinar, o erro antigo valia zero e nao aparecia.
    #[test]
    fn the_view_transformation_measures_depth_with_a_tilted_camera() {
        let from = Tuple::point(0., 4., -3.);
        let to = Tuple::point(0., 0., 0.);
        let up = Tuple::vector(0., 1., 0.);

        let origin = from.view_transform(to, up) * Tuple::point(0., 0., 0.);
        let above = from.view_transform(to, up) * Tuple::point(0., 1., 0.);

        assert_equivalent!(origin.z, -5.);
        assert_equivalent!(above.z, -4.2);
    }

    // Passo 2 (D-1): conta feita a mao. Lateral (-1, 0, 0), vertical (0, 0, 1), olhar (0, -1, 0), distancia 5.
    // Com o erro antigo a terceira linha zerava, e a camera quebrava ao inverter a matriz.
    #[test]
    fn the_view_transformation_looking_straight_down() {
        let from = Tuple::point(0., 5., 0.);
        let to = Tuple::point(0., 0., 0.);
        let up = Tuple::vector(0., 0., 1.);

        let t = from.view_transform(to, up);

        assert!(t.is_invertible());
        assert_equivalent!(t, Matrix::from([
            [-1., 0., 0., 0.],
            [0., 0., 1., 0.],
            [0., 1., 0., -5.],
            [0., 0., 0., 1.]
        ]));
    }
}