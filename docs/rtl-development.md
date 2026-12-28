# RTL frontend development

Run `./scripts/check.sh --profile rtl` from the repository root. This profile runs workspace
formatting and Clippy, library tests, frontend integration tests, the typed RTL and defparam
suites, and the CLI build. It requires no installed SystemC runtime. The typed RTL suite
checks generated header text and IR without compiling the headers.

With Z3 installed, `SVCC_RTL_PROVE=1 ./scripts/check.sh --profile rtl` also runs
the existing translation validation corpus. It does not prove a Chronon model.

The unqualified `./scripts/check.sh` still runs the full upstream gate, including native
Accellera integration and co-simulation. Record which profile was actually run.
