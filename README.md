<p align="center">
    <img src="assets/banner.png" alt="SamBLE: Open Source Bluetooth LE SoC" width="350">
</p>

# SamBLE Open Source Bluetooth LE SoC

> [!NOTE]
> SamBLE is still a work in progress, see [progress section](#progress) for
> more detail.

*SamBLE* is an open source Bluetooth LE SoC project. It *aims* to provide
the following components:

- Bluetooth 6.0 LE PHY RTL (written in [Veryl](https://veryl-lang.org))
- [LiteX RISC-V SoC](https://github.com/enjoy-digital/litex) integration
- [Apache NimBLE](https://github.com/apache/mynewt-nimble) Bluetooth LE stack integration
- RF front-end development kit

![SamBLE Architecture](assets/architecture.png)

The design of custom RF / analog integrated circuit IP cores are currently not
within the scope of SamBLE project. The design expects digitized baseband I/Q
signal (centered on the requested channel) to be available for the SoC to
process. The RF front-end development kit is meant to provide the signal when
doing development on an FPGA.

The simulation target uses I/Q signal obtained from [Bluetooth Wearable Device
Dataset](https://github.com/edi-riga/Wearable_device_dataset) provided by the
[Institue of Electronics and Computer Science](https://www.edi.lv/en). The raw
dataset contains 100 MSPS I/Q signal data obtained from real devcies captured
using SDR in an RF isolated environment. The Python simulation project (`sim/`)
converts the raw data into the expected 20 MSPS data centered around a specific
Bluetooth LE channel.

## PHY Architecture

![Receiver PHY Architecture](assets/receiver-phy.png)

## Progress

| Component                    | Implemented? | Note                                                             |
|------------------------------|--------------|------------------------------------------------------------------|
| BT LE receiver PHY           | Yes          | LE 1M; Currently only legacy advertisement reception is verified | 
| BT LE transmitter PHY        | No           |                                                                  | 
| LiteX SoC integration        | Yes          | Tested on PYNQ-Z2 & Verilator simulation                         | 
| Bluetooth stack integration  | No           | Bare metal firmware for decoding LE advertisement is provided    |
| RF front-end development kit | No           | *Next task*                                                      |

## Quick Start Guide

1. Install dependencies.
    Some dependencies should be readily available from your package manager, for example:

    ```sh
    sudo apt install python3 make verilator
    ```
    Note that the `verilator` version available from your package repository
    might be incompatible, if so, install the latest version at the time of
    writing (v5.054) by following the guide
    [here](https://verilator.org/guide/latest/install.html).

    For the other dependencies, see the corresponding guides:
    - [Veryl](https://veryl-lang.org/install/) (tested on v0.22.1)
    - [LiteX](https://github.com/enjoy-digital/litex/wiki/Installation)

    Optionally to run it on a Zynq-7000 PYNQ-Z2 board, install [AMD/Xilinx
    Vivado Design
    Suite](https://www.amd.com/en/products/software/adaptive-socs-and-fpgas/vivado.html)
    and source `settings64.sh` from your shell startup script:

    ```sh
    # Adjust according to your installation directory
    source $HOME/Xilinx/2025.1.1/Vivado/settings64.sh 
    ```

2. Prepare `phy_config.toml`

    ```sh
    cp phy/phy_config.sample.toml phy/phy_config.toml
    ```
    Currently, only `width` parameter variations are tested to work.

3. Run a simulation of the SoC + bare metal firmware

    ```sh
    # Activate LiteX Python virtual environment, e.g. `pyenv activate litex`
    make app  # build PHY, SoC, and firmware
    make test # test PHY & dependencies
    make run  # simulate SoC with Verilator
    ```
4. Optionally, to run the SoC + bare metal firmware on Zynq-7000 PYNQ-Z2 board:

    ```sh
    # Activate LiteX Python virtual environment, e.g. `pyenv activate litex`
    make bitstream # build, PHY, SoC, and firmware
    make load-hw   # upload bitstream to connected PYNQ-Z2
    make run-hw    # configure PS7 UART bridge and open terminal
    ```
## Why is it called SamBLE?

SamBLE is based of the Indonesian word *sambal*, which means chili sauce 🌶️.
This continues my tradition in naming my open source projects based of
Indonesian words.

## References

- [Bluetooth Core Specification Version 6.0](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/Core-60/out/en/index-en.html)
- [Bluetooth Wearable Device Dataset](https://github.com/edi-riga/Wearable_device_dataset)
- [Veryl](https://veryl-lang.org)
- [Verilator](https://verilator.org)
- [CIC filter](https://www.dsprelated.com/showarticle/1337.php)
- [LiteX RISC-V SoC](https://github.com/enjoy-digital/litex)
- [CORDIC](https://www.allaboutcircuits.com/technical-articles/an-introduction-to-the-cordic-algorithm/)
