import math
from pathlib import Path

from migen import *  # pyright: ignore[reportWildcardImportFromLibrary]

from litex.gen import *
from litex.soc.doc.csr import EventManager, EventSourcePulse
from litex.soc.interconnect.csr import *


class BlePhy(LiteXModule):
    def __init__(self, platform, buffer_depth: int = 1020):
        verilator_file = (
            Path(__file__).resolve().parent / ".." / "phy" / "ble_phy.f"
        )

        with open(verilator_file, "r") as f:
            paths = f.readlines()
            for path in paths:
                platform.add_source(path.strip())

        # RX configuration registers
        self.aa = CSRStorage(32, reset=0x8E89BED6, description="")
        self.ch_idx = CSRStorage(6, reset=39, description="")
        self.abort = CSRStorage(1, reset=0, description="")

        # Received PDU registers
        buffer_addr_width = math.ceil(math.log2(buffer_depth))
        self.rx_payload_buf_ptr = CSRStorage(
            buffer_addr_width, reset=0, description=""
        )
        self.rx_payload_buf_head_ptr = CSRStatus(
            buffer_addr_width, description=""
        )
        self.rx_payload_buf_data = CSRStatus(8, description="")
        self.rx_payload_buf_pop = CSRStorage(1, description="")
        self.rx_header = CSRStatus(16, description="")
        self.rx_timestamp = CSRStatus(64, description="")
        self.rx_aa = CSRStatus(32, description="")
        self.rx_metadata = CSRStatus(
            6 + 1 + 8,
            fields=[
                CSRField("valid", 1, offset=0, description=""),
                CSRField("pdu_len", 8, offset=8, description=""),
                CSRField("ch_idx", 6, offset=16, description=""),
            ],
        )

        # Interrupt registers
        self.ev = EventManager()
        self.ev.pdu_detect = EventSourcePulse(description="")
        self.ev.header_detect = EventSourcePulse(description="")
        self.ev.finalize()

        self.specials += Instance(  # pyright: ignore[reportOperatorIssue]
            "ble_phy_TopEmul",
            i_i_aa=self.aa.storage,
            i_i_ch_idx=self.ch_idx.storage,
            i_i_abort=self.abort.storage,
            o_o_header=self.rx_header.status,
            o_o_timestamp=self.rx_timestamp.status,
            o_o_aa=self.rx_aa.status,
            o_o_ch_idx=self.rx_metadata.fields.ch_idx,  # pyright: ignore[reportAttributeAccessIssue]
            o_o_valid=self.rx_metadata.fields.valid,  # pyright: ignore[reportAttributeAccessIssue]
            o_o_pdu_len=self.rx_metadata.fields.pdu_len,  # pyright: ignore[reportAttributeAccessIssue]
            o_o_header_detect=self.ev.header_detect.trigger,
            o_o_pdu_detect=self.ev.pdu_detect.trigger,
            i_i_buf_read_ptr=self.rx_payload_buf_ptr.storage,
            o_o_buf_read_data=self.rx_payload_buf_data.status,
            o_o_buf_head_ptr=self.rx_payload_buf_head_ptr.status,
            i_i_buf_pop=self.rx_payload_buf_pop.wr_stb,
            i_i_clk=ClockSignal("sys"),
            i_i_rst=~ResetSignal("sys"),
            i_i_clk_en=Constant(1),
        )
