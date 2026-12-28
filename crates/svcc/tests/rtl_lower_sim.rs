// SPDX-License-Identifier: Apache-2.0
//! Run the original and the re-emitted RTL on the same inputs without SystemC.
use std::{fs, process::Command};
use svcc_emit_sv::hdl_emit::emit_hdl_design_sv;
use svcc_front_sv::hdl_lower::lower_hdl_design;

#[test]
#[ignore = "requires iverilog and vvp, run via SVCC_RTL_SIM=1"]
fn local_arrays_tasks_and_sampled_clock() {
    let source = r#"
module gate(input logic clk, en, output wire g);
  logic sampled;
  always_ff @(negedge clk) sampled <= en;
  assign g = clk && sampled;
endmodule

module leaf(input logic clk, input logic [7:0] d, output logic [7:0] p,n);
  always_ff @(posedge clk) p <= d;
  always_ff @(negedge clk) n <= d;
endmodule

module dut(input logic clk, en, input logic [7:0] d, input logic [1:0] idx,
           output logic [15:0] y, output logic [7:0] q,p,n);
  wire g;
  gate u_gate(clk,en,g);
  leaf u_leaf(g,d,p,n);

  function automatic logic signed [7:0] lookup(input logic [7:0] x, input int j);
    logic signed [7:0] lane [4:1];
    for (int k=1; k<=4; k++) lane[k]=x+k;
    lookup=lane[j] >>> 1;
  endfunction
  always_comb begin
    logic signed [7:0] a [-1:2];
    for (int k=-1; k<=2; k++) a[k]=d-k;
    a[int'(idx)-1] = lookup(d, int'(idx)+1);
    y={a[-1],a[2]} ^ {a[0],a[1]};
  end

  task automatic update(input logic [7:0] x, z);
    logic [7:0] tmp;
    tmp = x + z;
    q <= tmp ^ d;
  endtask
  always_ff @(posedge clk) begin
    logic [7:0] d;
    d = 8'h12;
    update(.z(d), .x(y[7:0]));
    if (en) update(d, y[15:8]);
  end
endmodule
"#;
    let design = lower_hdl_design("dut.sv", source, &["dut".into()]).unwrap();
    let emitted = emit_hdl_design_sv(&design, "ir_").unwrap();
    let tb = r#"
module tb;
  logic clk=0, en=1;
  logic [7:0] d;
  logic [1:0] idx;
  wire [15:0] y,yy;
  wire [7:0] q,p,n,qq,pp,nn;
  dut gold(clk,en,d,idx,y,q,p,n);
  ir_dut check(clk,en,d,idx,yy,qq,pp,nn);
  initial begin
    #1 d=0; idx=0;
    // Prime the falling-edge enable, then write both edge registers.
    #1 clk=1; #1 clk=0; #1 clk=1; #1 clk=0;
    for (integer i=0; i<1024; i=i+1) begin
      #1 d=i/4; idx=i%4; en=i%3!=0;
      #1 clk=1;
      #1 if ({y,q,p,n} !== {yy,qq,pp,nn} || ^{y,q,p,n} === 1'bx)
        $fatal(1,"rise %d %h %h",i,{y,q,p,n},{yy,qq,pp,nn});
      #1 d=~d; en=i%5!=0;
      #1 clk=0;
      #1 if ({y,q,p,n} !== {yy,qq,pp,nn} || ^{y,q,p,n} === 1'bx)
        $fatal(1,"fall %d %h %h",i,{y,q,p,n},{yy,qq,pp,nn});
    end
    $display("PASS 2048 edges");
    $finish;
  end
endmodule
"#;
    let dir = std::env::temp_dir().join(format!("svcc-rtl-sim-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("pair.sv"), format!("{source}\n{emitted}\n{tb}")).unwrap();
    for (cmd, args) in [
        (
            "iverilog",
            &["-g2012", "-s", "tb", "-o", "pair", "pair.sv"][..],
        ),
        ("vvp", &["pair"][..]),
    ] {
        let run = Command::new(cmd)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&run.stdout);
        assert!(
            run.status.success() && (cmd != "vvp" || stdout.contains("PASS 2048 edges")),
            "{cmd} in {dir:?}: {stdout} {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
