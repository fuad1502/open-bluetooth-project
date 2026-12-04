.PHONY: all
all: app

.PHONY: test
test: test_bench_test configurator_test phy_test

.PHONY: run
run: app
	@cd soc && python3 sim_target.py --integrated-main-ram-size=0x40000 --integrated-rom-init=app/app.bin

# Build targets
.PHONY: app
app: soc
	@cd soc/app && make

.PHONY: soc
soc: phy soc/ble_phy.py soc/pynq_z2_target.py soc/sim_target.py
	@echo "INFO: Building LiteX SoC"
	@cd soc && python3 sim_target.py --integrated-main-ram-size=0x40000 --no-compile-gateware

.PHONY: phy
phy: phy/src/phy_config.veryl
	@echo "INFO: Building Veryl project"
	@cd phy && veryl build

phy/src/phy_config.veryl: phy/phy_config.toml
	@echo "INFO: Configuring Veryl project"
	@cd phy/configurator && cargo run

phy/phy_config.toml:
	@echo "ERROR: Please create phy_config.toml in phy/. See phy_config.sample.toml"
	@exit 1

# Test targets
.PHONY: configurator_test
configurator_test:
	@echo "INFO: Testing phy_configurator project"
	@cd phy/configurator && cargo test

.PHONY: test_bench_test
test_bench_test:
	@echo "INFO: Testing Veryl test_bench project"
	@cd phy/test_bench && cargo test

.PHONY: phy_test
phy_test: phy
	@echo "INFO: Testing Veryl project"
	@cd phy && veryl test

.PHONY: clean
clean:
	@cd soc/app && make clean
	@cd soc && rm -rf build/sim
	@cd phy && veryl clean
	@cd phy/test_bench && cargo clean
	@cd phy/configurator && cargo clean
