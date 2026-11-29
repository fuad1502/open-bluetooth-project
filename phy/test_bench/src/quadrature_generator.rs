use veryl_component::*;

use ndarray::Array1;
use ndarray_npy::read_npy;
use num_complex::Complex32;

#[derive(Component)]
#[component(kind = clocked)]
pub struct QuadratureGenerator {
    #[param(name = "Width")]
    width: u32,
    #[param(name = "Fractions")]
    fractions: u32,
    #[param(name = "FilePath")]
    file_path: String,

    #[allow(dead_code)]
    clk: ClockPort,
    #[allow(dead_code)]
    rst: ResetPort,

    o_inphase: OutputPort,
    o_quadrature: OutputPort,

    signal: Array1<Complex32>,
    n: usize,
}

#[component_impl]
impl QuadratureGenerator {
    fn on_build(&mut self, ctx: &mut BuildCtx) -> Result<()> {
        if ctx.output("o_inphase").unwrap().width() != self.width {
            return Err(Error::msg("Port size mismatch"));
        }

        if self.fractions >= self.width {
            return Err(Error::msg("Fractions should be smaller than Width"));
        }

        self.signal = match read_npy(&self.file_path) {
            Ok(signal) => signal,
            Err(e) => return Err(Error::msg(format!("Cannot open {}: {e}", self.file_path))),
        };

        Ok(())
    }

    fn on_clock(&mut self, ctx: &mut SimCtx) -> Result<()> {
        if self.n >= self.signal.len() {
            ctx.write_u64(self.o_inphase, 0);
            ctx.write_u64(self.o_quadrature, 0);
            return Ok(());
        }

        ctx.write_u64(
            self.o_inphase,
            self.float_to_u64(self.signal[self.n].re as f64),
        );
        ctx.write_u64(
            self.o_quadrature,
            self.float_to_u64(self.signal[self.n].im as f64),
        );
        self.n += 1;

        Ok(())
    }

    fn on_reset(&mut self, ctx: &mut SimCtx) -> Result<()> {
        ctx.write_u64(self.o_inphase, 0);
        ctx.write_u64(self.o_quadrature, 0);
        self.n = 0;

        Ok(())
    }
}

impl QuadratureGenerator {
    fn float_to_u64(&self, x: f64) -> u64 {
        (x * 2f64.powi(self.fractions as i32)) as i64 as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veryl_component::testing::MockSim;

    #[test]
    fn test() {
        let width = 32;
        let fractions = 30;
        let file_path = String::from(env!("CARGO_MANIFEST_DIR")) + "/data/test_signal.npy";

        let mut sim = MockSim::new()
            .param("Width", width)
            .param("Fractions", fractions)
            .param("FilePath", file_path)
            .clock_port("clk")
            .reset_port("rst")
            .output("o_inphase", width)
            .output("o_quadrature", width);
        let mut c = sim.build::<QuadratureGenerator>().unwrap();

        sim.reset(&mut c).unwrap();

        sim.clock(&mut c).unwrap();
        let inphase = sim.get("o_inphase").as_i64().unwrap();
        let quadrature = sim.get("o_quadrature").as_i64().unwrap();
        assert!(inphase == (1 << fractions));
        assert!(quadrature == 1 << (fractions - 1));

        sim.clock(&mut c).unwrap();
        let inphase = sim.get("o_inphase").as_i64().unwrap();
        let quadrature = sim.get("o_quadrature").as_i64().unwrap();
        assert!(inphase == (-1 << fractions));
        assert!(quadrature == -1 << (fractions - 1));
    }
}
