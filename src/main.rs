use clap::Parser;
use image::imageops::{FilterType, resize};
use image::{Rgba, RgbaImage};
use imageproc::geometric_transformations::Interpolation;
use std::path::{Path, PathBuf};

// --- NOVA ESTRUTURA PARA ARGUMENTOS DE LINHA DE COMANDO ---

/// Converte uma textura em um tile isométrico de pixel art através da linha de comando.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Caminho para a imagem de entrada.
    #[arg(short = 'i', long, value_name = "ARQUIVO")]
    input_path: PathBuf,

    /// Caminho para salvar a imagem de saída.
    #[arg(short = 'o', long, value_name = "ARQUIVO")]
    output_path: PathBuf,

    /// Inclinação no eixo X, em graus (controla o achatamento vertical).
    #[arg(short = 'x', long, default_value_t = 60.0)]
    x_tilt_degrees: f32,

    /// Rotação no eixo Z (giro 2D), em graus.
    #[arg(short = 'z', long, default_value_t = 45.0)]
    z_rotation_degrees: f32,

    /// Número de cores para quantização da imagem.
    #[arg(short = 'q', long, default_value_t = 32)]
    colors: u8,

    /// Largura final da imagem (antes da conversão isométrica).
    #[arg(long = "tw")]
    target_width: Option<u32>,

    /// Altura final da imagem (antes da conversão isométrica).
    #[arg(long = "th")]
    target_height: Option<u32>,
}

// --- FUNÇÕES DE PROCESSAMENTO DE IMAGEM (INALTERADAS) ---

pub struct IsometricConfig {
    pub z_rotation_degrees: f32,
    pub x_tilt_degrees: f32,
}

fn load_image<P: AsRef<Path>>(path: P) -> RgbaImage {
    image::open(path).unwrap().into_rgba8()
}

fn resize_image(
    img: &RgbaImage,
    target_width: Option<u32>,
    target_height: Option<u32>,
) -> RgbaImage {
    match (target_width, target_height) {
        (Some(w), Some(h)) => resize(img, w, h, FilterType::Triangle),
        (Some(w), None) => {
            let ratio = w as f32 / img.width() as f32;
            let h = (img.height() as f32 * ratio) as u32;
            resize(img, w, h, FilterType::Triangle)
        }
        (None, Some(h)) => {
            let ratio = h as f32 / img.height() as f32;
            let w = (img.width() as f32 * ratio) as u32;
            resize(img, w, h, FilterType::Triangle)
        }
        _ => img.clone(),
    }
}

fn quantize_image(img: &RgbaImage, num_colors: u8) -> RgbaImage {
    let mut out = img.clone();
    for pixel in out.pixels_mut() {
        let step = 256 / num_colors as u16;
        let quantize = |c: u8| ((c as u16 / step) * step) as u8;
        let [r, g, b, a] = pixel.0;
        *pixel = Rgba([quantize(r), quantize(g), quantize(b), a]);
    }
    out
}

fn convert_to_isometric(img: &RgbaImage, config: &IsometricConfig) -> RgbaImage {
    let (w, h) = img.dimensions();
    let diagonal = ((w.pow(2) + h.pow(2)) as f32).sqrt();
    let canvas_size = diagonal.ceil() as u32;
    let mut canvas = RgbaImage::new(canvas_size, canvas_size);
    let paste_x = (canvas_size - w) / 2;
    let paste_y = (canvas_size - h) / 2;
    image::imageops::overlay(&mut canvas, img, paste_x.into(), paste_y.into());
    let z_angle_rad = config.z_rotation_degrees.to_radians();
    let rotated = imageproc::geometric_transformations::rotate_about_center(
        &canvas,
        z_angle_rad,
        Interpolation::Nearest,
        Rgba([0, 0, 0, 0]),
    );
    let scale_factor = config.x_tilt_degrees.to_radians().cos();
    let (rotated_w, rotated_h) = rotated.dimensions();
    let new_h = (rotated_h as f32 * scale_factor).round() as u32;
    let final_h = if new_h > 0 { new_h } else { 1 };
    resize(&rotated, rotated_w, final_h, FilterType::Triangle)
}

fn remove_edge_antialiasing(img: &RgbaImage, threshold: u8) -> RgbaImage {
    let mut out = img.clone();
    for pixel in out.pixels_mut() {
        if pixel[3] < threshold {
            pixel[3] = 0;
        } else {
            pixel[3] = 255;
        }
    }
    out
}

fn convert_to_pixel_art_isometric<P: AsRef<Path>>(
    input_path: P,
    output_path: P,
    target_width: Option<u32>,
    target_height: Option<u32>,
    colors: u8,
    config: &IsometricConfig,
) {
    let img = load_image(&input_path);
    let img = resize_image(&img, target_width, target_height);
    let img = quantize_image(&img, colors);
    let img = convert_to_isometric(&img, config);
    let img = remove_edge_antialiasing(&img, 128);
    img.save(output_path)
        .expect("Falha ao salvar a imagem de saída.");
    println!("Pixel art isométrico salvo com sucesso!");
}

// --- FUNÇÃO MAIN ATUALIZADA COM CLAP ---

fn main() {
    // 1. Parseia os argumentos da linha de comando na struct `Args`.
    let args = Args::parse();

    // 2. Cria a struct de configuração a partir dos argumentos parseados.
    let isometric_config = IsometricConfig {
        z_rotation_degrees: args.z_rotation_degrees,
        x_tilt_degrees: args.x_tilt_degrees,
    };

    // 3. Chama a função principal com todos os valores vindos da linha de comando.
    convert_to_pixel_art_isometric(
        args.input_path,
        args.output_path,
        args.target_width,
        args.target_height,
        args.colors,
        &isometric_config,
    );
}
