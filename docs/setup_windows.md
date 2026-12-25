# Running OSRI on the Windows laptop

Created: 2026-12-23 11:37 IST
Last updated: 2026-12-25 11:20 IST

The zip of records holds documents only; there is nothing in it to run. The code is on GitHub: https://github.com/TAE-L/OSRI

Check free disk space first. The tools below take several GB, and the project's build folder grows. Keep at least 8 GB free.

1. **Git for Windows:** install from https://git-scm.com/download/win
2. **C++ build tools:** install "Build Tools for Visual Studio" from Microsoft and tick "Desktop development with C++". Rust on Windows needs it to link programs.
3. **Rust:** download and run `rustup-init.exe` from https://rustup.rs and accept the defaults. The project needs Rust 1.95 or newer.
4. Open a new PowerShell window and run:
   ```
   git clone https://github.com/TAE-L/OSRI
   cd OSRI
   cargo run -p cli
   ```
   If the repository is private, Git asks you to sign in to GitHub the first time.
5. Expected output: `osri 0.1.0`. The first build downloads and compiles Burn, which takes a few minutes.
6. Run the tests with `cargo test`.
7. Run the first training test (stage B14). The loss should fall from about 5.8 to below 0.05:
   ```
   cargo run --release -p cli -- train --file samples/tiny.txt --steps 300
   ```
   The release build of Burn takes several minutes and about 1.5 GB of memory. Tell the agent the last line it prints.

To reclaim disk space: `cargo clean`. To build on another drive: set `CARGO_TARGET_DIR` to a folder there.
Do not copy a program built in the cloud to the laptop. The build uses `target-cpu=native`, so build on the machine that will run it.
`tools/check.sh` is a bash script: run it with `bash tools/check.sh` from Git Bash.
