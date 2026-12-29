// Passo 1 (D-15): o aviso de cor invalida sai uma vez por imagem, na saida de erro, sem mudar a imagem.
// Cada teste se executa de novo num processo filho, para ler a saida de erro de verdade.
use std::env;
use std::process::{exit, Command};

use renderer::canvas::Canvas;
use renderer::color::Color;

const FORMAT: &str = "INVALID_COLOR_TEST_FORMAT";
// Codigo proprio: com 0, um filho que nao achasse o teste pareceria sucesso.
const CHILD_OK: i32 = 42;

// Uma coluna: os pixels invalidos caem tambem fora da primeira linha da imagem.
fn canvas(pixels: [Color; 3]) -> Canvas {
    let mut canvas = Canvas::new(1, 3);
    for (y, color) in pixels.into_iter().enumerate() {
        canvas.set_pixel_color(0, y, color);
    }
    canvas
}

// `same_image` tem so cores validas e deve gerar os mesmos bytes que `pixels`.
fn check(test: &str, pixels: [Color; 3], same_image: [Color; 3], expected_stderr: &str) {
    if let Ok(format) = env::var(FORMAT) {
        let generate = if format == "ppm" { Canvas::to_ppm } else { Canvas::to_png };
        assert!(generate(&canvas(pixels)) == generate(&canvas(same_image)), "a imagem mudou");
        exit(CHILD_OK);
    }
    for format in ["ppm", "png"] {
        let output = Command::new(env::current_exe().unwrap())
            .args([test, "--exact", "--nocapture"])
            .env(FORMAT, format)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stderr), expected_stderr, "{}", format);
        assert_eq!(output.status.code(), Some(CHILD_OK), "{}", format);
    }
}

#[test]
fn nan_color_warns_once_per_image() {
    let gray = Color::new(0.5, 0.5, 0.5);
    check(
        "nan_color_warns_once_per_image",
        // Dois canais invalidos no mesmo pixel contam um pixel.
        [gray, Color::new(f64::NAN, 0.5, f64::NAN), gray],
        [gray, Color::new(1.0, 0.5, 1.0), gray],
        "AVISO cor invalida: 1 pixels\n",
    );
}

#[test]
fn infinite_color_warns_once_per_image() {
    check(
        "infinite_color_warns_once_per_image",
        // Um canal por pixel: ignorar qualquer um dos tres muda a contagem.
        [
            Color::new(f64::INFINITY, 0.5, 0.5),
            Color::new(0.5, f64::NEG_INFINITY, 0.5),
            Color::new(0.5, 0.5, f64::INFINITY),
        ],
        [Color::new(1.0, 0.5, 0.5), Color::new(0.5, 0.0, 0.5), Color::new(0.5, 0.5, 1.0)],
        "AVISO cor invalida: 3 pixels\n",
    );
}

#[test]
fn valid_colors_do_not_warn() {
    // Fora de 0 a 1, mas finita: e cor valida, cortada como sempre.
    let pixels = [Color::new(1.5, -0.5, 0.3), Color::black(), Color::new(f64::MAX, f64::MIN, 0.0)];
    let same_image = [Color::new(1.0, 0.0, 0.3), Color::black(), Color::new(1.0, 0.0, 0.0)];
    check("valid_colors_do_not_warn", pixels, same_image, "");
}
