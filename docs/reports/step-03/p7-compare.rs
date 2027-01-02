// P7: a inversa nova contra a antiga (P6, a6856c0), bit a bit, em matrizes sorteadas. Uso: compare <semente> <matrizes por classe> [so esta classe]
// `old` e o commit a6856c0; `new` e a P7, as duas em copia, sem mudanca. Nao entra no repositorio como teste.
// Cada matriz tem de dar os mesmos 16 numeros, bit a bit, ou quebrar nas duas com a mesma mensagem.
// NaN conta como igual a NaN no mesmo lugar: o Rust nao garante o sinal nem os bits de dentro dele; vao contados a parte.
// O hash resume tudo o que a inversa nova responde, com o NaN igualado: serve para comparar duas compilacoes.
use std::panic::{catch_unwind, AssertUnwindSafe};
const EPS: f64 = 0.00001;
const CLASSES: [&str; 9] = ["comuns", "transforms de cena", "determinante no limite", "linhas quase dependentes", "escalas extremas", "com -0 e 0", "com NaN", "com infinito", "com NaN e infinito"];
const THREADS: u64 = 24;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn f(&mut self) -> f64 { (self.n() >> 11) as f64 / (1u64 << 53) as f64 }
    fn u(&mut self, k: f64) -> f64 { (self.f() * 2. - 1.) * k }
    fn k(&mut self, n: usize) -> usize { (self.n() % n as u64) as usize }
}
type M = [[f64; 4]; 4];
fn random(r: &mut R, k: f64) -> M { std::array::from_fn(|_| std::array::from_fn(|_| r.u(k))) }
fn affine(r: &mut R) -> M { let mut m = random(r, 5.); if r.k(2) == 0 { m[3] = [0., 0., 0., 1.]; } m }

fn make(r: &mut R, class: usize) -> M {
    use old::{matrix::Matrix, tuple::Tuple};
    match class {
        0 => affine(r),
        1 => {
            let s = [1., 0.3, 0.05, 0.0216, 0.0215443469, 0.02, 100.][r.k(7)];
            let keep = r.k(2) == 0;
            let (x, y) = if keep { (s, s) } else { (s * (0.5 + r.f()), s * (0.5 + r.f())) };
            (Matrix::translation(Tuple::vector(r.u(9.), r.u(9.), r.u(9.))) * Matrix::rotation_x(r.u(3.2)) * Matrix::rotation_y(r.u(3.2)) * Matrix::rotation_z(r.u(3.2)) * Matrix::scaling(Tuple::vector(x, y, s))).data
        }
        2 => {
            // O determinante cai em cima do limite, para mais, para menos ou exatamente nele, com os dois sinais.
            let near = f64::from_bits((EPS.to_bits() as i64 + r.k(9) as i64 - 4) as u64) * if r.k(2) == 0 { 1. } else { -1. };
            if r.k(3) == 0 { let mut m = [[0.; 4]; 4]; for i in 0..4 { m[i][i] = 1.; } m[r.k(4)].iter_mut().for_each(|x| *x *= near); return m; }
            let mut m = affine(r);
            let d = Matrix::from(m).determinant();
            for c in 0..4 { m[0][c] *= near / d; }
            m
        }
        3 => {
            let mut m = affine(r);
            let (a, b, d) = (r.u(2.), r.u(2.), [0., 1e-16, 1e-12, 1e-8, 1e-6, 1e-4][r.k(6)]);
            for c in 0..4 { m[2][c] = m[0][c] * a + m[1][c] * b + r.u(d); }
            m
        }
        4 => {
            let range = [20, 80, 160, 308, 1070][r.k(5)];
            let whole = (r.k(2 * range + 1) as i32 - range as i32).clamp(-1074, 1023);
            let each = r.k(2) == 0;
            std::array::from_fn(|_| std::array::from_fn(|_| {
                let e = if each { (r.k(2 * range + 1) as i32 - range as i32).clamp(-1074, 1023) } else { whole };
                r.u(1.) * 2f64.powi(e / 2) * 2f64.powi(e - e / 2)
            }))
        }
        5 => {
            let mut m = affine(r);
            for _ in 0..1 + r.k(11) { m[r.k(4)][r.k(4)] = if r.k(3) == 0 { 0. } else { -0. }; }
            m
        }
        _ => {
            let mut m = affine(r);
            for _ in 0..1 + r.k(3) { m[r.k(4)][r.k(4)] = if class == 6 { f64::NAN } else if r.k(2) == 0 { f64::INFINITY } else { f64::NEG_INFINITY }; }
            // Achado do revisor: com mais de um NaN diferente na conta, o sinal ou os bits do NaN podem mudar
            // da antiga para a nova. Aqui o infinito cria o segundo.
            if class == 8 { m[r.k(4)][r.k(4)] = f64::NAN; }
            if r.k(3) == 0 { m[r.k(4)][r.k(4)] = 0.; }
            m
        }
    }
}
type Ans = Result<M, String>;
fn ask(f: impl FnOnce() -> M) -> Ans {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| e.downcast_ref::<&str>().map(|s| s.to_string()).or(e.downcast_ref::<String>().cloned()).unwrap_or_default())
}
#[derive(Default)]
struct Sum { total: u64, same: u64, broke: u64, nan: u64, bits: u64, which: u64, message: u64, nan_place: u64, nan_bits: u64, edge: u64, hash: u64, first: Option<String> }

