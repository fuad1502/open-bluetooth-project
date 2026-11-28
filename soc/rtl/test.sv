`timescale 1ns / 1ps

module test (
    input  logic clk,
    input  logic rst,
    input  logic ctrl_in,
    input  logic btn3_in,
    output logic led3_out,
    output logic status_out
);

  logic btn3_ff1;
  logic btn3_ff2;

  always_ff @(posedge clk) begin
    if (rst) begin
      btn3_ff1 <= 1'b0;
      btn3_ff2 <= 1'b0;
    end else begin
      btn3_ff1 <= btn3_in;
      btn3_ff2 <= btn3_ff1;
    end
  end

  always_ff @(posedge clk) begin
    if (rst) begin
      led3_out   <= 1'b0;
      status_out <= 1'b0;
    end else begin
      led3_out   <= 1'b1;
      status_out <= btn3_ff2;
    end
  end

endmodule
