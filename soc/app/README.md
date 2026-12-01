# BLE PHY LiteX SoC sample application

## Guide

1. Build SoC

```sh
cd ../
python3 sim_target.py --integrated-main-ram-size=0x40000 # or use `pynq_z2_target.py`
```
2. Build application

```sh
BUILD_DIR=../build/sim make # or `BUILD_DIR=../build/tul_pynq_z2`
```
3. Run application

```sh
cd ../
python3 sim_target.py --integrated-main-ram-size=0x40000 --integrated-rom-init=app/app.bin
```
## Development tips

1. Use `bear` to generate `compile_commands.json`.

2. Use the following `.clangd` files to surpress unsupported GCC options errors:

    ```
    CompileFlags:
      Remove: [-march=*]
      Add: [--target=riscv32-unknown-elf, -march=rv32im]
    ```
