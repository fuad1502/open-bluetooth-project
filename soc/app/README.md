# BLE PHY LiteX SoC sample application

## Guide

1. Build SoC

```sh
cd ../
python3 sim_target.py --integrated-rom-size=0x20000 --integrated-sram-size=0x10000 --no-compile-gateware
```
2. Build application

```sh
BUILD_DIR=../build/sim make
```
3. Run application on Verilator

```sh
cd ../
python3 sim_target.py --integrated-rom-size=0x20000 --integrated-sram-size=0x10000 --integrated-rom-init=app/app.bin
```
## Development tips

1. Use `bear` to generate `compile_commands.json`.

2. Use the following `.clangd` files to surpress unsupported GCC options errors:

    ```
    CompileFlags:
      Remove: [-march=*]
      Add: [--target=riscv32-unknown-elf, -march=rv32im]
    ```
