# PYNQ-Z2 OpenOCD / PS7 UART bridge

This directory contains the OpenOCD setup used to initialize the PS7 UART
bridge for the LiteX SoC.

## Files

- `pynq_z2.cfg`: OpenOCD config. Sources the stock OpenOCD
  `interface/ftdi/digilent-hs1.cfg` and `target/zynq_7000.cfg` files.
  Overrides the FTDI device description to `"TUL"` (the PYNQ-Z2's FT2232H
  product string) and creates the `zynq.cpu0`/`zynq.cpu1` ARM targets.
- `bridge_uart.tcl`: Initializes the PS7 UART0/UART1 clocks and pins,
  writes the ARM UART0 <-> UART1 bridge loop into high OCM, and starts it.
  The register sequences are based on Xilinx's generated `ps7_init.tcl`;
  the bridge loop is custom.

## Usage

After loading the bitstream:

```bash
pkill -9 -x hw_server
pkill -9 -x cs_server
openocd -f soc/openocd/pynq_z2.cfg -f soc/openocd/bridge_uart.tcl
litex_term /dev/ttyUSB1 --speed 115200
```

The onboard FT2232H Channel B is the PS UART0 console. Channel A is JTAG.
`bridge_uart.tcl` assumes a bare-metal PS7; do not run it while PYNQ Linux
is booted.

If you build with `--use-usb-uart`, the OpenOCD files are not needed; use the
Pmod USB-UART adapter directly.
