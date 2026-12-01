#include "generated/csr.h"
#include "generated/soc.h"
#include "irq.h"

#include <stdio.h>

static int isr_count = 0;
static int packet_count = 0;

static void ble_phy_isr(void) {
  uint32_t pending = ble_phy_ev_pending_read();
  ble_phy_ev_pending_write(pending);

  int local_isr_count = isr_count;
  isr_count += 1;

  if (pending & (1 << CSR_BLE_PHY_EV_PENDING_HEADER_DETECT_OFFSET)) {
    printf("BLE PHY header detected! (%d)\n", local_isr_count);

    uint16_t header = ble_phy_rx_header_read();

    printf("Header          : 0x%04x\n", header);
    printf("\n");
  }

  if (pending & (1 << CSR_BLE_PHY_EV_PENDING_PDU_DETECT_OFFSET)) {
    printf("BLE PHY PDU detected! (%d)\n", local_isr_count);
    packet_count += 1;

    uint32_t metadata = ble_phy_rx_metadata_read();
    uint64_t timestamp = ble_phy_rx_timestamp_read();
    uint32_t aa = ble_phy_rx_aa_read();
    ble_phy_rx_payload_buf_pop_write(1);

    uint8_t valid = metadata >> CSR_BLE_PHY_RX_METADATA_VALID_OFFSET & 0b1;
    uint16_t pdu_len =
        metadata >> CSR_BLE_PHY_RX_METADATA_PDU_LEN_OFFSET & 0xff;
    uint8_t ch_idx = metadata >> CSR_BLE_PHY_RX_METADATA_CH_IDX_OFFSET & 0xff;

    printf("Timestamp      : %lld us\n", timestamp);
    printf("Access Address : 0x%08lx\n", aa);
    printf("Valid          : %d\n", valid);
    printf("PDU length     : %d\n", pdu_len);
    printf("Channel idx    : %d\n", ch_idx);
    printf("\n");

    if (packet_count == 6)
      ble_phy_abort_write(1);
  }
}

int main(void) {
  // Setup interrupts
#ifdef CONFIG_CPU_HAS_INTERRUPT
  ble_phy_ev_enable_write(1 << CSR_BLE_PHY_EV_ENABLE_PDU_DETECT_OFFSET |
                          1 << CSR_BLE_PHY_EV_ENABLE_HEADER_DETECT_OFFSET);
  irq_setmask(0);
  irq_attach(BLE_PHY_INTERRUPT, ble_phy_isr);
  irq_setmask(irq_getmask() | 1 << BLE_PHY_INTERRUPT);
  irq_setie(1);
#endif

  printf("=== BLE PHY sample application ===\n");

  while (1) {
  }

  return 0;
}
