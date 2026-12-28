# RTL frontend development

Run `./scripts/check.sh --profile rtl` from the repository root. This profile runs workspace
formatting and Clippy, library tests, frontend integration tests, the typed RTL
suite, and the CLI build. It requires no installed SystemC runtime. The typed RTL suite
checks generated header text and IR without compiling the headers.

With Z3 installed, `SVCC_RTL_PROVE=1 ./scripts/check.sh --profile rtl` also runs
the defparam proof tests and existing translation validation corpus. It does not prove a Chronon model.

The unqualified `./scripts/check.sh` still runs the full upstream gate, including native
Accellera integration and co-simulation. Record which profile was actually run.

## Local RTL semantics

- One-dimensional fixed unpacked arrays of integral elements use slices of an
  unsigned IR local. Lower numerical indices occupy less significant lanes.
  Use these for scratch values written before use on each activation. IR locals
  start at zero and cannot model implicit storage retained between activations.
  Explicit static arrays, declaration initializers, whole-array assignment,
  deferred local writes and dynamic subselect writes within a lane are unsupported.
- Same-module automatic tasks with explicit input actuals are inlined with fresh
  locals. Arguments are evaluated in caller scope and copied before the body.
  Recursion, timing controls, static locals and output/inout/ref arguments are unsupported.
- A single nonblocking assignment on the falling edge that samples an enable
  for a clock AND gate can drive rising and falling edge consumers. Both edges
  use the prior sample. A transparent-low latch keeps its rising-only restriction.

Run `SVCC_RTL_SIM=1 ./scripts/check.sh --profile rtl` with Icarus Verilog and vvp.
The test compares a small source module and its explicit-width SV re-emission
over 1,024 input patterns after driving an initial value and priming the gate.
It checks both edges and treats unknown reference outputs as failures.
