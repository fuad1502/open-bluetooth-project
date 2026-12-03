use std::{
    error::Error,
    f32::consts::PI,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use minijinja::{Environment, value::Serde};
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

fn calculate_fir_taps(num_of_taps: u32) -> Vec<f32> {
    vec![-1.0, 0.25, 0.125]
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
    let value = (value * f32::exp2(fractions as f32)) as i32;
    format!("{width}'b{:0width$b}", value as u32, width = width as usize)
}

fn main() {
    let mut config_toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    config_toml_path.push("config");
    config_toml_path.push("phy_config.toml");

    let mut veryl_template_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_template_path.push("config");
    veryl_template_path.push("phy_config.veryl.jinja");

    let mut veryl_output_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_output_path.pop();
    veryl_output_path.push("phy");
    veryl_output_path.push("src");
    veryl_output_path.push("phy_config.veryl");

    let phy_config = generate_phy_config(&config_toml_path, &veryl_template_path).unwrap();

    fs::write(&veryl_output_path, phy_config).unwrap();

    veryl_format(&veryl_output_path);
}

fn generate_phy_config(
    config_toml_path: &Path,
    veryl_template_path: &Path,
) -> Result<String, Box<dyn Error>> {
    let toml_str = fs::read_to_string(config_toml_path).unwrap();
    let veryl_template_str = fs::read_to_string(&veryl_template_path)?;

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

fn veryl_format(veryl_file_path: &Path) {
    let veryl_file_path_str = veryl_file_path.to_str().unwrap();
    let veryl_file_dir = veryl_file_path.parent().unwrap();
    Command::new("veryl")
        .current_dir(&veryl_file_dir)
        .arg("fmt")
        .arg(veryl_file_path_str)
        .status()
        .expect(&format!("Failed to format {veryl_file_path_str}"));
}
