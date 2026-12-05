use std::{
    error::Error,
    f32::consts::PI,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use minijinja::{Environment, value::Serde};
use ndarray::Array1;
use ndarray_npy::read_npy;
use num_complex::Complex32;
use rustfft::{FftPlanner, num_complex::Complex};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
struct PhyConfig {
    width: u32,
    sps: u32,
    iq_sample_rate: u32,
    sample_rate: u32,
    cic: Cic,
    frame_detector: FrameDetector,
    gfsk_demodulator: GfskDemodulator,
    cordic: Cordic,
    bit_detector: BitDetector,
    bit_processing: BitProcessing,
    top: Top,
    emulator: Emulator,
}

#[derive(Deserialize, Serialize, Debug)]
struct Cic {
    stages: u32,
    n: u32,
    r: u32,
    fir_num_of_taps: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct FrameDetector {
    aa_match_threshold: f32,
    iq_magnitude_threshold_db: f32,
}

#[derive(Deserialize, Serialize, Debug)]
struct GfskDemodulator {
    delay_taps: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct Cordic {
    num_of_iterations: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct BitDetector {
    gardner_loop_threshold: f32,
    gardner_loop_kp: f32,
    coarse_phase_acquisition_symbols: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct BitProcessing {
    frame_found_timeout: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct Top {
    max_receive_count: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct Emulator {
    npy_file_path: String,
}

fn calculate_fir_taps(num_of_taps: u32, sample_rate: u32, n: u32, r: u32, stages: u32) -> Vec<f32> {
    let passband_norm = 1e6 / sample_rate as f32;
    let stopband_norm = passband_norm + 0.1;
    let fft_len = 501;
    let group_delay = (num_of_taps as f32 - 1.0) / 2.0;

    // Calculate desired frequency response
    let real_resp = (0..=(fft_len / 2)).map(|i| {
        let freq_norm = i as f32 / fft_len as f32;

        let mag = if freq_norm < passband_norm {
            (sinc(freq_norm / r as f32) / sinc(freq_norm * n as f32)).powi(stages as i32)
        } else if freq_norm < stopband_norm {
            let passband_edge_gain = (sinc(passband_norm / r as f32)
                / sinc(passband_norm * n as f32))
            .powi(stages as i32);
            passband_edge_gain
                - (freq_norm - passband_norm) / (stopband_norm - passband_norm) * passband_edge_gain
        } else {
            0.0
        };

        let phase = -2.0 * PI * i as f32 / fft_len as f32 * group_delay;
        mag * Complex::exp(Complex::i() * phase)
    });
    let conj_resp = real_resp
        .clone()
        .rev()
        .take(fft_len / 2)
        .map(|resp| resp.conj());
    let mut resp: Vec<Complex<f32>> = real_resp.chain(conj_resp).collect();

    // Calculate IFFT
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_inverse(fft_len);
    fft.process(&mut resp);

    // Truncate
    let impulse_response: Vec<f32> = resp
        .iter()
        .take(num_of_taps as usize)
        .map(|resp| resp.re / fft_len as f32)
        .collect();

    // Apply Hamming window
    let res = hamming(&impulse_response);

    // Calculate scale correction
    let dc_gain = (r as f32 * n as f32).powi(stages as i32);
    let truncation = stages as f32 * (r as f32 * n as f32).log2().ceil();
    let scale_correction = truncation.exp2() / dc_gain;
    let clip_margin = 0.9;

    res.iter()
        .map(|resp| resp * scale_correction * clip_margin)
        .collect()
}

fn calculate_cordic_lut(num_of_iterations: u32, width: u32, delay: u32) -> Vec<f32> {
    let mut degrees = (0..(num_of_iterations - 1))
        .map(|i| f32::atan(f32::exp2(-(i as f32))))
        .collect::<Vec<f32>>();
    degrees.insert(0, PI);

    degrees
        .iter()
        .map(|degree| degree_to_cordic_entry(*degree, width, delay))
        .collect()
}

fn degree_to_cordic_entry(degree: f32, width: u32, delay: u32) -> f32 {
    let max_deviation = 2.0 * PI * (250e3 + 150e3) / 4e6 * delay as f32 * 1.2;
    let max_value = 2f32.powi(width as i32 - 1) - 1.0;
    degree.rem_euclid(max_deviation) / max_deviation * max_value
}

fn from_db(magnitude: f32) -> f32 {
    10f32.powf(magnitude / 20.0)
}

fn to_right_shifts(value: f32) -> u32 {
    f32::ceil(f32::log2(1.0 / value)) as u32
}

fn to_fixed(value: f32, width: u32, fractions: u32) -> String {
    let value =
        (value * f32::exp2(fractions as f32)) as i32 as u32 & ((1usize << width) - 1) as u32;
    format!("{width}'b{:0width$b}", value, width = width as usize)
}

fn main() {
    let mut config_toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    config_toml_path.pop();
    config_toml_path.push("phy_config.toml");

    let mut veryl_template_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_template_path.pop();
    veryl_template_path.push("src");
    veryl_template_path.push("phy_config.veryl.jinja");

    let mut veryl_output_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_output_path.pop();
    veryl_output_path.push("src");
    veryl_output_path.push("phy_config.veryl");

    let phy_config = generate_phy_config(&config_toml_path, &veryl_template_path).unwrap();

    fs::write(&veryl_output_path, phy_config).unwrap();

    veryl_format(&veryl_output_path);

    let mut veryl_template_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_template_path.pop();
    veryl_template_path.push("src");
    veryl_template_path.push("top_emul.veryl.jinja");

    let mut veryl_output_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_output_path.pop();
    veryl_output_path.push("src");
    veryl_output_path.push("top_emul.veryl");

    let top_emul = generate_top_emul(&config_toml_path, &veryl_template_path).unwrap();

    fs::write(&veryl_output_path, top_emul).unwrap();

    veryl_format(&veryl_output_path);
}

fn generate_phy_config(
    config_toml_path: &Path,
    veryl_template_path: &Path,
) -> Result<String, Box<dyn Error>> {
    let toml_str = fs::read_to_string(config_toml_path).unwrap();
    let veryl_template_str = fs::read_to_string(veryl_template_path)?;

    let phy_config: PhyConfig = toml::from_str(&toml_str)?;

    let mut env = Environment::new();
    env.add_template("veryl_template", &veryl_template_str)?;
    env.add_function("calculate_fir_taps", calculate_fir_taps);
    env.add_function("calculate_cordic_lut", calculate_cordic_lut);
    env.add_filter("from_db", from_db);
    env.add_filter("to_right_shifts", to_right_shifts);
    env.add_filter("to_fixed", to_fixed);

    let tmpl = env.get_template("veryl_template")?;
    Ok(tmpl.render(Serde(phy_config))?.to_string())
}

fn generate_top_emul(
    config_toml_path: &Path,
    veryl_template_path: &Path,
) -> Result<String, Box<dyn Error>> {
    let toml_str = fs::read_to_string(config_toml_path).unwrap();
    let veryl_template_str = fs::read_to_string(veryl_template_path)?;

    let phy_config: PhyConfig = toml::from_str(&toml_str)?;

    let mut env = Environment::new();
    env.add_template("veryl_template", &veryl_template_str)?;
    env.add_function(
        "calculate_inphase_data",
        calculate_inphase_data(PathBuf::from(config_toml_path)),
    );
    env.add_function(
        "calculate_quadrature_data",
        calculate_quadrature_data(PathBuf::from(config_toml_path)),
    );
    env.add_filter("to_fixed", to_fixed);
    env.add_filter("size", size(PathBuf::from(config_toml_path)));

    let tmpl = env.get_template("veryl_template")?;
    Ok(tmpl.render(Serde(phy_config))?.to_string())
}

fn calculate_inphase_data(config_toml_path: PathBuf) -> impl Fn(String) -> Vec<f32> {
    move |npy_file_path: String| -> Vec<f32> {
        let mut file_path = PathBuf::from(config_toml_path.parent().unwrap());
        file_path.push(npy_file_path);
        get_npy_data(&file_path)
            .map(|data| data.re)
            .into_iter()
            .collect()
    }
}

fn calculate_quadrature_data(config_toml_path: PathBuf) -> impl Fn(String) -> Vec<f32> {
    move |npy_file_path: String| -> Vec<f32> {
        let mut file_path = PathBuf::from(config_toml_path.parent().unwrap());
        file_path.push(npy_file_path);
        get_npy_data(&file_path)
            .map(|data| data.im)
            .into_iter()
            .collect()
    }
}

fn get_npy_data(npy_file_path: &Path) -> Array1<Complex32> {
    match read_npy::<_, Array1<Complex32>>(&npy_file_path) {
        Ok(signal) => signal,
        Err(e) => panic!("Cannot open {}: {e}", npy_file_path.to_str().unwrap()),
    }
}

fn size(config_toml_path: PathBuf) -> impl Fn(String) -> u32 {
    move |npy_file_path: String| -> u32 {
        let mut file_path = PathBuf::from(config_toml_path.parent().unwrap());
        file_path.push(npy_file_path);
        match read_npy::<_, Array1<Complex32>>(&file_path) {
            Ok(signal) => signal.len() as u32,
            Err(e) => panic!("Cannot open {}: {e}", file_path.to_str().unwrap()),
        }
    }
}

fn veryl_format(veryl_file_path: &Path) {
    let veryl_file_path_str = veryl_file_path.to_str().unwrap();
    let veryl_file_dir = veryl_file_path.parent().unwrap();
    Command::new("veryl")
        .current_dir(veryl_file_dir)
        .arg("fmt")
        .arg(veryl_file_path_str)
        .status()
        .unwrap_or_else(|_| panic!("Failed to format {veryl_file_path_str}"));
}

fn sinc(x: f32) -> f32 {
    if x == 0.0 {
        1.0
    } else {
        let px = PI * x;
        px.sin() / px
    }
}

fn hamming(resp: &[f32]) -> Vec<f32> {
    let length = resp.len();
    resp.iter()
        .enumerate()
        .map(|(i, e)| e * (0.54 - 0.46 * f32::cos(2.0 * PI * i as f32 / length as f32)))
        .collect()
}