fn work(seed: u64, class: usize, thread: u64, count: u64) -> Sum {
    let mut r = R(seed ^ ((class as u64 + 1) << 40) ^ ((thread + 1) << 50));
    let mut s = Sum::default();
    for _ in 0..count {
        let m = std::hint::black_box(make(&mut r, class));
        let a = ask(|| old::matrix::Matrix::from(m).inverse().data);
        let b = ask(|| new::matrix::Matrix::from(m).inverse().data);
        s.total += 1;
        let d = old::matrix::Matrix::from(m).determinant().abs();
        if (d - EPS).abs() <= EPS * 1e-12 { s.edge += 1; }
        let mut add = |x: u64| s.hash = (s.hash.rotate_left(5) ^ x).wrapping_mul(0x517CC1B727220A95);
        match &b { Err(_) => add(0xDEAD), Ok(y) => y.iter().flatten().for_each(|v| add(if v.is_nan() { 0x7FF8 << 48 } else { v.to_bits() })) }
        let bad = match (&a, &b) {
            (Err(x), Err(y)) => { s.broke += 1; if x == y && x == "Its is not invertible" { false } else { s.message += 1; true } }
            (Ok(x), Ok(y)) => {
                let (mut differ, mut place, mut inside, mut any) = (false, false, false, false);
                for (p, q) in x.iter().flatten().zip(y.iter().flatten()) {
                    any |= p.is_nan();
                    if p.is_nan() && q.is_nan() { inside |= p.to_bits() != q.to_bits() } else if p.is_nan() != q.is_nan() { place = true } else if p.to_bits() != q.to_bits() { differ = true }
                }
                s.nan += any as u64; s.nan_bits += inside as u64; s.nan_place += place as u64; s.bits += differ as u64;
                differ || place
            }
            _ => { s.which += 1; true }
        };
        if !bad { s.same += 1 } else if s.first.is_none() { s.first = Some(format!("{m:?}\n     antiga {a:?}\n     nova   {b:?}")); }
    }
    s
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().expect("numero")).collect();
    let (seed, count) = (a[0], a[1] / THREADS);
    println!("semente {seed}\n{:<26}{:>11}{:>11}{:>11}{:>10}{:>11} | {:>9}{:>9}{:>9}{:>9} | {:>9}", "classe", "total", "iguais", "quebram", "com NaN", "no limite", "bits", "so uma", "mensagem", "lugarNaN", "bitsNaN");
    let (mut bad, mut hash) = (0, 0u64);
    for (class, name) in CLASSES.iter().enumerate() {
        if a.get(2).is_some_and(|only| *only != class as u64) { continue; }
        let parts: Vec<Sum> = std::thread::scope(|s| { let t: Vec<_> = (0..THREADS).map(|t| s.spawn(move || work(seed, class, t, count))).collect(); t.into_iter().map(|t| t.join().unwrap()).collect() });
        let sum = |f: fn(&Sum) -> u64| parts.iter().map(f).sum::<u64>();
        println!("{name:<26}{:>11}{:>11}{:>11}{:>10}{:>11} | {:>9}{:>9}{:>9}{:>9} | {:>9}", sum(|s| s.total), sum(|s| s.same), sum(|s| s.broke), sum(|s| s.nan), sum(|s| s.edge), sum(|s| s.bits), sum(|s| s.which), sum(|s| s.message), sum(|s| s.nan_place), sum(|s| s.nan_bits));
        bad += sum(|s| s.total - s.same);
        for p in &parts { hash = (hash.rotate_left(5) ^ p.hash).wrapping_mul(0x517CC1B727220A95); }
        if let Some(x) = parts.iter().find_map(|s| s.first.as_ref()) { println!("  1a:  {x}"); }
    }
    println!("DIFERENTES {bad}\nHASH {hash:016x}");
    std::process::exit((bad > 0) as i32);
}
