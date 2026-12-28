// SPDX-License-Identifier: Apache-2.0
use svcc_front_sv::hdl_lower::lower_hdl_design;
use svcc_ir::hdl::{Expr, LvBase, Stmt, Ty};

fn rejects(source: &str, expected: &str) {
    let err = lower_hdl_design("unsupported.sv", source, &[]).unwrap_err();
    assert!(err.to_string().contains(expected), "{err}");
}

#[test]
fn signed_local_array_keeps_its_element_type_and_numeric_offsets() {
    let d = lower_hdl_design(
        "array.sv",
        r#"
        module m(input int x, output int y);
          always_comb begin
            int tmp [4:2];
            tmp[4] = x;
            y = tmp[4];
          end
        endmodule"#,
        &[],
    )
    .unwrap();
    let [Stmt::Block { locals, body }] = d.modules[0].processes[0].body.as_slice() else {
        panic!("missing local block")
    };
    assert_eq!(locals[0].ty, Ty::unsigned(96));
    let Stmt::Assign { lhs, .. } = &body[0] else {
        panic!()
    };
    let sel = lhs.sel.as_ref().unwrap();
    assert_eq!((sel.lo, sel.w), (64, 32));
    let Stmt::Assign { rhs, .. } = &body[1] else {
        panic!()
    };
    assert_eq!(rhs.ty(), Ty::INT);
}

#[test]
fn task_copies_input_and_defers_signal_write() {
    let d = lower_hdl_design(
        "task.sv",
        r#"
        module m(input logic clk, x, output logic q);
          task automatic push(input logic a); q <= a; endtask
          always_ff @(posedge clk) push(x);
        endmodule"#,
        &[],
    )
    .unwrap();
    let [Stmt::Block { body, .. }] = d.modules[0].processes[0].body.as_slice() else {
        panic!()
    };
    assert!(
        matches!(&body[0], Stmt::Assign {lhs,rhs:Expr::Sig {name,..},nonblocking:false}
        if matches!(lhs.base,LvBase::Local{..}) && name=="x")
    );
    assert!(
        matches!(&body[1], Stmt::Assign {lhs,rhs:Expr::Local{..}, nonblocking:true}
        if lhs.base.name()=="q")
    );
}

#[test]
fn unsupported_local_storage_is_rejected() {
    for (decl, message) in [
        ("static int a[2];", "static or initialized"),
        ("int a[2][2];", "one fixed dimension"),
    ] {
        rejects(
            &format!("module m(output int y); always_comb begin {decl} y=0; end endmodule"),
            message,
        );
    }
    rejects("module m(input logic clk); always_ff @(posedge clk) begin int a[2]; a[1]<=3; end endmodule", "nonblocking write");
    rejects(
        "module m(input int i); always_comb begin int a[2]; a[0][i]=1; end endmodule",
        "dynamic subselect",
    );
}

#[test]
fn unsupported_task_semantics_fail_closed() {
    for (task, message) in [
        ("task push(input int a); q<=a; endtask", "automatic tasks"),
        (
            "task automatic push(output int a); a=1; endtask",
            "only input",
        ),
        (
            "task automatic push(input int a); push(a); endtask",
            "recursive task",
        ),
        (
            "task automatic push(input int a); #2 q<=a; endtask",
            "synthesizable subset",
        ),
    ] {
        rejects(&format!("module m(input logic clk, output int q); {task} always_ff @(posedge clk) push(q); endmodule"),message);
    }
}

#[test]
fn latch_gate_cannot_use_the_current_enable_on_a_falling_edge() {
    rejects(
        r#"module m(input logic clk, en, d, output logic q);
          logic held, g;
          always_latch if (!clk) held <= en;
          assign g=held & clk;
          always_ff @(negedge g) q<=d;
        endmodule"#,
        "clock",
    );
}
