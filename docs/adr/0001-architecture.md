# ADR 0001: Functional core with hardened shells

**Status:** Accepted

All scientific computation lives in `dynsentinel-core` without I/O. CLI and service adapters own effects. Optimized backends must match the reference through differential tests.
