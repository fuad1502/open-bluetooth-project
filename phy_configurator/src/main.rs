use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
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
    vec![-1.0, 2.0, 3.0]
}

fn calculate_cordic_lut(num_of_iterations: u32) -> Vec<f32> {
    vec![1.0, 2.0, 3.0]
}

fn from_db(magnitude: f32) -> f32 {
    magnitude
}

fn to_right_shifts(value: f32) -> u32 {
    value as u32
}

fn to_fixed(value: f32, width: u32, fractions: u32) -> String {
    format!("'h{:0width$b}", value as i32 as u32, width = width as usize)
}

fn main() {
    let mut config_toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    config_toml_path.push("config");
    config_toml_path.push("phy_config.toml");

    let mut veryl_template_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    veryl_template_path.push("config");
    veryl_template_path.push("phy_config.veryl.j2");

    generate_phy_config(&config_toml_path, &veryl_template_path).unwrap();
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
