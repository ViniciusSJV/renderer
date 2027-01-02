// @TODO: Find an implementation way to prevent the "field does not implement `Copy`" error for type Vec using a bidirectional tree structure

use std::ops::Index;
use crate::matrix::Matrix;
use crate::object::{Intersectable, Object};
use crate::bounds::Bounds;
use crate::intersection::{Hit, Intersections};
use crate::ray::Ray;

/// Passo 3 (D-34): maior coordenada de uma malha cuja caixa a sombra pode pular. Em triangulo grande, com o raio quase
/// no plano dele, o erro do `t` passa da folga, e a sombra mudaria. NaN e infinito tambem ficam de fora.
/// Malha maior funciona igual, so sem pular caixa.
const TRUSTED_SIZE: f64 = 10.;
/// Passo 3 (D-34): o mesmo, para o transform do grupo: o comprimento ao quadrado da direcao do raio dentro dele.
/// 1e4 e um grupo reduzido a um centesimo. Com escala extrema, a conta do triangulo estoura para NaN.
const TRUSTED_DIRECTION: f64 = 1e4;

#[derive(Debug, PartialEq, Clone)]
pub struct Groups {
    pub children: Vec<Object>,
    pub subgroups: Vec<Groups>,
    pub transform: Matrix<4>,
    pub local_bounds: Bounds,
    /// Passo 3 (D-34): so triangulos, sem transform proprio e com numeros validos. So a caixa deles e certa, e so ela
    /// a sombra pode pular pela distancia: a das outras formas em grupo e errada (R6), e com NaN ela calaria o NaN.
    /// Conferido uma vez, quando o grupo e montado. Guarda quantos filhos e subgrupos diretos havia: por ou tirar um
    /// depois desfaz a confianca deste grupo. Trocar um por outro, mudar os numeros dele ou `local_bounds`, ou mexer num
    /// grupo mais de dentro, nao: ai a sombra pode sumir, calada, ate com NaN. Depois de mexer, monte de novo o grupo mexido e todos
    /// os que o contem, de dentro para fora.
    trusted_parts: Option<(usize, usize)>,
}

impl Default for Groups {
    fn default() -> Self {
        Groups::from(vec![])
    }
}

impl From<Vec<Object>> for Groups {
    fn from(children: Vec<Object>) -> Self {
        Self::new(children)
    }
}

impl Index<usize> for Groups {
    type Output = Object;
    fn index(&self, index: usize) -> &Self::Output {
        &self.children[index]
    }
}

impl IntoIterator for Groups {
    type Item = Object;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.children.into_iter()
    }
}

impl Groups {
    fn new(children: Vec<Object>) -> Self {
        let mut local_bounds = Bounds::empty();
        for child in &children {
            local_bounds = local_bounds.union(child.bounds());
        }
        Groups { children, subgroups: vec![], transform: Matrix::identity(), local_bounds, trusted_parts: None }.checked()
    }

    pub fn len(&self) -> usize {
        self.children.len()
    }

    pub fn into_objects(self) -> Vec<Object> {
        self.children
            .into_iter()
            .map(|mut child| {
                child.set_transform(self.transform * child.transform());
                child
            })
            .collect()
    }

    pub fn from_subgroups(subgroups: Vec<Groups>) -> Self {
        let mut local_bounds = Bounds::empty();
        for subgroup in &subgroups {
            local_bounds = local_bounds.union(subgroup.bounds());
        }
        Self { children: vec![], subgroups, transform: Matrix::identity(), local_bounds, trusted_parts: None }.checked()
    }

    fn checked(mut self) -> Self {
        self.trusted_parts = self.only_valid_triangles().then_some((self.children.len(), self.subgroups.len()));
        self
    }

    /// Passo 3 (D-34): os lados sao conferidos porque a conta do triangulo usa os lados, e a caixa, os vertices.
    /// O `w` tambem: infinito nele vira NaN na conta.
    fn only_valid_triangles(&self) -> bool {
        self.children.iter().all(|child| match child {
            Object::Triangle(t) => t.transform.is_identity()
                && [t.p1, t.p2, t.p3].iter().all(|p| [p.x, p.y, p.z, p.w].iter().all(|v| v.abs() <= TRUSTED_SIZE))
                && t.e1 == t.p2 - t.p1 && t.e2 == t.p3 - t.p1,
            _ => false,
        }) && self.subgroups.iter().all(|subgroup| subgroup.transform.is_identity() && subgroup.trusted_box())
    }

    /// Passo 3 (D-34): se a sombra pode pular esta caixa pela distancia.
    fn trusted_box(&self) -> bool {
        self.trusted_parts == Some((self.children.len(), self.subgroups.len()))
    }

    pub fn bounds(&self) -> Bounds {
        self.local_bounds.transformed(self.transform)
    }

    /// Junta os acertos do grupo sem ordenar: o mundo ordena uma vez so.
    /// Passo 3 (D-27): filhos antes dos subgrupos, a ordem de `intersect`, porque no empate ganha o primeiro.
    /// Passo 3 (D-30): o contador e novo; grupo e a soma dos contadores de `intersect` e daqui.
    pub fn collect<'a>(&'a self, ray: Ray, hits: &mut Vec<Hit<'a>>) {
        crate::count!();
        let local_ray = ray.to_local(self.transform);
        if !self.local_bounds.intersects(local_ray) {
            return;
        }
        for child in &self.children {
            child.intersect_t(local_ray, &mut |t| hits.push(Hit { t, object: child }));
        }
        for subgroup in &self.subgroups {
            subgroup.collect(local_ray, hits);
        }
    }

    /// Se algum acerto do grupo tapa a luz, que esta em `limit`. Para no primeiro.
    /// Passo 3 (D-34): a caixa toda depois da luz ou atras do ponto e pulada, mas so com `trusted_box()`. A folga cobre
    /// o arredondamento: sem ela, a luz ou o ponto na borda da caixa poderia perder a sombra.
    /// Passo 3 (D-30): o contador e novo; grupo e a soma dos contadores de `intersect`, `collect` e daqui.
    pub fn any(&self, ray: Ray, limit: f64) -> bool {
        crate::count!();
        let local_ray = ray.to_local(self.transform);
        let Some((enter, leave)) = self.local_bounds.range(local_ray) else { return false };
        let slack = 1e-6 * (1. + limit);
        if (enter > limit + slack || leave < -slack) && self.trusted_box()
            && local_ray.direction.dot(local_ray.direction) <= TRUSTED_DIRECTION {
            return false;
        }
        for child in &self.children {
            let mut found = false;
            child.intersect_t(local_ray, &mut |t| found |= Hit::blocks(t, limit, found));
            if found {
                return true;
            }
        }
        self.subgroups.iter().any(|subgroup| subgroup.any(local_ray, limit))
    }

    pub fn intersect(&self, ray: Ray) -> Intersections {
        crate::count!();
        let local_ray = ray.to_local(self.transform);
        if !self.local_bounds.intersects(local_ray) {
            return Intersections::new(vec![]);
        }

        let mut intersections = vec![];
        for child in &self.children {
            intersections.extend(child.intersect(local_ray));
        }
        for subgroup in &self.subgroups {
            intersections.extend(subgroup.intersect(local_ray));
        }
        Intersections::new(intersections)
    }

}

#[cfg(test)]
mod tests_groups {
    use crate::groups::Groups;
    use crate::matrix::Matrix;

    #[test]
    fn creating_a_new_group() {
        let g = Groups::default();

        assert_eq!(g.transform, Matrix::identity());
        assert_eq!(g.len(), 0);
    }
}